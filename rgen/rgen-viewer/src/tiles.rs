//! The cache of rendered tiles, and the threads that fill it.
//!
//! A [`Tiles`] belongs to one world. Dropping it stops its threads, so a world
//! is changed by making a new one.

use std::{collections::HashMap, sync::Arc};

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};

use crate::{
  pool::Pool,
  region::RegionPos,
  render::{RenderMode, RenderOptions, RenderSettings, render_tile},
  world::World,
};

const POOL_SIZE: usize = 32;

/// The regions that are on screen, or nearly so.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Area {
  pub min: RegionPos,
  pub max: RegionPos,
}

pub struct Tiles {
  pool: Pool<(RenderSettings, RegionPos), ColorImage>,

  /// Tiles rendered with `options`, per mode, so that switching back to a mode
  /// is instant.
  cache:   HashMap<RenderMode, HashMap<RegionPos, TextureHandle>>,
  options: Option<RenderOptions>,
  /// What the queue was last built for.
  wanted:  Option<(RenderSettings, Area)>,
}

impl Tiles {
  pub fn new(ctx: &egui::Context, world: &Arc<World>) -> Tiles {
    let world = world.clone();
    let pool =
      Pool::new(ctx, POOL_SIZE, move |&(settings, region)| render_tile(&world, settings, region));
    Tiles { pool, cache: HashMap::new(), options: None, wanted: None }
  }

  /// Takes the finished tiles, and queues the missing ones in `area`. This is
  /// called every frame.
  pub fn update(&mut self, ctx: &egui::Context, settings: RenderSettings, area: Area) {
    if self.options != Some(settings.options) {
      self.options = Some(settings.options);
      self.cache.clear();
    }

    for ((settings, region), image) in self.pool.finished() {
      // Tiles that were in flight while the options changed are stale.
      if Some(settings.options) == self.options {
        let texture = ctx.load_texture("tile", image, TextureOptions::NEAREST);
        self.cache.entry(settings.mode).or_default().insert(region, texture);
      }
    }

    if self.wanted == Some((settings, area)) {
      return;
    }
    self.wanted = Some((settings, area));

    let cached = self.cache.get(&settings.mode);
    let mut pending: Vec<RegionPos> = (area.min.x..=area.max.x)
      .flat_map(|x| (area.min.z..=area.max.z).map(move |z| RegionPos::new(x, z)))
      .filter(|region| !cached.is_some_and(|cached| cached.contains_key(region)))
      .collect();
    // Render from the center of the screen outwards.
    let center = (area.min + area.max) / 2;
    pending.sort_by_key(|&region| {
      let offset = region - center;
      offset.x * offset.x + offset.z * offset.z
    });

    self.pool.set(pending.into_iter().map(|region| (settings, region)));
  }

  pub fn get(&self, mode: RenderMode, region: RegionPos) -> Option<&TextureHandle> {
    self.cache.get(&mode)?.get(&region)
  }
}
