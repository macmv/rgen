//! What is known about the block under the mouse.

use std::{
  hash::{Hash, Hasher},
  sync::Arc,
};

use eframe::egui;
use rgen_base::Pos;

use crate::{pool::Pool, world::World};

/// What is wanted about which block.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct HoverRequest {
  pub pos:      Pos,
  pub accurate: bool,
}

impl Hash for HoverRequest {
  fn hash<H: Hasher>(&self, state: &mut H) {
    (self.pos.x, self.pos.y, self.pos.z, self.accurate).hash(state);
  }
}

/// Samples the block under the mouse off the UI thread.
pub struct HoverSampler {
  pool:      Pool<HoverRequest, Hover>,
  requested: Option<HoverRequest>,
  latest:    Option<Hover>,
}

impl HoverSampler {
  pub fn new(ctx: &egui::Context, world: &Arc<World>) -> HoverSampler {
    let world = world.clone();
    let pool = Pool::new(ctx, 1, move |&request| Hover::new(&world, request));
    HoverSampler { pool, requested: None, latest: None }
  }

  /// Sets the block under the mouse, or `None` if the mouse is off the map.
  pub fn update(&mut self, ctx: &egui::Context, request: Option<HoverRequest>) {
    if self.requested != request {
      self.requested = request;
      self.pool.set(request);
      // The panel showing it has already been drawn.
      ctx.request_repaint();
    }
    if let Some((_, hover)) = self.pool.finished().pop() {
      self.latest = Some(hover);
      ctx.request_repaint();
    }
    if self.requested.is_none() {
      self.latest = None;
    }
  }

  /// The block under the mouse.
  pub fn pos(&self) -> Option<Pos> { self.requested.map(|r| r.pos) }

  /// The last block that was sampled. This may lag behind [`Self::pos`].
  pub fn latest(&self) -> Option<&Hover> { self.latest.as_ref() }
}

pub struct Hover {
  pub rows: Vec<(&'static str, String)>,
}

impl Hover {
  fn new(world: &World, request: HoverRequest) -> Hover {
    let HoverRequest { pos, accurate } = request;
    let g = &world.generator;
    let chunk = pos.chunk();
    let surface = world.surface(pos, accurate);
    let water = if surface.water { " (water)" } else { "" };
    let rows = vec![
      ("Block", format!("{}, {}", pos.x, pos.z)),
      ("Chunk", format!("{}, {}", chunk.x, chunk.z)),
      ("Height", format!("{:.2}{water}", surface.height)),
      ("Biome", g.choose_biome(pos).name.to_string()),
      ("Geography", format!("{:?}", g.geographic_type(pos))),
      ("Climate", format!("{:?}", g.climate_type(pos))),
      ("Continentalness", format!("{:.5}", g.sample_continentalness(pos))),
      ("Erosion", format!("{:.5}", g.sample_erosion(pos))),
      ("Peaks and valleys", format!("{:.5}", g.sample_peaks_valleys(pos))),
    ];
    Hover { rows }
  }
}
