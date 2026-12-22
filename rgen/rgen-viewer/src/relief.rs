//! Hillshading. The brightness of a column comes only from the way its slope
//! faces, so that altitude never washes colors out.
//!
//! Heights are whole blocks, so land is made of flat terraces. Lit as they are,
//! every step would be a dark line, so the heights are smoothed first.

use crate::color::Color;

/// How much slopes are steepened before they are lit, as Minecraft terrain is
/// mostly gentle.
const EXAGGERATION: f64 = 2.0;

/// The direction towards the sun: north west, 45 degrees up. The axes are x
/// (east), up and z (south).
const LIGHT: (f64, f64, f64) = (-0.5, std::f64::consts::FRAC_1_SQRT_2, -0.5);

/// How many times [`smooth`] averages the grid.
pub const PASSES: i32 = 2;

/// How many samples to average in each direction, for samples `stride` blocks
/// apart. Coarse samples already skip over the terraces.
pub fn smoothing_radius(stride: i32) -> i32 {
  match stride {
    1 => 3,
    2 => 2,
    _ => 1,
  }
}

/// Averages a square grid of `size` by `size` heights with their neighbors,
/// [`PASSES`] times. Values within `PASSES * radius` of the edge are off, as
/// there is nothing past it to average with.
pub fn smooth(mut heights: Vec<f64>, size: usize, radius: i32) -> Vec<f64> {
  let radius = radius as usize;
  // Summed one window at a time, so that the same neighbors always give the
  // same result, and tiles meet exactly.
  let mean = |window: &[f64]| window.iter().sum::<f64>() / window.len() as f64;
  let average = |line: &[f64]| -> Vec<f64> {
    (0..size).map(|i| mean(&line[i.saturating_sub(radius)..(i + radius + 1).min(size)])).collect()
  };
  for _ in 0..PASSES {
    for row in heights.chunks_mut(size) {
      let averaged = average(row);
      row.copy_from_slice(&averaged);
    }
    for x in 0..size {
      let column: Vec<f64> = (0..size).map(|z| heights[z * size + x]).collect();
      for (z, value) in average(&column).into_iter().enumerate() {
        heights[z * size + x] = value;
      }
    }
  }
  heights
}

/// The rise per block eastwards and southwards, by Sobel's operator. `height`
/// is given offsets in samples, which are `stride` blocks apart.
pub fn gradient(height: impl Fn(i32, i32) -> f64, stride: i32) -> (f64, f64) {
  let side = |x: i32| height(x, -1) + 2.0 * height(x, 0) + height(x, 1);
  let end = |z: i32| height(-1, z) + 2.0 * height(0, z) + height(1, z);
  let span = 8.0 * f64::from(stride);
  ((side(1) - side(-1)) / span, (end(1) - end(-1)) / span)
}

/// Lights `color` according to a slope. Flat ground keeps its exact color,
/// slopes facing the sun are lightened and those facing away are darkened.
pub fn hillshade(color: Color, (dx, dz): (f64, f64), strength: f64) -> Color {
  let (nx, nz) = (-dx * EXAGGERATION, -dz * EXAGGERATION);
  let lambert = (nx * LIGHT.0 + LIGHT.1 + nz * LIGHT.2) / (nx * nx + 1.0 + nz * nz).sqrt();
  let delta = (lambert - LIGHT.1) * strength;
  if delta > 0.0 {
    // Highlights are gentler than shadows, to stay clear of white.
    color.fade(Color::from_hex(0xffffff), 1.0 - (delta * 0.6) as f32)
  } else {
    color.fade(Color::from_hex(0x000000), (1.0 + delta).max(0.5) as f32)
  }
}
