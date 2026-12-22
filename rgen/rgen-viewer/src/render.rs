//! Paints the facts of one region into an image, and traces its contour lines.
//! These are pure functions of the facts, which never call the generator and
//! know nothing about the screen.

use eframe::egui::{Color32, ColorImage};

use crate::{
  color::Color,
  contours::{self, Contour},
  facts::{LayerKind, PAINT_BORDER, SurfaceLayer},
  legend::{
    BEIGE, CHANNEL_LAND, HIGH_LAND, LAND, LOW_LAND, NAVY, OCEAN, RIVER_BLUE, TERRAIN_STOPS, WATER,
    basin_color, climate_color, geography_color,
  },
  region::{REGION_SIZE, RegionPos},
  relief,
  store::Facts,
  topo,
  world::SEA_LEVEL,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderMode {
  /// Renders biome colors.
  Biomes,

  /// Renders the continentalness map.
  Continentalness,
  Erosion,
  PeaksValleys,

  /// Renders the height of the surface.
  Height,

  /// Colors land by elevation, shaded by its slope from west to east.
  Terrain,

  /// A topographic map, with contour lines.
  Topo,

  /// Regions used for weighted biome selection.
  Voronoi,

  /// Renders the continent land/water mask.
  LandWater,
  /// Renders the elevation that drainage is planned with.
  BroadElevation,
  /// Colors land by where its water flows out.
  Drainage,
  /// Flat land and water, under straight links between drainage samples.
  Runoff,
  /// Flat land and water, under the curved paths of channels.
  Channels,
  /// `Channels`, with the land tinted by drainage basin.
  WatershedChannels,
  /// Plain land and sea, under the drainage paths of every node.
  RiverNetwork,

  /// Geographic category used for surface biome selection.
  Geography,

  /// Climate category used for surface biome selection.
  Climate,
}

/// Settings, other than the mode, that change what is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderOptions {
  pub water_hatch:     bool,
  /// Find the surface by scanning each column, rather than from the height
  /// function alone.
  pub accurate_height: bool,
  /// Trace contour lines in modes other than the topographic map, which always
  /// has them.
  pub contour_lines:   bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderSettings {
  pub mode:    RenderMode,
  pub options: RenderOptions,
}

impl RenderSettings {
  /// Whether contour lines are drawn.
  pub fn contour_lines(&self) -> bool {
    self.options.contour_lines || self.mode == RenderMode::Topo
  }
}

/// The layer that surfaces come from.
pub const fn surface_layer(accurate: bool) -> LayerKind { LayerKind::Surface { accurate } }

/// The color of a column of the terrain map. `west` is the height of the column
/// [`SHADE_SPAN`](crate::facts::SHADE_SPAN)
/// blocks west of it.
fn terrain_color(height: f64, west: f64, land: bool) -> Color32 {
  if height <= 63.0 {
    return Color::from_hex(if land { RIVER_BLUE } else { NAVY }).to_egui();
  }
  let rgb = |hex: u32| {
    let [_, r, g, b] = hex.to_be_bytes();
    [r, g, b].map(f64::from)
  };
  let above = TERRAIN_STOPS.partition_point(|&(y, _, _)| y < height);
  let (low, high) =
    (TERRAIN_STOPS[above.saturating_sub(1)], TERRAIN_STOPS[above.min(TERRAIN_STOPS.len() - 1)]);
  let t = if high.0 > low.0 { (height - low.0) / (high.0 - low.0) } else { 0.0 };
  let (low, high) = (rgb(low.1), rgb(high.1));
  let shade = (1.0 + (height - west.max(63.0)) / 14.0).clamp(0.6, 1.35);
  // Blended in f64 rather than with `Color`, to get exact channel values.
  let [r, g, b] = std::array::from_fn(|i| {
    let ramp = (low[i] * (1.0 - t) + high[i] * t).floor();
    (ramp * shade).min(255.0) as u8
  });
  Color32::from_rgb(r, g, b)
}

struct Tile {
  /// Samples painted past each edge.
  border: i32,
  scale:  i32,
  image:  ColorImage,
}

impl Tile {
  fn new(scale: i32, border: i32) -> Tile {
    let size = ((REGION_SIZE + border * 2) * scale) as usize;
    Tile { border, scale, image: ColorImage::new([size, size], Color32::BLACK) }
  }

  fn set(&mut self, x: i32, z: i32, color: Color) {
    let width = self.image.size[0];
    let (x, z) = (x + self.border * self.scale, z + self.border * self.scale);
    self.image.pixels[z as usize * width + x as usize] = color.to_egui();
  }
}

/// The layers that a mode can't be painted without.
pub fn base_layers(mode: RenderMode, accurate: bool) -> &'static [LayerKind] {
  use LayerKind::{Biomes, Noise, Watershed};

  const FAST: LayerKind = surface_layer(false);
  const ACCURATE: LayerKind = surface_layer(true);

  match mode {
    RenderMode::Biomes | RenderMode::Geography => &[Biomes],
    RenderMode::Height if accurate => &[ACCURATE],
    RenderMode::Height => &[FAST],
    RenderMode::Terrain | RenderMode::Topo if accurate => &[ACCURATE, Noise],
    RenderMode::Terrain | RenderMode::Topo => &[FAST, Noise],
    // The watershed is made from the noise, which is quicker to generate on
    // its own.
    RenderMode::BroadElevation | RenderMode::Drainage | RenderMode::WatershedChannels => {
      &[Noise, Watershed]
    }
    RenderMode::Climate
    | RenderMode::Voronoi
    | RenderMode::Continentalness
    | RenderMode::Erosion
    | RenderMode::PeaksValleys
    | RenderMode::LandWater
    | RenderMode::Runoff
    | RenderMode::Channels
    | RenderMode::RiverNetwork => &[Noise],
  }
}

/// Whether a mode is hillshaded once the surface is known. It can be painted
/// flat before then.
pub fn shaded(mode: RenderMode) -> bool {
  matches!(
    mode,
    RenderMode::Biomes | RenderMode::Height | RenderMode::Geography | RenderMode::Climate
  )
}

/// Whether water hatching can be drawn over a mode.
pub fn hatched(mode: RenderMode) -> bool { !matches!(mode, RenderMode::Voronoi | RenderMode::Topo) }

/// The smoothed heights of the land's shape, for hillshading and contours.
struct Relief {
  heights: Vec<f64>,
  border:  i32,
}

impl Relief {
  fn new(surface: &SurfaceLayer, stride: i32) -> Relief {
    let border = surface.border();
    let edge = -border..REGION_SIZE + border;
    // Water is flat, whatever the ground under it does.
    let heights = edge
      .clone()
      .flat_map(|z| edge.clone().map(move |x| surface.get(x, z).height.max(SEA_LEVEL)))
      .collect();
    let size = (REGION_SIZE + border * 2) as usize;
    let heights = relief::smooth(heights, size, relief::smoothing_radius(stride));
    Relief { heights, border }
  }

  fn get(&self, x: i32, z: i32) -> f64 {
    let size = REGION_SIZE + self.border * 2;
    self.heights[((z + self.border) * size + x + self.border) as usize]
  }
}

/// The color of the blank biome.
const BLANK: u32 = 0;

/// The image of one region. `facts` needs the [`base_layers`] of the mode. With
/// the surface as well, [`shaded`] modes are hillshaded, and water can be
/// hatched.
pub fn paint(mode: RenderMode, region: RegionPos, facts: &Facts, water_hatch: bool) -> ColorImage {
  let stride = region.stride();
  let surface = facts.surface.as_deref();
  let water_hatch = water_hatch && hatched(mode) && surface.is_some();
  // Zoomed out, a sample is barely a pixel, so there is no room to subdivide
  // it.
  let border = if mode == RenderMode::Topo { PAINT_BORDER } else { 0 };
  let mut tile = Tile::new(if water_hatch && region.level == 0 { 4 } else { 1 }, border);
  let scale = tile.scale;
  let relief = surface
    .filter(|_| shaded(mode) || mode == RenderMode::Topo)
    .map(|surface| Relief::new(surface, stride));

  for rel_x in -border..REGION_SIZE + border {
    for rel_z in -border..REGION_SIZE + border {
      let color = column_color(mode, facts, relief.as_ref(), rel_x, rel_z, stride);

      // The outline of water, on the sides where it meets land.
      let water = |dx, dz| surface.is_some_and(|surface| surface.get(rel_x + dx, rel_z + dz).water);
      let wet = water_hatch && water(0, 0);
      let border_left = wet && !water(-1, 0);
      let border_right = wet && !water(1, 0);
      let border_top = wet && !water(0, -1);
      let border_bottom = wet && !water(0, 1);
      // The hatching is spaced in samples, so it looks alike at every level.
      let phase = (region.x * REGION_SIZE + rel_x + region.z * REGION_SIZE + rel_z) * scale;

      for sub_x in 0..scale {
        for sub_z in 0..scale {
          let on_outline = (border_left && sub_x == 0)
            || (border_right && sub_x == scale - 1)
            || (border_top && sub_z == 0)
            || (border_bottom && sub_z == scale - 1);
          let on_hatch = wet && (phase + sub_x + sub_z).rem_euclid(12) < 2;
          let pixel = if on_outline {
            Color::from_hex(0x073b55)
          } else if on_hatch {
            color.fade(Color::from_hex(0x9be5ff), 0.35)
          } else {
            color
          };
          tile.set(rel_x * scale + sub_x, rel_z * scale + sub_z, pixel);
        }
      }
    }
  }

  tile.image
}

/// The color of one column of a region, which is `rel_x` and `rel_z` samples
/// into it.
fn column_color(
  mode: RenderMode,
  facts: &Facts,
  relief: Option<&Relief>,
  x: i32,
  z: i32,
  stride: i32,
) -> Color {
  const MISSING: &str = "the base layers of this mode are needed";

  let surface = || facts.surface.as_deref().expect(MISSING).get(x, z);
  let noise = || facts.noise.as_deref().expect(MISSING).get(x, z);
  let biomes = || facts.biomes.as_deref().expect(MISSING);
  let watershed = || facts.watershed.as_deref().expect(MISSING).get(x, z);
  let slope = |relief: &Relief| relief::gradient(|dx, dz| relief.get(x + dx, z + dz), stride);
  let lit = |color| match relief {
    Some(relief) => relief::hillshade(color, slope(relief), 0.65),
    None => color,
  };
  let ocean = Color::from_hex(OCEAN);

  match mode {
    RenderMode::Biomes => {
      let color = biomes().biome(x, z).color;
      let water = match facts.surface.as_deref() {
        Some(surface) => surface.get(x, z).water,
        // The blank biome, of the oceans, has no color of its own. Without the
        // surface, this is the only sign of water.
        None => color == BLANK,
      };
      lit(Color::from_hex(if water { WATER } else { color }))
    }
    RenderMode::Height => lit(Color::from_gray(surface().height as f32 / 256.0)),
    RenderMode::Topo => {
      topo::base_color(surface().height, noise().land, slope(relief.expect(MISSING)))
    }
    RenderMode::Terrain => {
      let surfaces = facts.surface.as_deref().expect(MISSING);
      let west = surfaces.west_height(x, z);
      Color::from_egui(terrain_color(surface().height, west, noise().land))
    }
    RenderMode::RiverNetwork => Color::from_hex(if noise().land { BEIGE } else { NAVY }),
    RenderMode::Geography => lit(geography_color(biomes().geography(x, z))),
    RenderMode::Climate => lit(climate_color(noise().climate)),
    RenderMode::Continentalness => Color::from_gray(noise().continentalness),
    RenderMode::Erosion => Color::from_gray(noise().erosion),
    RenderMode::PeaksValleys => Color::from_gray(noise().peaks_valleys),
    RenderMode::Voronoi => Color::from_hex(noise().region_roll).fade(Color::from_gray(0.65), 0.75),
    RenderMode::LandWater => Color::from_hex(if noise().land { LAND } else { OCEAN }),
    RenderMode::BroadElevation if noise().land => {
      let high = ((watershed().broad_elevation - 64.0) / 100.0).clamp(0.0, 1.0);
      Color::from_hex(HIGH_LAND).fade(Color::from_hex(LOW_LAND), high as f32)
    }
    RenderMode::Drainage => watershed().outlet.map_or(ocean, basin_color),
    RenderMode::WatershedChannels => watershed()
      .outlet
      .map_or(ocean, |outlet| basin_color(outlet).fade(Color::from_hex(CHANNEL_LAND), 0.45)),
    RenderMode::Runoff | RenderMode::Channels if noise().land => Color::from_hex(CHANNEL_LAND),
    RenderMode::BroadElevation | RenderMode::Runoff | RenderMode::Channels => ocean,
  }
}

/// The contour lines of one region.
pub fn contour_lines(region: RegionPos, surface: &SurfaceLayer) -> Vec<Contour> {
  let stride = region.stride();
  let relief = Relief::new(surface, stride);
  let min = region.min_block_pos();
  // Samples are at the middle of their pixel.
  let half = f64::from(stride) / 2.0;
  let origin = (f64::from(min.x) + half, f64::from(min.z) + half);
  contours::trace(
    |x, z| surface.get(x, z).height,
    |x, z| relief.get(x, z),
    REGION_SIZE,
    stride,
    origin,
  )
}

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use super::*;
  use crate::{
    facts::{NoiseLayer, SHADE_SPAN},
    world::World,
  };

  /// The terrain map is painted from the layers, and should show exactly what
  /// the generator has.
  #[test]
  fn terrain_matches_generator() {
    let world = World::new(1234);
    for level in [0, 3] {
      let region = RegionPos::new(level, -1, 1);
      let facts = Facts {
        noise: Some(Arc::new(NoiseLayer::new(&world, region))),
        surface: Some(Arc::new(SurfaceLayer::new(&world, region, false))),
        ..Facts::default()
      };
      let image = paint(RenderMode::Terrain, region, &facts, false);
      for (x, z) in (0..REGION_SIZE).step_by(5).flat_map(|x| [(x, 0), (x, 64), (x, x)]) {
        let pos = crate::facts::sample_pos(region, x, z);
        let west = pos + rgen_base::Pos::new(-SHADE_SPAN, 0, 0);
        let expected = terrain_color(
          world.surface(pos, false).height,
          world.surface(west, false).height,
          world.generator.is_continent_land(pos),
        );
        assert_eq!(image.pixels[(z * REGION_SIZE + x) as usize], expected, "{level} {x} {z}");
      }
    }
  }

  #[test]
  fn surfaces_only_shade_and_hatch_what_has_them() {
    let world = World::new(1234);
    let region = RegionPos::new(0, 0, 0);
    let mut facts =
      Facts { noise: Some(Arc::new(NoiseLayer::new(&world, region))), ..Facts::default() };
    let flat = paint(RenderMode::Climate, region, &facts, true);
    assert_eq!(flat.size, [REGION_SIZE as usize; 2]);
    facts.surface = Some(Arc::new(SurfaceLayer::new(&world, region, false)));
    assert_eq!(paint(RenderMode::Climate, region, &facts, true).size, [512; 2]);
    assert_ne!(paint(RenderMode::Climate, region, &facts, false).pixels, flat.pixels);
    // Noise isn't hillshaded.
    assert_eq!(paint(RenderMode::Voronoi, region, &facts, true).size, [REGION_SIZE as usize; 2]);
  }
}
