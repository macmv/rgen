//! Rendering individual chunks in the world ends up being too expensive when
//! zooming out a bunch. So, we render square block regions instead.
//!
//! Every region is rendered from REGION_SIZExREGION_SIZE samples. When zoomed
//! out, the samples are spaced further apart, so each region covers more of the
//! world.
//!
//! These regions are unique to the viewier. They are smaller tha minecraft map
//! regions, and are entirely unrelated.

use rgen_base::Pos;

/// Samples along one side of a region.
pub const REGION_SIZE: i32 = 128;

/// The coarsest level, with samples 8 blocks apart.
pub const MAX_LEVEL: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegionPos {
  /// The samples of this region are `1 << level` blocks apart.
  pub level: u8,
  pub x:     i32,
  pub z:     i32,
}

impl RegionPos {
  pub fn new(level: u8, x: i32, z: i32) -> Self { RegionPos { level, x, z } }

  /// The level to draw with, so that there is at least one sample per pixel.
  pub fn level_for(blocks_per_pixel: f64) -> u8 {
    // Nudged, so that rounding doesn't pick a finer level at exact powers of
    // two.
    (blocks_per_pixel * 1.001).log2().floor().clamp(0.0, f64::from(MAX_LEVEL)) as u8
  }

  pub fn from_pos(pos: Pos, level: u8) -> Self {
    let span = REGION_SIZE << level;
    RegionPos::new(level, pos.x.div_euclid(span), pos.z.div_euclid(span))
  }

  /// Blocks between samples.
  pub fn stride(&self) -> i32 { 1 << self.level }

  /// The width of the region, in blocks.
  pub fn span(&self) -> i32 { REGION_SIZE << self.level }

  pub fn min_block_pos(&self) -> Pos { Pos::new(self.x * self.span(), 0, self.z * self.span()) }
}
