//! The cache of [fact layers](crate::facts), and the threads that generate them.
//!
//! The caller says what is on screen and which layers it shows with a
//! [`Demand`], and only the layers that are missing are generated. They are
//! cached by region and [`LayerKind`], so views share them.
//!
//! All of the layers of a demand matter as much as each other. They are
//! generated region by region, from the center of the screen outwards, so that
//! regions are completed one after another by all of the threads at once.
//!
//! A [`Store`] is made once. A change that makes layers stale, such as of the
//! seed or the generator's settings, is a new generation, see
//! [`Store::set_world`] and [`Store::reconfigure`]. The store holds no stale
//! layers, so [`Tiles`](crate::tiles::Tiles) holds on to its textures,
//! and only replaces one once [`Store::facts`] returns the new facts of its
//! region.

use std::{
  collections::{HashMap, HashSet},
  hash::{Hash, Hasher},
  sync::Arc,
};

use eframe::egui;

use crate::{
  facts::{self, BiomesLayer, Layer, LayerKind, NoiseLayer, RegionLabels, SurfaceLayer, WatershedLayer},
  pool::Pool,
  region::RegionPos,
  tiles::Area,
  world::World,
};

const THREADS: usize = 32;

/// The memory that layers may use before the least recently wanted ones are
/// dropped. Layers that are wanted now are kept even if this is exceeded.
const CACHE_BYTES: usize = 384 * 1024 * 1024;

/// What is on screen.
#[derive(Clone, PartialEq, Eq)]
pub struct Demand {
  pub area:   Area,
  /// The layers that are needed of every region, by the base mode and by the
  /// enabled overlays.
  pub layers: Vec<LayerKind>,
}

/// Identifies the exact data in a [`Facts`]. An image that was painted from
/// facts is out of date when the facts of its region have another stamp.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Stamp([u64; SLOTS]);

/// The layers of one region that were asked for. The others are `None`.
#[derive(Clone, Default)]
pub struct Facts {
  pub region_climates: Option<Arc<RegionLabels<rgen_biome::ClimateType>>>,
  pub ecoregions: Option<Arc<RegionLabels<u16>>>,
  pub noise:     Option<Arc<NoiseLayer>>,
  pub surface:   Option<Arc<SurfaceLayer>>,
  pub biomes:    Option<Arc<BiomesLayer>>,
  pub watershed: Option<Arc<WatershedLayer>>,
  pub stamp:     Stamp,
}

/// The number of kinds of layer, not counting their settings.
const SLOTS: usize = 6;

/// The index of a kind of layer. A layer only depends on those of lower slots.
fn slot(kind: LayerKind) -> usize {
  match kind {
    LayerKind::Noise => 0,
    LayerKind::Surface { .. } => 1,
    LayerKind::Biomes => 2,
    LayerKind::Watershed => 3,
    LayerKind::RegionClimates => 4,
    LayerKind::Ecoregions => 5,
  }
}

const ALL_KINDS: [LayerKind; KINDS] = [
  LayerKind::Noise,
  LayerKind::Surface { accurate: false },
  LayerKind::Surface { accurate: true },
  LayerKind::Biomes,
  LayerKind::Watershed,
  LayerKind::RegionClimates,
  LayerKind::Ecoregions,
];

/// The number of kinds of layer, counting their settings.
const KINDS: usize = 7;

fn kind_index(kind: LayerKind) -> usize {
  match kind {
    LayerKind::Noise => 0,
    LayerKind::Surface { accurate: false } => 1,
    LayerKind::Surface { accurate: true } => 2,
    LayerKind::Biomes => 3,
    LayerKind::Watershed => 4,
    LayerKind::RegionClimates => 5,
    LayerKind::Ecoregions => 6,
  }
}

type Key = (RegionPos, LayerKind);

struct Entry<L> {
  layer:  L,
  bytes:  usize,
  /// Unique to this insertion.
  serial: u64,
  /// The last demand that this was wanted by.
  used:   u64,
}

/// A layer to generate, and the noise to generate it from, if that is needed
/// and cached.
struct Task<L> {
  key:   Key,
  noise: Option<L>,
}

/// The bookkeeping of a [`Store`], apart from its threads. `L` is a layer.
struct Cache<L> {
  /// Counts the changes of the world.
  generation: u64,
  /// The generation that the layers of each kind last became stale in.
  stale:      [u64; KINDS],
  demand:     Option<Demand>,
  /// The layers that the demand is for. These are never dropped.
  wanted:     HashSet<Key>,
  entries:    HashMap<Key, Entry<L>>,
  /// The size of the layers in `entries`.
  bytes:      usize,
  budget:     usize,
  /// Counts the demands, to know which layers were wanted least recently.
  tick:       u64,
  serial:     u64,
}

impl<L: Clone> Cache<L> {
  fn new(budget: usize) -> Cache<L> {
    Cache {
      generation: 0,
      stale: [0; KINDS],
      demand: None,
      wanted: HashSet::new(),
      entries: HashMap::new(),
      bytes: 0,
      budget,
      tick: 0,
      serial: 0,
    }
  }

  /// Drops the layers of the kinds that are stale.
  fn next_generation(&mut self, stale: impl Fn(LayerKind) -> bool) {
    self.generation += 1;
    for kind in ALL_KINDS {
      if stale(kind) {
        self.stale[kind_index(kind)] = self.generation;
      }
    }
    let bytes = &mut self.bytes;
    self.entries.retain(|&(_, kind), entry| {
      let keep = !stale(kind);
      if !keep {
        *bytes -= entry.bytes;
      }
      keep
    });
  }

  /// The generation that a layer of this kind has to be of, at least.
  fn since(&self, kind: LayerKind) -> u64 { self.stale[kind_index(kind)] }

  /// Returns whether this is another demand than the last one.
  fn set_demand(&mut self, demand: Demand) -> bool {
    if self.demand.as_ref() == Some(&demand) {
      return false;
    }
    // What was wanted until now was used until now.
    self.touch_wanted();
    self.tick += 1;
    self.wanted = demand
      .area
      .regions()
      .flat_map(|region| demand.layers.iter().map(move |&kind| (region, kind)))
      .collect();
    self.touch_wanted();
    self.demand = Some(demand);
    true
  }

  fn touch_wanted(&mut self) {
    for key in &self.wanted {
      if let Some(entry) = self.entries.get_mut(key) {
        entry.used = self.tick;
      }
    }
  }

  /// Adds a layer that was generated for `generation`. Returns whether it was
  /// new and not stale.
  fn insert(&mut self, generation: u64, key: Key, layer: L, bytes: usize) -> bool {
    // A layer that is cached already is the same data, so keeping it saves
    // repainting.
    if generation < self.since(key.1) || self.entries.contains_key(&key) {
      return false;
    }
    self.serial += 1;
    self.entries.insert(key, Entry { layer, bytes, serial: self.serial, used: self.tick });
    self.bytes += bytes;
    true
  }

  /// Drops the least recently wanted layers until the cache fits its budget.
  fn evict(&mut self) {
    if self.bytes <= self.budget {
      return;
    }
    let mut old: Vec<(u64, u64, Key)> = self
      .entries
      .iter()
      .filter(|(key, _)| !self.wanted.contains(key))
      .map(|(&key, entry)| (entry.used, entry.serial, key))
      .collect();
    old.sort_unstable_by_key(|&(used, serial, _)| (used, serial));
    // Drop a little extra, so this doesn't run for every new layer.
    for (_, _, key) in old {
      if self.bytes <= self.budget / 10 * 9 {
        break;
      }
      if let Some(entry) = self.entries.remove(&key) {
        self.bytes -= entry.bytes;
      }
    }
  }

  /// The missing layers that can be generated now, in the order to do so.
  fn queue(&self) -> Vec<Task<L>> {
    let Some(demand) = &self.demand else { return vec![] };

    let mut kinds = demand.layers.clone();
    kinds.sort_by_key(|&kind| (slot(kind), kind != LayerKind::Surface { accurate: false }));
    kinds.dedup();

    let mut tasks = vec![];
    for region in demand.area.center_out() {
      for &kind in &kinds {
        if self.entries.contains_key(&(region, kind)) {
          continue;
        }
        let mut noise = None;
        if kind == LayerKind::Watershed {
          let key = (region, LayerKind::Noise);
          noise = self.entries.get(&key).map(|entry| entry.layer.clone());
          // It is queued once its noise arrives.
          if noise.is_none() && self.wanted.contains(&key) {
            continue;
          }
        }
        tasks.push(Task { key: (region, kind), noise });
      }
    }
    tasks
  }

  /// Whether everything that is wanted is cached.
  fn complete(&self) -> bool { self.wanted.iter().all(|key| self.entries.contains_key(key)) }

  /// The layers of these kinds, and their stamp, if all of them are cached.
  fn get(&self, region: RegionPos, kinds: &[LayerKind]) -> Option<(Vec<&L>, Stamp)> {
    let mut stamp = [0; SLOTS];
    let layers = kinds
      .iter()
      .map(|&kind| {
        let entry = self.entries.get(&(region, kind))?;
        stamp[slot(kind)] = entry.serial;
        Some(&entry.layer)
      })
      .collect::<Option<_>>()?;
    Some((layers, Stamp(stamp)))
  }
}

/// A [`Task`] as it is given to the threads. Jobs are the same if they make the
/// same layer and neither is stale, whatever noise they were given.
#[derive(Clone)]
struct Job {
  /// See [`Cache::since`].
  since:      u64,
  /// The generation of `world`.
  generation: u64,
  world:      Arc<World>,
  key:        Key,
  noise:      Option<Arc<NoiseLayer>>,
}

impl PartialEq for Job {
  fn eq(&self, other: &Job) -> bool { (self.since, self.key) == (other.since, other.key) }
}

impl Eq for Job {}

impl Hash for Job {
  fn hash<H: Hasher>(&self, state: &mut H) { (self.since, self.key).hash(state) }
}

fn new_pool(ctx: &egui::Context) -> Pool<Job, Vec<Layer>> {
  Pool::new(ctx, THREADS, move |job: &Job| {
    let (region, kind) = job.key;
    facts::generate(&job.world, kind, region, job.noise.as_deref())
  })
}

pub struct Store {
  cache: Cache<Layer>,
  pool:  Pool<Job, Vec<Layer>>,
  world: Arc<World>,
  /// Set when the threads haven't been told what to do yet.
  dirty: bool,
}

impl Store {
  pub fn new(ctx: &egui::Context, world: &Arc<World>) -> Store {
    let (cache, pool) = (Cache::new(CACHE_BYTES), new_pool(ctx));
    Store { cache, pool, world: world.clone(), dirty: true }
  }

  /// Starts a new generation: every layer is dropped, and results that are
  /// still on their way are discarded. Call this when the seed changes.
  pub fn set_world(&mut self, ctx: &egui::Context, world: &Arc<World>) {
    self.cache.next_generation(|_| true);
    // New threads, so that the new seed doesn't wait for jobs of the old one.
    // The old ones stop after their current job.
    self.pool = new_pool(ctx);
    self.world = world.clone();
    self.dirty = true;
  }

  /// Starts a new generation for the same seed with other settings, in which
  /// only the layers of the `stale` kinds are dropped. The threads are kept, so
  /// that changing settings over and over doesn't pile up jobs.
  pub fn reconfigure(&mut self, world: &Arc<World>, stale: impl Fn(LayerKind) -> bool) {
    self.cache.next_generation(stale);
    self.world = world.clone();
    self.dirty = true;
  }

  /// Whether everything that is wanted has been generated.
  pub fn complete(&self) -> bool { self.cache.complete() }

  /// Takes the finished layers, and queues the missing ones. This is called
  /// every frame. A repaint is requested whenever a layer finishes.
  pub fn update(&mut self, demand: Demand) {
    // First, so that eviction knows what is on screen.
    self.dirty |= self.cache.set_demand(demand);

    for (job, layers) in self.pool.finished() {
      for layer in layers {
        let bytes = layer.byte_size();
        // Some may be stale while others aren't, which `insert` checks.
        self.cache.insert(job.generation, (job.key.0, layer.kind()), layer, bytes);
      }
      // Even if nothing was new, layers may be waiting for this one.
      self.dirty = true;
    }
    self.cache.evict();

    if std::mem::take(&mut self.dirty) {
      let (cache, world) = (&self.cache, &self.world);
      self.pool.set(cache.queue().into_iter().map(|task| {
        let noise = match task.noise {
          Some(Layer::Noise(noise)) => Some(noise),
          _ => None,
        };
        let (since, generation) = (cache.since(task.key.1), cache.generation);
        Job { since, generation, world: world.clone(), key: task.key, noise }
      }));
    }
  }

  /// The facts of a region, once every layer of `kinds` is there.
  pub fn facts(&self, region: RegionPos, kinds: &[LayerKind]) -> Option<Facts> {
    let (layers, stamp) = self.cache.get(region, kinds)?;
    let mut facts = Facts { stamp, ..Facts::default() };
    for layer in layers {
      match layer.clone() {
        Layer::Ecoregions(layer) => facts.ecoregions = Some(layer),
        Layer::RegionClimates(layer) => facts.region_climates = Some(layer),
        Layer::Noise(layer) => facts.noise = Some(layer),
        Layer::Surface(layer) => facts.surface = Some(layer),
        Layer::Biomes(layer) => facts.biomes = Some(layer),
        Layer::Watershed(layer) => facts.watershed = Some(layer),
      }
    }
    Some(facts)
  }
}

#[cfg(test)]
mod tests {
  use std::time::{Duration, Instant};

  use super::*;

  use LayerKind::{Biomes, Noise, Watershed};

  const FAST: LayerKind = LayerKind::Surface { accurate: false };
  const ACCURATE: LayerKind = LayerKind::Surface { accurate: true };

  fn region(x: i32) -> RegionPos { RegionPos::new(0, x, 0) }

  /// A row of regions from `min` to `max`.
  fn demand(min: i32, max: i32, layers: &[LayerKind]) -> Demand {
    let area = Area { level: 0, min: (min, 0), max: (max, 0) };
    Demand { area, layers: layers.to_vec() }
  }

  fn queued(cache: &Cache<u32>) -> Vec<(i32, LayerKind)> {
    cache.queue().iter().map(|task| (task.key.0.x, task.key.1)).collect()
  }

  fn insert(cache: &mut Cache<u32>, x: i32, kind: LayerKind) {
    assert!(cache.insert(cache.generation, (region(x), kind), 0, 10));
  }

  /// Generates everything that is queued, until nothing is missing.
  fn finish(cache: &mut Cache<u32>) {
    while let Some(task) = cache.queue().first() {
      let (region, kind) = task.key;
      insert(cache, region.x, kind);
    }
  }

  fn cached(cache: &Cache<u32>, x: i32, kind: LayerKind) -> bool {
    cache.get(region(x), &[kind]).is_some()
  }

  #[test]
  fn regions_are_completed_from_the_center() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 2, &[Biomes, FAST, Biomes]));
    assert_eq!(
      queued(&cache),
      [(1, FAST), (1, Biomes), (0, FAST), (0, Biomes), (2, FAST), (2, Biomes)]
    );
  }

  #[test]
  fn only_missing_layers_are_queued() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 2, &[Biomes]));
    finish(&mut cache);

    // As when an overlay is enabled over an area that is partly sampled.
    cache.set_demand(demand(0, 3, &[Biomes, FAST]));
    assert_eq!(queued(&cache), [(1, FAST), (0, FAST), (2, FAST), (3, FAST), (3, Biomes)]);
  }

  #[test]
  fn watershed_waits_for_noise() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 1, &[Watershed, Noise]));
    assert_eq!(queued(&cache), [(0, Noise), (1, Noise)]);

    assert!(cache.insert(0, (region(1), Noise), 7, 10));
    let tasks = cache.queue();
    let tasks: Vec<_> = tasks.iter().map(|t| (t.key.0.x, t.key.1, t.noise)).collect();
    assert_eq!(tasks, [(0, Noise, None), (1, Watershed, Some(7))]);
  }

  #[test]
  fn watershed_alone_is_queued_without_noise() {
    let mut cache: Cache<u32> = Cache::new(1000);
    cache.set_demand(demand(0, 0, &[Watershed]));
    assert_eq!(queued(&cache), [(0, Watershed)]);
    assert!(cache.queue()[0].noise.is_none());
  }

  #[test]
  fn watershed_is_queued_with_its_region() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 1, &[Watershed, Noise, Biomes]));
    assert_eq!(queued(&cache), [(0, Noise), (0, Biomes), (1, Noise), (1, Biomes)]);
    insert(&mut cache, 0, Noise);
    assert_eq!(queued(&cache), [(0, Biomes), (0, Watershed), (1, Noise), (1, Biomes)]);
  }

  #[test]
  fn views_share_layers() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 1, &[FAST, Biomes]));
    finish(&mut cache);

    // Another mode, which only needs what is missing.
    assert!(cache.set_demand(demand(0, 1, &[FAST, Noise])));
    assert_eq!(queued(&cache), [(0, Noise), (1, Noise)]);

    // Panning, which only needs the new region.
    cache.set_demand(demand(1, 2, &[FAST, Biomes]));
    assert_eq!(queued(&cache), [(2, FAST), (2, Biomes)]);

    assert!(!cache.set_demand(demand(1, 2, &[FAST, Biomes])));
  }

  #[test]
  fn accurate_height_only_changes_the_surface() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 0, &[FAST, Biomes]));
    finish(&mut cache);
    let (_, fast) = cache.get(region(0), &[FAST, Biomes]).unwrap();

    cache.set_demand(demand(0, 0, &[ACCURATE, Biomes]));
    assert_eq!(queued(&cache), [(0, ACCURATE)]);
    assert!(cache.get(region(0), &[ACCURATE, Biomes]).is_none());
    finish(&mut cache);
    let (_, accurate) = cache.get(region(0), &[ACCURATE, Biomes]).unwrap();
    assert_ne!(fast, accurate);

    // Both are kept, so switching back is instant.
    cache.set_demand(demand(0, 0, &[FAST, Biomes]));
    assert!(queued(&cache).is_empty());
    assert_eq!(cache.get(region(0), &[FAST, Biomes]).unwrap().1, fast);
  }

  #[test]
  fn stale_results_are_dropped() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 0, &[Noise]));
    finish(&mut cache);
    let (_, before) = cache.get(region(0), &[Noise]).unwrap();

    cache.next_generation(|_| true);
    assert_eq!(cache.bytes, 0);
    assert_eq!(queued(&cache), [(0, Noise)]);
    assert!(!cache.insert(0, (region(0), Noise), 0, 10));
    assert!(!cached(&cache, 0, Noise));

    insert(&mut cache, 0, Noise);
    assert_ne!(cache.get(region(0), &[Noise]).unwrap().1, before);
  }

  #[test]
  fn only_stale_kinds_are_dropped() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 0, &[Noise, Biomes]));
    finish(&mut cache);
    let (_, noise) = cache.get(region(0), &[Noise]).unwrap();

    cache.next_generation(|kind| kind == Biomes);
    assert_eq!(cache.bytes, 10);
    assert_eq!(queued(&cache), [(0, Biomes)]);
    assert_eq!(cache.get(region(0), &[Noise]).unwrap().1, noise);
    assert!(!cache.complete());
    // Biomes of before the change are stale, but noise of then is not.
    assert!(!cache.insert(0, (region(0), Biomes), 0, 10));
    assert!(cache.insert(0, (region(1), Noise), 0, 10));
    insert(&mut cache, 0, Biomes);
    assert!(cache.complete());
  }

  #[test]
  fn a_layer_that_is_cached_is_not_replaced() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 0, &[Noise]));
    insert(&mut cache, 0, Noise);
    let (_, stamp) = cache.get(region(0), &[Noise]).unwrap();
    assert!(!cache.insert(0, (region(0), Noise), 1, 10));
    assert_eq!(cache.get(region(0), &[Noise]).unwrap().1, stamp);
    assert_eq!(cache.bytes, 10);
  }

  #[test]
  fn least_recently_wanted_layers_are_evicted() {
    // Room for four layers of 10 bytes, and eviction goes down to 36.
    let mut cache = Cache::new(40);
    for x in 0..4 {
      cache.set_demand(demand(x, x, &[Noise]));
      insert(&mut cache, x, Noise);
      cache.evict();
    }
    // Wanted again, so it is now newer than 1 and 2.
    cache.set_demand(demand(0, 0, &[Noise]));

    cache.set_demand(demand(4, 4, &[Noise]));
    insert(&mut cache, 4, Noise);
    cache.evict();
    let left: Vec<i32> = (0..5).filter(|&x| cached(&cache, x, Noise)).collect();
    assert_eq!(left, [0, 3, 4]);
    assert_eq!(cache.bytes, 30);
  }

  #[test]
  fn layers_on_screen_are_never_evicted() {
    let mut cache = Cache::new(15);
    cache.set_demand(demand(0, 3, &[Noise, Biomes]));
    finish(&mut cache);
    cache.evict();
    assert_eq!(cache.bytes, 80);
    assert!(queued(&cache).is_empty());

    cache.set_demand(demand(0, 0, &[Noise]));
    cache.evict();
    assert_eq!(cache.bytes, 10);
    assert!(cached(&cache, 0, Noise));
  }

  #[test]
  fn store_generates_what_is_wanted() {
    let ctx = egui::Context::default();
    let mut store = Store::new(&ctx, &Arc::new(World::new(1234)));
    let demand = demand(0, 1, &[Noise]);
    let mut stamps = vec![];
    for seed in [1234, 5678] {
      if seed != 1234 {
        store.set_world(&ctx, &Arc::new(World::new(seed)));
        assert!(store.facts(region(0), &[Noise]).is_none());
      }
      let facts = wait(|facts: &mut Vec<Facts>| {
        store.update(demand.clone());
        *facts = (0..2).filter_map(|x| store.facts(region(x), &[Noise])).collect();
        facts.len() == 2
      });
      assert!(facts[0].noise.is_some() && facts[0].surface.is_none());
      stamps.push(facts[0].stamp);
    }
    assert_ne!(stamps[0], stamps[1]);
  }

  /// Calls `poll` until it returns true.
  fn wait<T: Default>(mut poll: impl FnMut(&mut T) -> bool) -> T {
    let start = Instant::now();
    let mut value = T::default();
    while !poll(&mut value) {
      assert!(start.elapsed() < Duration::from_secs(60), "timed out");
      std::thread::sleep(Duration::from_millis(5));
    }
    value
  }
}
