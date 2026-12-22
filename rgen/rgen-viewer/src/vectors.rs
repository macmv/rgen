use std::sync::Arc;

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Stroke, Vec2};
use rgen_biome::{DrainageVector, TerrainNoise};

use crate::{map::MapView, pool::Pool, world::World};

/// Left, top, right and bottom, in whole blocks.
type Bounds = [i32; 4];

pub struct VectorOverlay {
  /// Planning basins is slow, so it is done off the UI thread.
  pool:     Pool<Bounds, Vec<DrainageVector>>,
  /// The bounds last asked for.
  bounds:   Option<Bounds>,
  segments: Vec<DrainageVector>,
}

impl VectorOverlay {
  pub fn new(ctx: &egui::Context, world: &Arc<World>) -> Self {
    Self { pool: new_pool(ctx, world), bounds: None, segments: Vec::new() }
  }

  /// Plans another world from now on.
  pub fn set_world(&mut self, ctx: &egui::Context, world: &Arc<World>) {
    self.pool = new_pool(ctx, world);
    self.bounds = None;
  }

  pub fn draw(&mut self, painter: &Painter, rect: Rect, view: &MapView) {
    let (origin, (right, bottom)) = view.corners(rect);
    // Cache a padded viewport so toggling or small pans do not rebuild plans.
    // Replace the cache when zooming far in too; don't retain a world-sized
    // list.
    let refresh = self.bounds.is_none_or(|bounds| {
      let [x, z, r, b] = bounds.map(f64::from);
      origin.0 < x
        || origin.1 < z
        || right > r
        || bottom > b
        || (r - x) * (b - z) > (right - origin.0 + 512.0) * (bottom - origin.1 + 512.0) * 4.0
    });
    if refresh {
      let bounds = [
        (origin.0 - 256.0).floor() as i32,
        (origin.1 - 256.0).floor() as i32,
        (right + 256.0).ceil() as i32,
        (bottom + 256.0).ceil() as i32,
      ];
      self.bounds = Some(bounds);
      self.pool.set([bounds]);
    }
    // The old vectors stay up until the new ones are ready.
    if let Some((_, segments)) = self.pool.finished().pop() {
      self.segments = segments;
    }
    let shadow = Vec2::splat(1.0);
    for (index, s) in self.segments.iter().enumerate() {
      if s.from.0.min(s.to.0) > right
        || s.from.0.max(s.to.0) < origin.0
        || s.from.1.min(s.to.1) > bottom
        || s.from.1.max(s.to.1) < origin.1
      {
        continue;
      }
      let a = view.screen(rect, s.from);
      let b = view.screen(rect, s.to);
      // A dark one-pixel shadow keeps vectors readable on every map mode.
      painter.line_segment(
        [a + shadow, b + shadow],
        Stroke::new(1.0_f32, Color32::from_rgb(20, 25, 30)),
      );
      let color =
        if s.valley { Color32::from_rgb(255, 160, 65) } else { Color32::from_rgb(40, 235, 255) };
      let stroke = Stroke::new(1.0_f32, color);
      painter.line_segment([a, b], stroke);
      // Canonical pieces point upstream; arrows must point the opposite way.
      let delta = a - b;
      let length = delta.length();
      if index % 8 == 0 && length >= 10.0 {
        let unit = delta / length;
        let tip = Pos2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        for side in [-1.0, 1.0] {
          let tail = tip - unit * 6.0 + Vec2::new(-unit.y, unit.x) * side * 3.0;
          painter.line_segment([tip, tail], stroke);
        }
      }
    }
  }
}

fn new_pool(ctx: &egui::Context, world: &Arc<World>) -> Pool<Bounds, Vec<DrainageVector>> {
  let world = world.clone();
  let terrain = TerrainNoise::new(world.seed);
  Pool::new(ctx, 1, move |&[x, z, right, bottom]: &Bounds| {
    world.enter();
    let (x, z) = (f64::from(x), f64::from(z));
    terrain.drainage_vectors(x, z, f64::from(right) - x, f64::from(bottom) - z)
  })
}
