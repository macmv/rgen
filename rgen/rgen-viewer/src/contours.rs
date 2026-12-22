//! Contour lines: traced from a grid of height samples, and painted as lines
//! over whatever is below them. Nothing here knows about tiles or modes.
//!
//! Contours are kept as lines rather than painted into an image, so that they
//! are equally thin at every zoom. Which of them are drawn depends on the zoom
//! and on how steep the ground is, so they never merge into a solid mass.

use std::collections::HashMap;

use eframe::egui::{Color32, Painter, Rect, Shape, Stroke};

use crate::{
  color::Color,
  legend::{CONTOUR, INDEX_CONTOUR, NAVY},
  map::MapView,
  world::SEA_LEVEL,
};

/// The intervals that can be picked, in blocks. Each is a multiple of the ones
/// before it.
pub const INTERVALS: [i32; 4] = [5, 10, 20, 40];

/// Every fifth contour is an index contour, which is drawn heavier.
pub const INDEX_EVERY: i32 = 5;

/// Lines that would be closer than this, in pixels, are thinned out.
const MIN_SPACING: f64 = 4.0;

/// The interval to draw with. `picked` is `None` to pick one by zoom. A picked
/// interval is still coarsened when zoomed too far out for it.
pub fn interval(picked: Option<i32>, pixels_per_block: f64) -> i32 {
  let by_zoom = |limits: [f64; 3]| {
    INTERVALS[limits.iter().position(|&min| pixels_per_block >= min).unwrap_or(3)]
  };
  match picked {
    Some(picked) => picked.max(by_zoom([0.4, 0.2, 0.1])),
    None => by_zoom([1.5, 0.4, 0.15]),
  }
}

/// The finest contours that are worth tracing for samples `stride` blocks
/// apart.
pub fn trace_step(stride: i32) -> i32 {
  match stride {
    ..=2 => 5,
    3..=4 => 10,
    _ => 20,
  }
}

/// A piece of one contour line.
pub struct Contour {
  /// The height that this line follows.
  y:      i32,
  /// The steepest that the ground along this piece is, in blocks of rise per
  /// block.
  slope:  f32,
  /// Block positions.
  points: Vec<(f64, f64)>,
  /// The least and greatest x and z of the points.
  bounds: ((f64, f64), (f64, f64)),
}

/// How the lines are painted.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
  /// The brown lines of the topographic map.
  Topo,
  /// Translucent dark lines, which show up over the colors of any other mode.
  Overlay,
}

impl Style {
  /// The colors of the shore, a plain contour and an index contour.
  pub fn colors(self) -> [Color32; 3] {
    match self {
      // The shore is the color of the water, as a darker line would swallow
      // narrow rivers.
      Style::Topo => [NAVY, CONTOUR, INDEX_CONTOUR].map(|hex| Color::from_hex(hex).to_egui()),
      Style::Overlay => [90, 100, 180].map(Color32::from_black_alpha),
    }
  }
}

impl Contour {
  /// The memory that this line takes up.
  pub fn byte_size(&self) -> usize { size_of::<Contour>() + size_of_val(self.points.as_slice()) }
}

/// An edge between two neighboring samples, which a contour crosses.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Edge {
  x:     i32,
  z:     i32,
  /// Whether this goes south from the sample, rather than east.
  south: bool,
}

/// Heights are whole blocks, so a line is traced half a block below its height,
/// where the ground steps up to it.
fn threshold(y: i32) -> f64 { f64::from(y) - 0.5 }

/// The lines are started this far above sea level, as lower ones would crowd
/// the shore.
const LOWEST: f64 = SEA_LEVEL + 2.0;

/// Traces the contours of a square of `size` by `size` cells, whose corners are
/// samples `stride` blocks apart. The heights are given sample coordinates from
/// 0 to `size` inclusive, and sample (0, 0) is at the block position `origin`.
/// The shore is traced from `ground`, so that it matches the water that is
/// painted, and the rest from the smoother `relief`.
///
/// Neighboring squares share the samples between them, so their lines meet.
pub fn trace(
  ground: impl Fn(i32, i32) -> f64,
  relief: impl Fn(i32, i32) -> f64,
  size: i32,
  stride: i32,
  origin: (f64, f64),
) -> Vec<Contour> {
  let step = trace_step(stride);
  let shore = SEA_LEVEL as i32;
  let height = |y: i32, x: i32, z: i32| if y == shore { ground(x, z) } else { relief(x, z) };
  // Segments, grouped by the height and steepness of the lines.
  let mut segments: HashMap<(i32, i32), Vec<[Edge; 2]>> = HashMap::new();

  for z in 0..size {
    for x in 0..size {
      // Clockwise from the north west.
      let corners = [(x, z), (x + 1, z), (x + 1, z + 1), (x, z + 1)];
      let smooth = corners.map(|(x, z)| relief(x, z));
      let raw = corners.map(|(x, z)| ground(x, z));
      let range = |h: [f64; 4]| {
        h.into_iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, u), h| (l.min(h), u.max(h)))
      };
      let (low, high) = range(smooth);
      let (raw_low, raw_high) = range(raw);
      let at_shore = raw_low < threshold(shore) && raw_high >= threshold(shore);

      // The multiples of the step that pass through this cell.
      let first = (low.max(LOWEST) + 0.5) / f64::from(step);
      let last = (high + 0.5) / f64::from(step);
      let levels = (first.floor() as i32 + 1..=last.floor() as i32).map(|i| i * step);
      let mut levels = at_shore.then_some(shore).into_iter().chain(levels).peekable();
      if levels.peek().is_none() {
        continue;
      }

      let dx = (smooth[1] - smooth[0] + smooth[2] - smooth[3]) / 2.0;
      let dz = (smooth[3] - smooth[0] + smooth[2] - smooth[1]) / 2.0;
      let slope = dx.hypot(dz) / f64::from(stride);
      // Half octave steps, so that lines aren't broken up too much.
      let steepness = (slope.max(1.0 / 16.0).log2() * 2.0).ceil() as i32;

      let edges = [
        Edge { x, z, south: false },
        Edge { x: x + 1, z, south: true },
        Edge { x, z: z + 1, south: false },
        Edge { x, z, south: true },
      ];
      for y in levels {
        let h = if y == shore { raw } else { smooth };
        let above = h.map(|h| h >= threshold(y));
        // Edge `i` runs between corners `i` and `i + 1`.
        let crossed: Vec<usize> = (0..4).filter(|&i| above[i] != above[(i + 1) % 4]).collect();
        let lines = segments.entry((y, steepness)).or_default();
        match crossed[..] {
          [a, b] => lines.push([edges[a], edges[b]]),
          [a, b, c, d] => {
            // A saddle. The middle decides which corners are joined.
            let middle_above = h.iter().sum::<f64>() / 4.0 >= threshold(y);
            if middle_above == above[0] {
              lines.push([edges[a], edges[b]]);
              lines.push([edges[c], edges[d]]);
            } else {
              lines.push([edges[d], edges[a]]);
              lines.push([edges[b], edges[c]]);
            }
          }
          _ => {}
        }
      }
    }
  }

  let mut contours = vec![];
  for ((y, steepness), segments) in segments {
    let point = |edge: Edge| {
      let a = height(y, edge.x, edge.z);
      let (dx, dz) = if edge.south { (0, 1) } else { (1, 0) };
      let b = height(y, edge.x + dx, edge.z + dz);
      let t = ((threshold(y) - a) / (b - a)).clamp(0.0, 1.0);
      let at = |sample: i32, d: i32| (f64::from(sample) + f64::from(d) * t) * f64::from(stride);
      (origin.0 + at(edge.x, dx), origin.1 + at(edge.z, dz))
    };
    for chain in chains(&segments) {
      let points: Vec<_> = chain.into_iter().map(point).collect();
      let slope = 2.0_f32.powf(steepness as f32 / 2.0);
      let points = simplify(&points, 0.35 * f64::from(stride));
      let bounds = points.iter().fold((points[0], points[0]), |(min, max), &(x, z)| {
        ((min.0.min(x), min.1.min(z)), (max.0.max(x), max.1.max(z)))
      });
      contours.push(Contour { y, slope, points, bounds });
    }
  }
  contours
}

/// Joins segments that share edges into longer lines.
fn chains(segments: &[[Edge; 2]]) -> Vec<Vec<Edge>> {
  let mut at: HashMap<Edge, Vec<usize>> = HashMap::new();
  for (i, segment) in segments.iter().enumerate() {
    for &edge in segment {
      at.entry(edge).or_default().push(i);
    }
  }

  let mut used = vec![false; segments.len()];
  let mut chains = vec![];
  // Lines are started from their ends first. What is left over are loops.
  let ends = (0..segments.len()).filter(|&i| segments[i].iter().any(|edge| at[edge].len() == 1));
  for first in ends.chain(0..segments.len()) {
    if used[first] {
      continue;
    }
    let [a, b] = segments[first];
    let mut chain = if at[&a].len() == 1 { vec![a] } else { vec![b] };
    let mut next = Some(first);
    while let Some(i) = next {
      used[i] = true;
      let [a, b] = segments[i];
      let end = if chain.last() == Some(&a) { b } else { a };
      chain.push(end);
      next = at[&end].iter().copied().find(|&i| !used[i]);
    }
    chains.push(chain);
  }
  chains
}

/// Drops points that are within `tolerance` blocks of the line without them.
fn simplify(points: &[(f64, f64)], tolerance: f64) -> Vec<(f64, f64)> {
  let [first, .., last] = *points else { return points.to_vec() };
  let (dx, dz) = (last.0 - first.0, last.1 - first.1);
  let length = dx.hypot(dz);
  let distance = |p: (f64, f64)| {
    if length == 0.0 {
      (p.0 - first.0).hypot(p.1 - first.1)
    } else {
      ((p.0 - first.0) * dz - (p.1 - first.1) * dx).abs() / length
    }
  };
  let furthest =
    (1..points.len() - 1).map(|i| (i, distance(points[i]))).max_by(|(_, a), (_, b)| a.total_cmp(b));
  match furthest {
    Some((i, d)) if d > tolerance => {
      let mut out = simplify(&points[..=i], tolerance);
      out.pop();
      out.extend(simplify(&points[i..], tolerance));
      out
    }
    _ => vec![first, last],
  }
}

/// Draws the lines of `contours` that are wanted at this interval and zoom, and
/// that reach into `visible`. `rect` is that of the map.
pub fn draw<'a>(
  painter: &Painter,
  rect: Rect,
  visible: Rect,
  view: &MapView,
  contours: impl Iterator<Item = &'a Contour> + Clone,
  interval: i32,
  style: Style,
) {
  let pixels_per_block = view.zoom() * f64::from(painter.ctx().pixels_per_point());
  let shore = SEA_LEVEL as i32;
  let [shore_color, plain_color, index_color] = style.colors();
  let is_index = |y: i32| y != shore && y % (interval * INDEX_EVERY) == 0;

  // Index contours go on top.
  for index in [false, true] {
    let (color, width) = if index { (index_color, 1.6_f32) } else { (plain_color, 1.0) };
    for contour in contours.clone() {
      let (min, max) = contour.bounds;
      let bounds = Rect::from_min_max(view.screen(rect, min), view.screen(rect, max));
      if is_index(contour.y) != index || !bounds.intersects(visible) {
        continue;
      }
      let y = contour.y;
      if y != shore {
        // Where the ground is too steep for every line, only every fifth is
        // kept, then every tenth and so on.
        let spacing =
          |every: i32| f64::from(interval * every) / f64::from(contour.slope) * pixels_per_block;
        let every = [1, INDEX_EVERY, 2 * INDEX_EVERY, 4 * INDEX_EVERY]
          .into_iter()
          .find(|&every| spacing(every) >= MIN_SPACING);
        if every.is_none_or(|every| y % (interval * every) != 0) {
          continue;
        }
      }
      let color = if y == shore { shore_color } else { color };
      let points = contour.points.iter().map(|&point| view.screen(rect, point)).collect();
      painter.add(Shape::line(points, Stroke::new(width, color)));
    }
  }
}
