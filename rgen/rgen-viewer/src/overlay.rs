//! The channel lines and elevation points drawn over the watershed modes.
//!
//! Working out runoff means following every channel back to its sources, which
//! is far too slow to do while drawing a frame. So the world is split into
//! squares, which a thread samples one at a time.

use std::{
  collections::{HashMap, HashSet},
  sync::Arc,
};

use eframe::egui::{self, Painter, Rect, Shape, Stroke, Vec2};
use rgen_base::Pos;
use rgen_biome::ELEVATION_SPACING;

use crate::{
  color::Color,
  legend::{NETWORK_CLASSES, network_line, point_color, runoff_line},
  map::MapView,
  pool::Pool,
  render::RenderMode,
  world::World,
};

/// Drainage samples along one side of a square.
const SAMPLES: i32 = 8;
/// The width of a square, in blocks.
const SPAN: i32 = SAMPLES * ELEVATION_SPACING;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Layer {
  /// Straight links from each drainage sample to the next one downstream.
  Links,
  /// The paths that channels are carved along.
  Paths,
  /// The broad elevation at each drainage sample.
  Points,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Square {
  layer: Layer,
  x:     i32,
  z:     i32,
}

enum Samples {
  /// The path downstream from each sample, and its runoff.
  Lines(Vec<(Vec<(i32, i32)>, u64)>),
  /// The position and height of each sample.
  Points(Vec<((i32, i32), f64)>),
}

pub struct Overlay {
  pool:   Pool<Square, Samples>,
  cache:  HashMap<Square, Samples>,
  /// The squares of the cache that were sampled from another world. They are
  /// drawn until they are sampled again.
  stale:  HashSet<Square>,
  /// What the queue was last built for.
  queued: Vec<Square>,
}

impl Overlay {
  pub fn new(ctx: &egui::Context, world: &Arc<World>) -> Overlay {
    let pool = new_pool(ctx, world);
    Overlay { pool, cache: HashMap::new(), stale: HashSet::new(), queued: vec![] }
  }

  /// Samples another world from now on.
  pub fn set_world(&mut self, ctx: &egui::Context, world: &Arc<World>) {
    self.pool = new_pool(ctx, world);
    self.stale = self.cache.keys().copied().collect();
    self.queued.clear();
  }

  /// Draws what is ready of the overlay of `mode`, and queues the rest. Lines
  /// with less runoff than `threshold` are left out of channel paths.
  pub fn draw(
    &mut self,
    painter: &Painter,
    rect: Rect,
    view: &MapView,
    mode: RenderMode,
    threshold: u64,
    points: bool,
  ) {
    let (layer, padding, minimum) = match mode {
      // Lines start up to two samples outside of the squares on screen.
      RenderMode::Runoff => (Layer::Links, 2 * ELEVATION_SPACING, 1),
      RenderMode::Channels | RenderMode::WatershedChannels => {
        (Layer::Paths, 2 * ELEVATION_SPACING, threshold)
      }
      RenderMode::RiverNetwork => (Layer::Paths, 2 * ELEVATION_SPACING, 1),
      RenderMode::BroadElevation if points => (Layer::Points, 0, 1),
      _ => {
        self.queue(vec![]);
        return;
      }
    };

    for (square, samples) in self.pool.finished() {
      self.stale.remove(&square);
      self.cache.insert(square, samples);
    }

    let (min, max) = view.corners(rect);
    let square = |block: f64, offset: i32| (block.floor() as i32 + offset).div_euclid(SPAN);
    let xs = square(min.0, -padding)..=square(max.0, padding);
    let zs = square(min.1, -padding)..=square(max.1, padding);
    self.cache.retain(|s, _| xs.contains(&s.x) && zs.contains(&s.z));
    self.stale.retain(|s| self.cache.contains_key(s));

    let mut visible: Vec<Square> =
      xs.clone().flat_map(|x| zs.clone().map(move |z| Square { layer, x, z })).collect();
    // Sample from the center of the screen outwards.
    let center = ((xs.start() + xs.end()) / 2, (zs.start() + zs.end()) / 2);
    visible.sort_by_key(|s| (s.x - center.0).pow(2) + (s.z - center.1).pow(2));

    if mode == RenderMode::RiverNetwork {
      // One class at a time across all squares, so rivers stay on top.
      for class in 0..NETWORK_CLASSES.len() {
        for square in &visible {
          if let Some(Samples::Lines(lines)) = self.cache.get(square) {
            draw_network(painter, rect, view, lines, class);
          }
        }
      }
    } else {
      for square in &visible {
        match self.cache.get(square) {
          Some(Samples::Lines(lines)) => draw_lines(painter, rect, view, lines, minimum),
          Some(Samples::Points(points)) => draw_points(painter, rect, view, points),
          None => {}
        }
      }
    }

    let missing = visible
      .into_iter()
      .filter(|s| !self.cache.contains_key(s) || self.stale.contains(s))
      .collect();
    self.queue(missing);
  }

  fn queue(&mut self, squares: Vec<Square>) {
    // Squares that are being sampled are left out by the pool, so this only has
    // to be told when the list changes.
    if self.queued.iter().collect::<HashSet<_>>() != squares.iter().collect() {
      self.pool.set(squares.iter().copied());
      self.queued = squares;
    }
  }
}

fn new_pool(ctx: &egui::Context, world: &Arc<World>) -> Pool<Square, Samples> {
  let world = world.clone();
  // One thread, as the generator caches drainage per thread.
  Pool::new(ctx, 1, move |&square| sample(&world, square))
}

fn sample(world: &World, square: Square) -> Samples {
  world.enter();
  let g = &world.generator;
  let nodes = (0..SAMPLES * SAMPLES).map(|i| {
    let x = square.x * SPAN + i % SAMPLES * ELEVATION_SPACING;
    let z = square.z * SPAN + i / SAMPLES * ELEVATION_SPACING;
    Pos::new(x, 0, z)
  });

  if square.layer == Layer::Points {
    return Samples::Points(nodes.map(|n| ((n.x, n.z), g.broad_elevation(n))).collect());
  }

  let lines = nodes
    .filter(|&node| g.is_continent_land(node))
    .filter_map(|node| {
      let (dx, dz) = g.drainage(node).direction;
      if (dx, dz) == (0, 0) {
        return None;
      }
      let path = if square.layer == Layer::Paths {
        g.channel_path(node, (dx, dz)).to_vec()
      } else {
        let next =
          (node.x + i32::from(dx) * ELEVATION_SPACING, node.z + i32::from(dz) * ELEVATION_SPACING);
        vec![(node.x, node.z), next]
      };
      Some((path, g.runoff(node)))
    })
    .collect();
  Samples::Lines(lines)
}

fn draw_lines(
  painter: &Painter,
  rect: Rect,
  view: &MapView,
  lines: &[(Vec<(i32, i32)>, u64)],
  minimum: u64,
) {
  for (path, runoff) in lines {
    if *runoff < minimum {
      continue;
    }
    let (color, width) = runoff_line(*runoff);
    let points =
      path.iter().map(|&(x, z)| view.screen(rect, (f64::from(x), f64::from(z)))).collect();
    painter.add(Shape::line(points, Stroke::new(width, color.to_egui())));
  }
}

/// The lines of one class of the river network.
fn draw_network(
  painter: &Painter,
  rect: Rect,
  view: &MapView,
  lines: &[(Vec<(i32, i32)>, u64)],
  class: usize,
) {
  let color = Color::from_hex(NETWORK_CLASSES[class].1).to_egui();
  for (path, runoff) in lines {
    let (line_class, width) = network_line(*runoff);
    if line_class != class {
      continue;
    }
    let points: Vec<_> =
      path.iter().map(|&(x, z)| view.screen(rect, (f64::from(x), f64::from(z)))).collect();
    // Round off the ends and bends of wide lines, which are blunt otherwise.
    if width > 2.0 {
      for &point in &points {
        painter.circle_filled(point, width / 2.0, color);
      }
    }
    painter.add(Shape::line(points, Stroke::new(width, color)));
  }
}

fn draw_points(painter: &Painter, rect: Rect, view: &MapView, points: &[((i32, i32), f64)]) {
  for &((x, z), height) in points {
    let center = view.screen(rect, (f64::from(x), f64::from(z)));
    if rect.contains(center) {
      let point = Rect::from_center_size(center, Vec2::splat(5.0));
      painter.rect_filled(point, 0.0, point_color(height).to_egui());
    }
  }
}
