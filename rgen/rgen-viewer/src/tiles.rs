//! The cache of rendered tiles, and the threads that fill it.
//!
//! A [`Tiles`] belongs to one world. Dropping it stops its threads, so a world
//! is changed by making a new one.

use std::{collections::HashMap, sync::Arc};

use eframe::egui::{self, TextureHandle, TextureOptions};

use crate::{
  contours::Contour,
  pool::Pool,
  region::RegionPos,
  render::{RenderMode, RenderOptions, RenderSettings, TileImage, render_tile},
  world::World,
};

const POOL_SIZE: usize = 32;

/// The texture memory that tiles may use before the least recently shown ones
/// are dropped. Tiles that are wanted now are kept even if this is exceeded.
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
}

struct Entry {
  texture:  TextureHandle,
  contours: Vec<Contour>,
  /// The last frame this was wanted in.
  used:     u64,
}

impl Entry {
  fn bytes(&self) -> usize {
    self.texture.byte_size() + self.contours.iter().map(Contour::byte_size).sum::<usize>()
  }
}

pub struct Tiles {
  pool: Pool<(RenderSettings, RegionPos), TileImage>,

  /// Tiles rendered with `options`, per mode and level, so that switching back
  /// to one is instant.
  cache:   HashMap<(RenderMode, RegionPos), Entry>,
  /// The size of the textures in `cache`.
  bytes:   usize,
  frame:   u64,
  options: Option<RenderOptions>,
  /// What the queue was last built for.
  wanted:  Option<(RenderSettings, Area)>,
}

impl Tiles {
  pub fn new(ctx: &egui::Context, world: &Arc<World>) -> Tiles {
    let world = world.clone();
    let pool =
      Pool::new(ctx, POOL_SIZE, move |&(settings, region)| render_tile(&world, settings, region));
    Tiles { pool, cache: HashMap::new(), bytes: 0, frame: 0, options: None, wanted: None }
  }

  /// Takes the finished tiles, and queues the missing ones in `area`. This is
  /// called every frame.
  pub fn update(&mut self, ctx: &egui::Context, settings: RenderSettings, area: Area) {
    self.frame += 1;
    if self.options != Some(settings.options) {
      self.options = Some(settings.options);
      self.cache.clear();
      self.bytes = 0;
    }

    // Marked before anything is dropped, so what's on screen stays.
    for region in area.regions() {
      if let Some(entry) = self.cache.get_mut(&(settings.mode, region)) {
        entry.used = self.frame;
      }
    }

    for ((settings, region), tile) in self.pool.finished() {
      // Tiles that were in flight while the options changed are stale.
      if Some(settings.options) == self.options {
        // The topographic map is smoothed, to go with its smooth contours.
        let filter = match settings.mode {
          RenderMode::Topo => TextureOptions::LINEAR,
          _ => TextureOptions::NEAREST,
        };
        let texture = ctx.load_texture("tile", tile.image, filter);
        let entry = Entry { texture, contours: tile.contours, used: self.frame };
        self.bytes += entry.bytes();
        if let Some(old) = self.cache.insert((settings.mode, region), entry) {
          self.bytes -= old.bytes();
        }
      }
    }
    self.evict();

    if self.wanted == Some((settings, area)) {
      return;
    }
    self.wanted = Some((settings, area));

    let mut pending: Vec<RegionPos> =
      area.regions().filter(|&region| !self.cache.contains_key(&(settings.mode, region))).collect();
    // Render from the center of the screen outwards.
    let center = ((area.min.0 + area.max.0) / 2, (area.min.1 + area.max.1) / 2);
    pending.sort_by_key(|region| (region.x - center.0).pow(2) + (region.z - center.1).pow(2));

    self.pool.set(pending.into_iter().map(|region| (settings, region)));
  }

  /// Drops the least recently used tiles until the cache fits its budget.
  fn evict(&mut self) {
    if self.bytes <= CACHE_BYTES {
      return;
    }
    let mut old: Vec<(u64, (RenderMode, RegionPos))> = self
      .cache
      .iter()
      .filter(|(_, entry)| entry.used != self.frame)
      .map(|(&key, entry)| (entry.used, key))
      .collect();
    old.sort_unstable_by_key(|&(used, _)| used);
    // Drop a little extra, so this doesn't run for every new tile.
    for (_, key) in old {
      if self.bytes <= CACHE_BYTES / 10 * 9 {
        break;
      }
      if let Some(entry) = self.cache.remove(&key) {
        self.bytes -= entry.bytes();
      }
    }
  }

  pub fn get(&self, mode: RenderMode, region: RegionPos) -> Option<&TextureHandle> {
    self.cache.get(&(mode, region)).map(|entry| &entry.texture)
  }

  /// The contour lines of a tile, if it is ready.
  pub fn contours(&self, mode: RenderMode, region: RegionPos) -> &[Contour] {
    self.cache.get(&(mode, region)).map_or(&[], |entry| &entry.contours)
  }

  /// Every cached tile of `mode`.
  pub fn cached(&self, mode: RenderMode) -> impl Iterator<Item = (RegionPos, &TextureHandle)> {
    self
      .cache
      .iter()
      .filter(move |((cached, _), _)| *cached == mode)
      .map(|(&(_, region), entry)| (region, &entry.texture))
  }
}
