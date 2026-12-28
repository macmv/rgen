//! What is known about the block under the mouse.

use std::{
  hash::{Hash, Hasher},
  sync::Arc,
};

use eframe::egui;
use rgen_base::Pos;
use rgen_biome::ELEVATION_SPACING;

use crate::{pool::Pool, render::RenderMode, world::World};

/// What is wanted about which block.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct HoverRequest {
  pub pos:      Pos,
  pub accurate: bool,
  /// Some modes have readouts of their own.
  pub mode:     RenderMode,
}

impl Hash for HoverRequest {
  fn hash<H: Hasher>(&self, state: &mut H) {
    (self.pos.x, self.pos.y, self.pos.z, self.accurate, self.mode).hash(state);
  }
}

/// Samples the block under the mouse off the UI thread, as runoff can take a
/// long time.
pub struct HoverSampler {
  pool:      Pool<HoverRequest, Hover>,
  requested: Option<HoverRequest>,
  latest:    Option<(HoverRequest, Hover)>,
}

impl HoverSampler {
  pub fn new(ctx: &egui::Context, world: &Arc<World>) -> HoverSampler {
    HoverSampler { pool: new_pool(ctx, world), requested: None, latest: None }
  }

  /// Samples another world from now on. The last sample stays until then.
  pub fn set_world(&mut self, ctx: &egui::Context, world: &Arc<World>) {
    self.pool = new_pool(ctx, world);
    self.requested = None;
  }

  /// Sets the block under the mouse, or `None` if the mouse is off the map.
  pub fn update(&mut self, ctx: &egui::Context, request: Option<HoverRequest>) {
    if self.requested != request {
      self.requested = request;
      self.pool.set(request);
      // The panel showing it has already been drawn.
      ctx.request_repaint();
    }
    if let Some(latest) = self.pool.finished().pop() {
      self.latest = Some(latest);
      ctx.request_repaint();
    }
    if self.requested.is_none() {
      self.latest = None;
    }
  }

  /// The block under the mouse.
  pub fn pos(&self) -> Option<Pos> { self.requested.map(|r| r.pos) }

  /// The last block that was sampled. This may lag behind [`Self::pos`].
  pub fn latest(&self) -> Option<&Hover> { self.latest.as_ref().map(|(_, hover)| hover) }

  /// Whether [`Self::latest`] is behind.
  pub fn sampling(&self) -> bool { self.requested != self.latest.as_ref().map(|(r, _)| *r) }
}

fn new_pool(ctx: &egui::Context, world: &Arc<World>) -> Pool<HoverRequest, Hover> {
  let world = world.clone();
  Pool::new(ctx, 1, move |&request| Hover::new(&world, request))
}

pub struct Hover {
  pub rows:  Vec<(&'static str, String)>,
  /// The drainage sample nearest the block, and the one it flows to, in the
  /// modes that show this.
  pub arrow: Option<(RenderMode, Pos, Pos)>,
  /// The continentalness, erosion, and peaks and valleys of the block.
  pub noise: [f64; 3],
}

impl Hover {
  fn new(world: &World, request: HoverRequest) -> Hover {
    let HoverRequest { pos, accurate, mode } = request;
    world.enter();
    let g = &world.generator;
    let chunk = pos.chunk();
    let surface = world.surface(pos, accurate);
    let water = if surface.water { " (water)" } else { "" };
    let mask = if g.is_continent_land(pos) { "Land" } else { "Ocean" };
    let noise = [g.sample_continentalness(pos), g.sample_erosion(pos), g.sample_peaks_valleys(pos)];
    let biome = g.choose_biome(pos);
    let mut rows = vec![
      ("Block", format!("{}, {}", pos.x, pos.z)),
      ("Chunk", format!("{}, {}", chunk.x, chunk.z)),
      ("Height", format!("{:.2}{water}", surface.height)),
      ("Biome", biome.display_name.to_string()),
      ("Biome ID", biome.name.to_string()),
      ("Geography", format!("{:?}", g.geographic_type(pos))),
      ("Climate", format!("{:?}", g.climate_type(pos))),
      ("Continentalness", format!("{:.5}", noise[0])),
      ("Erosion", format!("{:.5}", noise[1])),
      ("Peaks and valleys", format!("{:.5}", noise[2])),
      ("Continent mask", mask.to_string()),
      ("Broad elevation", format!("Y {:.1}", g.broad_elevation(pos))),
    ];

    let mut arrow = None;
    if matches!(mode, RenderMode::Drainage | RenderMode::Runoff) {
      let drainage = g.drainage(pos);
      let (dx, dz) = drainage.direction;
      let nearest = |v: i32| (v + ELEVATION_SPACING / 2).div_euclid(ELEVATION_SPACING);
      let from =
        Pos::new(nearest(pos.x) * ELEVATION_SPACING, 0, nearest(pos.z) * ELEVATION_SPACING);
      let to =
        from + Pos::new(i32::from(dx) * ELEVATION_SPACING, 0, i32::from(dz) * ELEVATION_SPACING);
      arrow = Some((mode, from, to));

      if mode == RenderMode::Drainage {
        rows.push(("Downstream step", format!("{dx}, {dz}")));
        rows.push(("Outlet", format!("{}, {}", drainage.outlet.0, drainage.outlet.1)));
        rows.push(("Spill height", format!("Y {:.1}", drainage.spill_y)));
      }
    }
    if matches!(mode, RenderMode::Runoff | RenderMode::Channels | RenderMode::RiverNetwork) {
      let runoff = g.runoff(pos);
      let area = runoff * (ELEVATION_SPACING * ELEVATION_SPACING) as u64;
      rows.push(("Runoff", format!("{runoff} units")));
      rows.push(("Upstream area", format!("{area} blocks^2")));
    }

    Hover { rows, arrow, noise }
  }
}
