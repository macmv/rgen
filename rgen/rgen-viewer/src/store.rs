//! The cache of [fact layers](crate::facts), and the threads that generate them.
//!
//! The caller says what is on screen and which layers it shows with a
//! [`Demand`], and only the layers that are missing are generated. They are
//! cached by region and [`LayerKind`], so views share them.
//!
//! A [`Store`] is made once. A change that makes every layer stale, such as of
//! the seed, is a new generation, see [`Store::set_world`]. The store holds no
//! stale layers, so a caller that wants to keep showing the old image holds on
//! to its textures, and only replaces one once [`Store::facts`] returns the new
//! facts of its region.

// Nothing renders from these yet.
#![allow(dead_code)]

use std::{
  collections::{HashMap, HashSet},
  hash::{Hash, Hasher},
  sync::Arc,
};

use eframe::egui;

use crate::{
  facts::{self, BiomesLayer, Layer, LayerKind, NoiseLayer, SurfaceLayer, WatershedLayer},
  pool::Pool,
  region::RegionPos,
  tiles::Area,
  world::World,
};

const THREADS: usize = 32;

/// How many of the threads generate watershed layers. The generator caches
/// drainage per thread, so this bounds the memory that those caches take up.
const WATERSHED_THREADS: usize = 4;

/// The memory that layers may use before the least recently wanted ones are
/// dropped. Layers that are wanted now are kept even if this is exceeded.
const CACHE_BYTES: usize = 384 * 1024 * 1024;

/// What is on screen.
#[derive(Clone, PartialEq, Eq)]
pub struct Demand {
  pub area:     Area,
  /// The layers that the base mode needs of every region.
  pub base:     Vec<LayerKind>,
  /// The layers that the enabled overlays need of every region. These are
  /// generated after all of the base layers, and may repeat some of them.
  pub overlays: Vec<LayerKind>,
}

/// Identifies the exact data in a [`Facts`]. An image that was painted from
/// facts is out of date when the facts of its region have another stamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Stamp([u64; SLOTS]);

/// The layers of one region that were asked for. The others are `None`.
#[derive(Clone)]
pub struct Facts {
  pub noise:     Option<Arc<NoiseLayer>>,
  pub surface:   Option<Arc<SurfaceLayer>>,
  pub biomes:    Option<Arc<BiomesLayer>>,
  pub watershed: Option<Arc<WatershedLayer>>,
  pub stamp:     Stamp,
}

/// The number of kinds of layer, not counting their settings.
const SLOTS: usize = 4;

/// The index of a kind of layer. A layer only depends on those of lower slots.
fn slot(kind: LayerKind) -> usize {
  match kind {
    LayerKind::Noise => 0,
    LayerKind::Surface { .. } => 1,
    LayerKind::Biomes => 2,
    LayerKind::Watershed => 3,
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
  generation: u64,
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
      demand: None,
      wanted: HashSet::new(),
      entries: HashMap::new(),
      bytes: 0,
      budget,
      tick: 0,
      serial: 0,
    }
  }

  /// Drops every layer, as they are all stale.
  fn next_generation(&mut self) {
    self.generation += 1;
    self.entries.clear();
    self.bytes = 0;
  }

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
      .flat_map(|region| {
        demand.base.iter().chain(&demand.overlays).map(move |&kind| (region, kind))
      })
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
    if generation != self.generation || self.entries.contains_key(&key) {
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

    let mut base = demand.base.clone();
    let mut overlays = demand.overlays.clone();
    overlays.retain(|kind| !base.contains(kind));
    // A base layer can't wait for an overlay one.
    if base.contains(&LayerKind::Watershed) && overlays.contains(&LayerKind::Noise) {
      overlays.retain(|&kind| kind != LayerKind::Noise);
      base.push(LayerKind::Noise);
    }
    for kinds in [&mut base, &mut overlays] {
      kinds.sort_by_key(|&kind| (slot(kind), kind != LayerKind::Surface { accurate: false }));
      kinds.dedup();
    }

    // From the center of the screen outwards.
    let area = demand.area;
    let center = ((area.min.0 + area.max.0) / 2, (area.min.1 + area.max.1) / 2);
    let mut regions: Vec<RegionPos> = area.regions().collect();
    regions.sort_by_key(|region| (region.x - center.0).pow(2) + (region.z - center.1).pow(2));

    let mut tasks = vec![];
    for kinds in [base, overlays] {
      for &region in &regions {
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
    }
    tasks
  }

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
/// same layer of the same generation, whatever noise they were given.
#[derive(Clone)]
struct Job {
  generation: u64,
  key:        Key,
  noise:      Option<Arc<NoiseLayer>>,
}

impl PartialEq for Job {
  fn eq(&self, other: &Job) -> bool { (self.generation, self.key) == (other.generation, other.key) }
}

impl Eq for Job {}

impl Hash for Job {
  fn hash<H: Hasher>(&self, state: &mut H) { (self.generation, self.key).hash(state) }
}

fn new_pool(ctx: &egui::Context, world: Arc<World>) -> Pool<Job, Vec<Layer>> {
  Pool::filtered(
    ctx,
    THREADS,
    |thread, job: &Job| thread < WATERSHED_THREADS || job.key.1 != LayerKind::Watershed,
    move |job: &Job| {
      let (region, kind) = job.key;
      facts::generate(&world, kind, region, job.noise.as_deref())
    },
  )
}

pub struct Store {
  cache: Cache<Layer>,
  pool:  Pool<Job, Vec<Layer>>,
  /// Set when the threads haven't been told what to do yet.
  dirty: bool,
}

impl Store {
  pub fn new(ctx: &egui::Context, world: &Arc<World>) -> Store {
    Store { cache: Cache::new(CACHE_BYTES), pool: new_pool(ctx, world.clone()), dirty: true }
  }

  /// Starts a new generation: every layer is dropped, and results that are
  /// still on their way are discarded. Call this when the seed changes, or
  /// anything else that changes what the generator returns.
  pub fn set_world(&mut self, ctx: &egui::Context, world: &Arc<World>) {
    self.cache.next_generation();
    // New threads, as the generator's caches are per thread and are only keyed
    // by seed. The old ones stop after their current job.
    self.pool = new_pool(ctx, world.clone());
    self.dirty = true;
  }

  /// Takes the finished layers, and queues the missing ones. This is called
  /// every frame. A repaint is requested whenever a layer finishes.
  pub fn update(&mut self, demand: Demand) {
    // First, so that eviction knows what is on screen.
    self.dirty |= self.cache.set_demand(demand);

    for (job, layers) in self.pool.finished() {
      for layer in layers {
        let bytes = layer.byte_size();
        self.cache.insert(job.generation, (job.key.0, layer.kind()), layer, bytes);
      }
      // Even if nothing was new, layers may be waiting for this one.
      self.dirty = true;
    }
    self.cache.evict();

    if std::mem::take(&mut self.dirty) {
      let generation = self.cache.generation;
      self.pool.set(self.cache.queue().into_iter().map(|task| {
        let noise = match task.noise {
          Some(Layer::Noise(noise)) => Some(noise),
          _ => None,
        };
        Job { generation, key: task.key, noise }
      }));
    }
  }

  /// The facts of a region, once every layer of `kinds` is there.
  pub fn facts(&self, region: RegionPos, kinds: &[LayerKind]) -> Option<Facts> {
    let (layers, stamp) = self.cache.get(region, kinds)?;
    let mut facts = Facts { noise: None, surface: None, biomes: None, watershed: None, stamp };
    for layer in layers {
      match layer.clone() {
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
  fn demand(min: i32, max: i32, base: &[LayerKind], overlays: &[LayerKind]) -> Demand {
    let area = Area { level: 0, min: (min, 0), max: (max, 0) };
    Demand { area, base: base.to_vec(), overlays: overlays.to_vec() }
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
  fn base_layers_come_first_from_the_center() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 2, &[FAST, Biomes], &[Noise, Biomes]));
    assert_eq!(
      queued(&cache),
      [
        (1, FAST),
        (1, Biomes),
        (0, FAST),
        (0, Biomes),
        (2, FAST),
        (2, Biomes),
        (1, Noise),
        (0, Noise),
        (2, Noise),
      ]
    );
  }

  #[test]
  fn watershed_waits_for_noise() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 1, &[Watershed, Noise], &[]));
    assert_eq!(queued(&cache), [(0, Noise), (1, Noise)]);

    assert!(cache.insert(0, (region(1), Noise), 7, 10));
    let tasks = cache.queue();
    let tasks: Vec<_> = tasks.iter().map(|t| (t.key.0.x, t.key.1, t.noise)).collect();
    assert_eq!(tasks, [(0, Noise, None), (1, Watershed, Some(7))]);
  }

  #[test]
  fn watershed_alone_is_queued_without_noise() {
    let mut cache: Cache<u32> = Cache::new(1000);
    cache.set_demand(demand(0, 0, &[Watershed], &[]));
    assert_eq!(queued(&cache), [(0, Watershed)]);
    assert!(cache.queue()[0].noise.is_none());
  }

  #[test]
  fn overlay_noise_of_a_base_watershed_is_base() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 1, &[Watershed], &[Noise, Biomes]));
    assert_eq!(queued(&cache), [(0, Noise), (1, Noise), (0, Biomes), (1, Biomes)]);
    insert(&mut cache, 0, Noise);
    // The watershed goes before the other noise, and before the overlays.
    assert_eq!(queued(&cache), [(0, Watershed), (1, Noise), (0, Biomes), (1, Biomes)]);
  }

  #[test]
  fn views_share_layers() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 1, &[FAST, Biomes], &[]));
    finish(&mut cache);

    // Another mode, which only needs what is missing.
    assert!(cache.set_demand(demand(0, 1, &[FAST], &[Noise])));
    assert_eq!(queued(&cache), [(0, Noise), (1, Noise)]);

    // Panning, which only needs the new region.
    cache.set_demand(demand(1, 2, &[FAST, Biomes], &[]));
    assert_eq!(queued(&cache), [(2, FAST), (2, Biomes)]);

    assert!(!cache.set_demand(demand(1, 2, &[FAST, Biomes], &[])));
  }

  #[test]
  fn accurate_height_only_changes_the_surface() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 0, &[FAST, Biomes], &[]));
    finish(&mut cache);
    let (_, fast) = cache.get(region(0), &[FAST, Biomes]).unwrap();

    cache.set_demand(demand(0, 0, &[ACCURATE, Biomes], &[]));
    assert_eq!(queued(&cache), [(0, ACCURATE)]);
    assert!(cache.get(region(0), &[ACCURATE, Biomes]).is_none());
    finish(&mut cache);
    let (_, accurate) = cache.get(region(0), &[ACCURATE, Biomes]).unwrap();
    assert_ne!(fast, accurate);

    // Both are kept, so switching back is instant.
    cache.set_demand(demand(0, 0, &[FAST, Biomes], &[]));
    assert!(queued(&cache).is_empty());
    assert_eq!(cache.get(region(0), &[FAST, Biomes]).unwrap().1, fast);
  }

  #[test]
  fn stale_results_are_dropped() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 0, &[Noise], &[]));
    finish(&mut cache);
    let (_, before) = cache.get(region(0), &[Noise]).unwrap();

    cache.next_generation();
    assert_eq!(cache.bytes, 0);
    assert_eq!(queued(&cache), [(0, Noise)]);
    assert!(!cache.insert(0, (region(0), Noise), 0, 10));
    assert!(!cached(&cache, 0, Noise));

    insert(&mut cache, 0, Noise);
    assert_ne!(cache.get(region(0), &[Noise]).unwrap().1, before);
  }

  #[test]
  fn a_layer_that_is_cached_is_not_replaced() {
    let mut cache = Cache::new(1000);
    cache.set_demand(demand(0, 0, &[Noise], &[]));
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
      cache.set_demand(demand(x, x, &[Noise], &[]));
      insert(&mut cache, x, Noise);
      cache.evict();
    }
    // Wanted again, so it is now newer than 1 and 2.
    cache.set_demand(demand(0, 0, &[Noise], &[]));

    cache.set_demand(demand(4, 4, &[Noise], &[]));
    insert(&mut cache, 4, Noise);
    cache.evict();
    let left: Vec<i32> = (0..5).filter(|&x| cached(&cache, x, Noise)).collect();
    assert_eq!(left, [0, 3, 4]);
    assert_eq!(cache.bytes, 30);
  }

  #[test]
  fn layers_on_screen_are_never_evicted() {
    let mut cache = Cache::new(15);
    cache.set_demand(demand(0, 3, &[Noise], &[Biomes]));
    finish(&mut cache);
    cache.evict();
    assert_eq!(cache.bytes, 80);
    assert!(queued(&cache).is_empty());

    cache.set_demand(demand(0, 0, &[Noise], &[]));
    cache.evict();
    assert_eq!(cache.bytes, 10);
    assert!(cached(&cache, 0, Noise));
  }

  #[test]
  fn threads_only_take_the_jobs_they_accept() {
    let ctx = egui::Context::default();
    let pool = Pool::filtered(
      &ctx,
      2,
      |thread, job: &u32| thread == 0 || *job < 10,
      |_| std::thread::current().id(),
    );
    pool.set([10, 1, 11, 2, 12]);
    let done = wait(|done: &mut Vec<_>| {
      done.extend(pool.finished());
      done.len() == 5
    });
    let large: HashSet<_> = done.iter().filter(|(job, _)| *job >= 10).map(|(_, id)| *id).collect();
    assert_eq!(large.len(), 1);
  }

  #[test]
  fn store_generates_what_is_wanted() {
    let ctx = egui::Context::default();
    let mut store = Store::new(&ctx, &Arc::new(World::new(1234)));
    let demand = demand(0, 1, &[Noise], &[]);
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
