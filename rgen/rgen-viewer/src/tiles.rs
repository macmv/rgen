//! The painted images and contour lines of the regions, which are made from
//! the facts in a [`Store`] by a few threads.
//!
//! What has been painted is kept until its replacement is ready, so changing
//! what is shown never blanks the map. A region is painted once everything that
//! the view needs of it is there, and until then, what was painted of other
//! levels or modes stands in for it.

use std::{
  cmp::Reverse,
  collections::{HashMap, HashSet, VecDeque},
  hash::{Hash, Hasher},
};

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};

use crate::{
  contours::Contour,
  facts::LayerKind,
  pool::Pool,
  region::{REGION_SIZE, RegionPos},
  render::{self, RenderMode, RenderSettings, WaterOverlay},
  store::{Demand, Facts, Stamp, Store},
};

/// The most threads that paint. Painting is far quicker than generating facts.
const MAX_THREADS: usize = 8;

/// The image data that is uploaded in one frame, so that many images finishing
/// at once don't stall it.
const UPLOAD_BYTES: usize = 8 * 1024 * 1024;

/// The memory that images and lines may use before the least recently drawn
/// ones are dropped. What is on screen is kept even if this is exceeded.
const CACHE_BYTES: usize = 256 * 1024 * 1024;

/// The regions that are on screen, or nearly so.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Area {
  pub level: u8,
  /// The x and z of the first and last region.
  pub min:   (i32, i32),
  pub max:   (i32, i32),
}

impl Area {
  pub fn regions(self) -> impl Iterator<Item = RegionPos> {
    (self.min.0..=self.max.0)
      .flat_map(move |x| (self.min.1..=self.max.1).map(move |z| RegionPos::new(self.level, x, z)))
  }

  /// The regions, from the center of the screen outwards.
  pub fn center_out(self) -> Vec<RegionPos> {
    let center = ((self.min.0 + self.max.0) / 2, (self.min.1 + self.max.1) / 2);
    let mut regions: Vec<RegionPos> = self.regions().collect();
    regions.sort_by_key(|region| (region.x - center.0).pow(2) + (region.z - center.1).pow(2));
    regions
  }
}

/// Whether two regions, of any levels, cover some of the same blocks.
fn overlaps(a: RegionPos, b: RegionPos) -> bool {
  let (min_a, min_b) = (a.min_block_pos(), b.min_block_pos());
  min_a.x < min_b.x + b.span()
    && min_b.x < min_a.x + a.span()
    && min_a.z < min_b.z + b.span()
    && min_b.z < min_a.z + a.span()
}

/// The layers that a view needs of every region, for its mode and overlays.
fn view_layers(settings: RenderSettings) -> Vec<LayerKind> {
  let RenderSettings { mode, options } = settings;
  let mut layers = render::base_layers(mode, options.accurate_height).to_vec();
  if options.ecoregion_boundaries { layers.push(LayerKind::Ecoregions); }
  if options.exact_climate_boundaries { layers.push(LayerKind::RegionClimates); }
  let surface = render::surface_layer(options.accurate_height);
  if (render::shaded(mode) || options.water.enabled() || settings.contour_lines())
    && !layers.contains(&surface)
  {
    layers.push(surface);
  }
  layers
}

/// The facts that a view needs of the regions in `area`.
pub fn demand(settings: RenderSettings, area: Area) -> Demand {
  Demand { area, layers: view_layers(settings) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
  Image(RenderMode, RegionPos),
  /// Contour lines are the same in every mode.
  Lines(RegionPos),
}

/// Everything that decides what is painted for a [`Key`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Inputs {
  stamp: Stamp,
  water: WaterOverlay,
}

/// One image, or one set of lines, to paint. Jobs are the same if they paint
/// the same thing.
#[derive(Clone)]
struct Job {
  key:        Key,
  inputs:     Inputs,
  /// See [`Tiles::generation`].
  generation: u64,
  facts:      Facts,
}

impl Job {
  fn id(&self) -> (Key, Inputs) { (self.key, self.inputs) }

  fn paint(&self) -> Painted {
    match self.key {
      Key::Image(mode, region) => {
        Painted::Image(render::paint(mode, region, &self.facts, self.inputs.water))
      }
      Key::Lines(region) => {
        let surface = self.facts.surface.as_deref().expect("lines are traced from the surface");
        Painted::Lines(render::contour_lines(region, surface))
      }
    }
  }
}

impl PartialEq for Job {
  fn eq(&self, other: &Job) -> bool { self.id() == other.id() }
}

impl Eq for Job {}

impl Hash for Job {
  fn hash<H: Hasher>(&self, state: &mut H) { self.id().hash(state) }
}

enum Painted {
  Image(ColorImage),
  Lines(Vec<Contour>),
}

/// What is kept of anything that was painted.
struct Entry<T> {
  value:      T,
  inputs:     Inputs,
  generation: u64,
  /// The last frame that this was on screen for its own region.
  shown:      u64,
  /// The last frame that this was on screen at all, including as a stand in.
  drawn:      u64,
}

/// Lines to draw.
pub struct Lines<'a> {
  /// The region to draw them within, if they stand in for its lines.
  pub clip:  Option<RegionPos>,
  pub lines: Vec<&'a [Contour]>,
}

pub struct Tiles {
  pool:    Pool<Job, Painted>,
  /// Painted, but not uploaded yet.
  backlog: VecDeque<(Job, Painted)>,

  images:     HashMap<(RenderMode, RegionPos), Entry<TextureHandle>>,
  lines:      HashMap<RegionPos, Entry<Vec<Contour>>>,
  /// The size of what is in `images` and `lines`.
  bytes:      usize,
  frame:      u64,
  /// Counts the worlds. What was painted of an earlier one is only shown until
  /// it is replaced.
  generation: u64,
  /// Counts the images and lines that have been kept.
  painted:    u64,
  /// Whether nothing was out of date as of the last update.
  settled:    bool,

  /// The images to draw this frame, from the bottom up.
  draw_images: Vec<(RenderMode, RegionPos)>,
  /// The lines to draw this frame, as the region to clip to and those whose
  /// lines to draw.
  draw_lines:  Vec<(Option<RegionPos>, Vec<RegionPos>)>,
}

impl Tiles {
  pub fn new(ctx: &egui::Context) -> Tiles {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(MAX_THREADS);
    Tiles {
      pool:        Pool::new(ctx, threads, Job::paint),
      backlog:     VecDeque::new(),
      images:      HashMap::new(),
      lines:       HashMap::new(),
      bytes:       0,
      frame:       0,
      generation:  0,
      painted:     0,
      settled:     false,
      draw_images: vec![],
      draw_lines:  vec![],
    }
  }

  /// Marks everything as out of date, such as when the seed changes. It stays
  /// on screen until it is replaced.
  pub fn invalidate(&mut self) {
    self.generation += 1;
    self.backlog.clear();
  }

  /// Takes what has been painted, queues what is out of date in `area`, and
  /// picks what to draw. This is called every frame, after the store is
  /// updated.
  pub fn update(
    &mut self,
    ctx: &egui::Context,
    store: &Store,
    settings: RenderSettings,
    area: Area,
  ) {
    self.frame += 1;
    self.backlog.extend(self.pool.finished());

    let regions = area.center_out();
    let mut wanted = self.wanted(store, settings, &regions);
    self.upload(ctx, &mut wanted);
    self.settled = wanted.is_empty() && self.backlog.is_empty();

    let waiting: HashSet<(Key, Inputs)> = self.backlog.iter().map(|(job, _)| job.id()).collect();
    wanted.retain(|job| !waiting.contains(&job.id()));
    self.pool.set(wanted);

    self.pick_images(settings.mode, area);
    self.pick_lines(settings, area);
    self.evict();
  }

  /// Whether everything that could be painted was, as of the last update.
  pub fn settled(&self) -> bool { self.settled }

  /// A count that grows whenever something is painted.
  pub fn painted(&self) -> u64 { self.painted }

  /// What is out of date, in the order to paint it in.
  fn wanted(&self, store: &Store, settings: RenderSettings, regions: &[RegionPos]) -> Vec<Job> {
    let RenderSettings { mode, options } = settings;
    let generation = self.generation;
    let surface = render::surface_layer(options.accurate_height);
    let base = render::base_layers(mode, options.accurate_height);
    // What the image is painted from. Contour lines are drawn over it, so they
    // don't change it.
    let mut painted = base.to_vec();
    if options.ecoregion_boundaries { painted.push(LayerKind::Ecoregions); }
    if options.exact_climate_boundaries { painted.push(LayerKind::RegionClimates); }
    if (render::shaded(mode) || options.water.enabled()) && !painted.contains(&surface) {
      painted.push(surface);
    }
    let needed = view_layers(settings);

    let mut jobs = vec![];
    for &region in regions {
      // A region shows up all at once, rather than changing as layers arrive.
      if store.facts(region, &needed).is_none() {
        continue;
      }
      if let Some(facts) = store.facts(region, &painted) {
        let inputs = Inputs { stamp: facts.stamp, water: options.water };
        if self.images.get(&(mode, region)).is_none_or(|old| old.inputs != inputs) {
          jobs.push(Job { key: Key::Image(mode, region), inputs, generation, facts });
        }
      }
      if settings.contour_lines()
        && let Some(facts) = store.facts(region, &[surface])
      {
        let inputs = Inputs { stamp: facts.stamp, water: WaterOverlay::default() };
        if self.lines.get(&region).is_none_or(|old| old.inputs != inputs) {
          jobs.push(Job { key: Key::Lines(region), inputs, generation, facts });
        }
      }
    }
    jobs
  }

  /// Keeps what was painted, up to [`UPLOAD_BYTES`] of images. What is kept is
  /// removed from `wanted`.
  fn upload(&mut self, ctx: &egui::Context, wanted: &mut Vec<Job>) {
    let mut uploaded = 0;
    while uploaded < UPLOAD_BYTES {
      let Some((job, painted)) = self.backlog.pop_front() else { return };
      if job.generation != self.generation {
        continue;
      }
      let current = wanted.iter().position(|w| w.id() == job.id());
      // Something outdated is only of use where there is nothing else.
      let missing = match job.key {
        Key::Image(mode, region) => {
          self.images.get(&(mode, region)).is_none_or(|old| old.generation != job.generation)
        }
        Key::Lines(region) => {
          self.lines.get(&region).is_none_or(|old| old.generation != job.generation)
        }
      };
      if current.is_none() && !missing {
        continue;
      }
      if let Some(current) = current {
        wanted.remove(current);
      }
      self.painted += 1;

      match (job.key, painted) {
        (Key::Image(mode, region), Painted::Image(image)) => {
          uploaded += image.pixels.len() * 4;
          // The topographic map is smoothed, to go with its smooth contours.
          let filter = match mode {
            RenderMode::Topo => TextureOptions::LINEAR,
            _ => TextureOptions::NEAREST,
          };
          let texture = ctx.load_texture("tile", image, filter);
          self.bytes += texture.byte_size();
          let old = self.images.get(&(mode, region));
          let (shown, drawn) = old.map_or((0, 0), |old| (old.shown, old.drawn));
          let (inputs, generation) = (job.inputs, job.generation);
          let entry = Entry { value: texture, inputs, generation, shown, drawn };
          if let Some(old) = self.images.insert((mode, region), entry) {
            self.bytes -= old.value.byte_size();
          }
        }
        (Key::Lines(region), Painted::Lines(lines)) => {
          self.bytes += lines_bytes(&lines);
          let old = self.lines.get(&region);
          let (shown, drawn) = old.map_or((0, 0), |old| (old.shown, old.drawn));
          let (inputs, generation) = (job.inputs, job.generation);
          let entry = Entry { value: lines, inputs, generation, shown, drawn };
          if let Some(old) = self.lines.insert(region, entry) {
            self.bytes -= lines_bytes(&old.value);
          }
        }
        _ => unreachable!("a job paints what its key is for"),
      }
    }
    if !self.backlog.is_empty() {
      ctx.request_repaint();
    }
  }

  /// Picks the images of `area`, and under them, those that stand in for the
  /// regions that have none.
  fn pick_images(&mut self, mode: RenderMode, area: Area) {
    let missing: Vec<RegionPos> =
      area.regions().filter(|&region| !self.images.contains_key(&(mode, region))).collect();

    let mut stand_ins: Vec<(RenderMode, RegionPos)> = vec![];
    if !missing.is_empty() {
      stand_ins = self
        .images
        .iter()
        // Another mode only stands in if it was just on screen.
        .filter(|((other, _), entry)| *other == mode || entry.drawn + 1 == self.frame)
        .map(|(&key, _)| key)
        .filter(|&(_, region)| missing.iter().any(|&m| overlaps(m, region)))
        .collect();
      // The last shown, and then the closest level, go on top.
      stand_ins.sort_by_key(|key| {
        let shown = self.images[key].shown;
        (key.0 == mode, shown, Reverse(key.1.level.abs_diff(area.level)), key.1.x, key.1.z)
      });
    }

    self.draw_images = stand_ins;
    for region in area.regions() {
      if let Some(entry) = self.images.get_mut(&(mode, region)) {
        entry.shown = self.frame;
        self.draw_images.push((mode, region));
      }
    }
    for key in &self.draw_images {
      if let Some(entry) = self.images.get_mut(key) {
        entry.drawn = self.frame;
      }
    }
    // Nothing of an old world is kept once it is off screen.
    self.retain_current_images();
  }

  fn retain_current_images(&mut self) {
    let (frame, generation) = (self.frame, self.generation);
    let bytes = &mut self.bytes;
    self.images.retain(|_, entry| {
      let keep = entry.generation == generation || entry.drawn == frame;
      if !keep {
        *bytes -= entry.value.byte_size();
      }
      keep
    });
  }

  /// Picks the lines of `area`. Where a region has none, those of another level
  /// stand in for them.
  fn pick_lines(&mut self, settings: RenderSettings, area: Area) {
    self.draw_lines.clear();
    if settings.contour_lines() {
      let mut own = vec![];
      for region in area.regions() {
        if let Some(entry) = self.lines.get_mut(&region) {
          entry.shown = self.frame;
          own.push(region);
          continue;
        }
        let others = || {
          self
            .lines
            .iter()
            .filter(|&(&other, _)| other.level != region.level && overlaps(region, other))
        };
        // Lines of only one level, as two would be a mess.
        let best = others()
          .max_by_key(|(other, entry)| (entry.shown, Reverse(other.level.abs_diff(region.level))));
        if let Some(level) = best.map(|(other, _)| other.level) {
          let stand_ins =
            others().filter(|(other, _)| other.level == level).map(|(&other, _)| other).collect();
          self.draw_lines.push((Some(region), stand_ins));
        }
      }
      self.draw_lines.push((None, own));
      for (_, sources) in &self.draw_lines {
        for region in sources {
          if let Some(entry) = self.lines.get_mut(region) {
            entry.drawn = self.frame;
          }
        }
      }
    }

    let (frame, generation) = (self.frame, self.generation);
    let bytes = &mut self.bytes;
    self.lines.retain(|_, entry| {
      let keep = entry.generation == generation || entry.drawn == frame;
      if !keep {
        *bytes -= lines_bytes(&entry.value);
      }
      keep
    });
  }

  /// Drops the least recently drawn images and lines until the cache fits its
  /// budget.
  fn evict(&mut self) {
    if self.bytes <= CACHE_BYTES {
      return;
    }
    let images = self.images.iter().map(|(&(mode, region), e)| (e.drawn, Key::Image(mode, region)));
    let lines = self.lines.iter().map(|(&region, e)| (e.drawn, Key::Lines(region)));
    let mut old: Vec<(u64, Key)> =
      images.chain(lines).filter(|&(drawn, _)| drawn != self.frame).collect();
    old.sort_unstable_by_key(|&(drawn, _)| drawn);
    // Drop a little extra, so this doesn't run for every new tile.
    for (_, key) in old {
      if self.bytes <= CACHE_BYTES / 10 * 9 {
        break;
      }
      self.bytes -= match key {
        Key::Image(mode, region) => {
          self.images.remove(&(mode, region)).map_or(0, |e| e.value.byte_size())
        }
        Key::Lines(region) => self.lines.remove(&region).map_or(0, |e| lines_bytes(&e.value)),
      };
    }
  }

  /// The images to draw, from the bottom up. Each comes with the samples that
  /// are painted past its edges.
  pub fn images(&self) -> impl Iterator<Item = (RegionPos, &TextureHandle, i32)> {
    self.draw_images.iter().filter_map(|&(mode, region)| {
      let texture = &self.images.get(&(mode, region))?.value;
      let border = (texture.size()[0] as i32 % REGION_SIZE) / 2;
      Some((region, texture, border))
    })
  }

  /// The contour lines to draw.
  pub fn lines(&self) -> impl Iterator<Item = Lines<'_>> {
    self.draw_lines.iter().map(|(clip, sources)| Lines {
      clip:  *clip,
      lines: sources.iter().filter_map(|r| Some(self.lines.get(r)?.value.as_slice())).collect(),
    })
  }
}

fn lines_bytes(lines: &[Contour]) -> usize { lines.iter().map(Contour::byte_size).sum() }

#[cfg(test)]
mod tests {
  use std::{
    sync::Arc,
    time::{Duration, Instant},
  };

  use rgen_biome::config::Config;

  use super::*;
  use crate::{facts::LayerKind, generator::Stale, render::RenderOptions, world::World};

  fn area(level: u8) -> Area { Area { level, min: (0, 0), max: (1, 0) } }

  fn settings(mode: RenderMode) -> RenderSettings {
    let options = RenderOptions::default();
    RenderSettings { mode, options }
  }

  struct Viewer {
    ctx:   egui::Context,
    store: Store,
    tiles: Tiles,
  }

  impl Viewer {
    fn new() -> Viewer {
      let ctx = egui::Context::default();
      let store = Store::new(&ctx, &Arc::new(World::new(1234)));
      let tiles = Tiles::new(&ctx);
      Viewer { ctx, store, tiles }
    }

    fn frame(&mut self, settings: RenderSettings, area: Area) {
      self.store.update(demand(settings, area));
      self.tiles.update(&self.ctx, &self.store, settings, area);
    }

    /// Draws frames until everything is painted.
    fn finish(&mut self, settings: RenderSettings, area: Area) {
      let start = Instant::now();
      let mode = settings.mode;
      loop {
        self.frame(settings, area);
        let tiles = &self.tiles;
        let current = |generation| generation == tiles.generation;
        let done = area.regions().all(|region| {
          tiles.images.get(&(mode, region)).is_some_and(|e| current(e.generation))
            && (!settings.contour_lines()
              || tiles.lines.get(&region).is_some_and(|e| current(e.generation)))
        });
        if done && tiles.wanted(&self.store, settings, &area.center_out()).is_empty() {
          return;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "timed out");
        std::thread::sleep(Duration::from_millis(5));
      }
    }

    fn images(&self) -> Vec<(u8, i32)> {
      self
        .tiles
        .images()
        .map(|(region, texture, _)| (region.level, texture.size()[0] as i32))
        .collect()
    }
  }

  #[test]
  fn images_stay_until_they_are_replaced() {
    let mut viewer = Viewer::new();
    let mut settings = settings(RenderMode::Voronoi);
    viewer.finish(settings, area(0));
    let ids = |v: &Viewer| v.tiles.images().map(|(_, t, _)| t.id()).collect::<Vec<_>>();
    let voronoi = ids(&viewer);
    assert_eq!(voronoi.len(), 2);

    // Another mode, before it has anything.
    settings.mode = RenderMode::Height;
    viewer.frame(settings, area(0));
    assert_eq!(ids(&viewer), voronoi);
    viewer.finish(settings, area(0));
    let height = ids(&viewer);
    assert_eq!(height.len(), 2);
    assert_ne!(height, voronoi);

    // Another zoom level.
    viewer.frame(settings, area(1));
    assert_eq!(viewer.images(), [(0, 128), (0, 128)]);

    // Another world, of which nothing is painted yet.
    viewer.finish(settings, area(0));
    let before = ids(&viewer);
    viewer.store.set_world(&viewer.ctx, &Arc::new(World::new(99)));
    viewer.tiles.invalidate();
    viewer.frame(settings, area(0));
    assert_eq!(ids(&viewer), before);
    viewer.finish(settings, area(0));
    assert!(ids(&viewer).iter().all(|id| !before.contains(id)));
  }

  #[test]
  fn regions_appear_once_everything_is_there() {
    let mut viewer = Viewer::new();
    let mut settings = settings(RenderMode::Climate);
    // Only the noise, which Climate could be painted flat from.
    viewer.finish(self::settings(RenderMode::LandWater), area(0));
    let noise_only = viewer.images();

    viewer.store.update(demand(self::settings(RenderMode::LandWater), area(0)));
    viewer.tiles.update(&viewer.ctx, &viewer.store, settings, area(0));
    assert!(viewer.tiles.wanted(&viewer.store, settings, &area(0).center_out()).is_empty());
    assert_eq!(viewer.images(), noise_only);

    // Lines are part of the view too.
    settings = self::settings(RenderMode::LandWater);
    settings.options.contour_lines = true;
    assert!(viewer.tiles.wanted(&viewer.store, settings, &area(0).center_out()).is_empty());
    viewer.finish(settings, area(0));
  }

  #[test]
  fn changed_settings_replace_only_what_they_affect() {
    let mut viewer = Viewer::new();
    let settings = settings(RenderMode::Height);
    let noise = self::settings(RenderMode::LandWater);
    viewer.finish(noise, area(0));
    viewer.finish(settings, area(0));
    let ids = |v: &Viewer| v.tiles.images().map(|(_, t, _)| t.id()).collect::<Vec<_>>();
    let stamp =
      |v: &Viewer, kind| v.store.facts(RegionPos::new(0, 0, 0), &[kind]).map(|facts| facts.stamp);
    let surface = LayerKind::Surface { accurate: false };
    let (before, before_noise) = (ids(&viewer), stamp(&viewer, LayerKind::Noise));
    assert!(before_noise.is_some());

    let old = Config::game();
    let new = Config { flat_terrain: false, ..Config::game() };
    let stale = Stale::between(&old, &new);
    let world = Arc::new(World::with_config(1234, old).reconfigured(new));
    viewer.store.reconfigure(&world, |kind| stale.contains(kind));

    // The old images stay until the new surface is there.
    assert!(stamp(&viewer, surface).is_none());
    viewer.frame(settings, area(0));
    assert_eq!(ids(&viewer), before);
    // `finish` would return early, as nothing is of another world.
    let start = Instant::now();
    while !(viewer.store.complete() && viewer.tiles.settled()) {
      assert!(start.elapsed() < Duration::from_secs(60), "timed out");
      std::thread::sleep(Duration::from_millis(5));
      viewer.frame(settings, area(0));
    }
    assert!(ids(&viewer).iter().all(|id| !before.contains(id)));
    assert_eq!(stamp(&viewer, LayerKind::Noise), before_noise);

    // What the store has now is from the new settings.
    let region = RegionPos::new(0, 0, 0);
    let facts = viewer.store.facts(region, &[surface]).unwrap();
    let layer = facts.surface.unwrap();
    let flat = World::new(1234);
    let mut differs = false;
    for x in (0..REGION_SIZE).step_by(9) {
      let pos = crate::facts::sample_pos(region, x, x);
      world.enter();
      assert_eq!(layer.get(x, x).height, world.surface(pos, false).height);
      flat.enter();
      differs |= layer.get(x, x).height != flat.surface(pos, false).height;
    }
    assert!(differs, "the settings changed nothing");
  }

  #[test]
  fn lines_of_another_level_stand_in() {
    let mut viewer = Viewer::new();
    let mut settings = settings(RenderMode::Height);
    settings.options.contour_lines = true;
    viewer.finish(settings, area(0));
    let groups = |v: &Viewer| {
      v.tiles.lines().map(|g| (g.clip.map(|r| r.level), g.lines.len())).collect::<Vec<_>>()
    };
    assert_eq!(groups(&viewer), [(None, 2)]);

    // Level 1's first region covers both of level 0, and its second neither.
    viewer.frame(settings, area(1));
    assert_eq!(groups(&viewer), [(Some(1), 2), (None, 0)]);
    viewer.finish(settings, area(1));
    assert_eq!(groups(&viewer), [(None, 2)]);
  }

  #[test]
  fn lines_are_shared_between_modes() {
    let mut viewer = Viewer::new();
    let mut settings = settings(RenderMode::Height);
    settings.options.contour_lines = true;
    viewer.finish(settings, area(0));
    let stamps =
      |v: &Viewer| area(0).regions().map(|r| v.tiles.lines[&r].inputs).collect::<Vec<_>>();
    let before = stamps(&viewer);
    settings.mode = RenderMode::Topo;
    viewer.finish(settings, area(0));
    assert_eq!(stamps(&viewer), before);
  }
}
