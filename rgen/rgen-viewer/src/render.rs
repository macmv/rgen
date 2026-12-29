//! Paints the facts of one region into an image, and traces its contour lines.
//! These are pure functions of the facts, which never call the generator and
//! know nothing about the screen.

use eframe::egui::{Color32, ColorImage};

use crate::{
  color::Color,
  contours::{self, Contour},
  facts::{LayerKind, PAINT_BORDER, SurfaceLayer},
  legend::{
    BEIGE, CHANNEL_LAND, HIGH_LAND, LAND, LOW_LAND, NAVY, TERRAIN_STOPS, basin_color,
    climate_color, ecoregion_color, geography_color,
  },
  region::{REGION_SIZE, RegionPos},
  relief,
  store::Facts,
  topo,
  world::SEA_LEVEL,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderMode {
  /// Renders each ecoregion in a shade of its climate color.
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

  /// Ecoregions used for weighted biome selection.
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
  ClimateFormula(FormulaChannels),
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormulaChannels {
  #[default]
  Both,
  Temperature,
  Humidity,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WaterOverlay {
  pub hatching: bool,
  pub fill: bool,
}

impl WaterOverlay {
  pub fn enabled(self) -> bool { self.fill || self.hatching }
}

/// Settings, other than the mode, that change what is drawn.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RenderOptions {
  /// Find the surface by scanning each column, rather than from the height
  /// function alone.
  pub accurate_height: bool,
  /// Trace contour lines in modes other than the topographic map, which always
  /// has them.
  pub contour_lines:   bool,
  /// Paint water from the surface layer.
  pub water: WaterOverlay,
  pub ecoregion_boundaries: bool,
  pub exact_climate_boundaries: bool,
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
fn terrain_color(height: f64, west: f64, water: bool) -> Color32 {
  if water {
    return Color::from_hex(NAVY).to_egui();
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
  image:  ColorImage,
}

impl Tile {
  fn new(border: i32) -> Tile {
    let size = (REGION_SIZE + border * 2) as usize;
    Tile { border, image: ColorImage::new([size, size], Color32::BLACK) }
  }

  fn set(&mut self, x: i32, z: i32, color: Color) {
    let width = self.image.size[0];
    let (x, z) = (x + self.border, z + self.border);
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
    RenderMode::Terrain | RenderMode::Topo if accurate => &[ACCURATE],
    RenderMode::Terrain | RenderMode::Topo => &[FAST],
    // The watershed is made from the noise, which is quicker to generate on
    // its own.
    RenderMode::BroadElevation | RenderMode::Drainage | RenderMode::WatershedChannels => {
      &[Noise, Watershed]
    }
    RenderMode::Climate
    | RenderMode::ClimateFormula(_)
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

/// Whether a mode is hillshaded, which needs the surface.
pub fn shaded(mode: RenderMode) -> bool {
  matches!(
    mode,
    RenderMode::Biomes | RenderMode::Height | RenderMode::Geography | RenderMode::Climate
  )
}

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

const ECOREGION_BOUNDARY_GRAY: u32 = 0x909090;

/// The image of one region. `facts` needs the [`base_layers`] of the mode. With
/// the surface as well, [`shaded`] modes are hillshaded.
pub fn paint(mode: RenderMode, region: RegionPos, facts: &Facts, water: WaterOverlay) -> ColorImage {
  let stride = region.stride();
  let border = if mode == RenderMode::Topo { PAINT_BORDER } else { 0 };
  let mut tile = Tile::new(border);
  let relief = facts
    .surface
    .as_deref()
    .filter(|_| shaded(mode) || mode == RenderMode::Topo)
    .map(|surface| Relief::new(surface, stride));
  let water_surface = water.enabled().then(|| {
    facts.surface.as_deref().expect("water overlays need the surface layer")
  });

  for x in -border..REGION_SIZE + border {
    for z in -border..REGION_SIZE + border {
      if facts.region_climates.as_ref().is_some_and(|regions| regions.boundary(x, z)) {
        tile.set(x, z, Color::from_hex(0));
        continue;
      }
      if facts.ecoregions.as_ref().is_some_and(|regions| regions.boundary(x, z)) {
        tile.set(x, z, Color::from_hex(ECOREGION_BOUNDARY_GRAY));
        continue;
      }
      let color = water_surface
        .and_then(|surface| {
          if water.hatching && let Some(ink) = water_ink(x, z, |x, z| surface.get(x, z).water) {
            return Some(ink);
          }
          (water.fill && surface.get(x, z).water).then(|| Color::from_hex(NAVY))
        })
        .unwrap_or_else(|| column_color(mode, facts, relief.as_ref(), x, z, stride));
      tile.set(x, z, color);
    }
  }

  tile.image
}

const HATCH_BLUE: u32 = 0x223f65;
const SHORELINE_BLUE: u32 = 0x142c4e;

fn water_ink(x: i32, z: i32, is_water: impl Fn(i32, i32) -> bool) -> Option<Color> {
  if !is_water(x, z) {
    return None;
  }

  // Use two samples on the water side of the shore, including across tile edges.
  let near_land = (-2_i32..=2).any(|dx| {
    let reach = 2 - dx.abs();
    (-reach..=reach).any(|dz| (dx != 0 || dz != 0) && !is_water(x + dx, z + dz))
  });
  if near_land {
    return Some(Color::from_hex(SHORELINE_BLUE));
  }

  // Eight samples divide the tile width, so the stripes line up at its edges.
  ((x + z).rem_euclid(8) == 0).then(|| Color::from_hex(HATCH_BLUE))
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
  let strength = if mode == RenderMode::Biomes { topo::HILLSHADE_STRENGTH } else { 0.65 };
  let lit = |color| match relief {
    Some(relief) => relief::hillshade(color, slope(relief), strength),
    None => color,
  };
  let water = Color::from_hex(NAVY);

  match mode {
    RenderMode::Biomes => {
      let (climate, row, count) = biomes().ecoregion(x, z);
      lit(ecoregion_color(climate, row, count))
    }
    RenderMode::Height => lit(Color::from_gray(surface().height as f32 / 256.0)),
    RenderMode::Topo => topo::base_color(surface().water, slope(relief.expect(MISSING))),
    RenderMode::Terrain => {
      let surfaces = facts.surface.as_deref().expect(MISSING);
      let west = surfaces.west_height(x, z);
      Color::from_egui(terrain_color(surface().height, west, surface().water))
    }
    RenderMode::RiverNetwork => Color::from_hex(if noise().land { BEIGE } else { NAVY }),
    RenderMode::Geography => lit(geography_color(biomes().geography(x, z))),
    RenderMode::ClimateFormula(channels) => {
      let sample = noise();
      Color {
        r: if channels == FormulaChannels::Humidity { 0.0 } else { sample.temperature },
        g: 0.0,
        b: if channels == FormulaChannels::Temperature { 0.0 } else { sample.humidity },
      }
    }
    RenderMode::Climate => lit(climate_color(noise().climate)),
    RenderMode::Continentalness => Color::from_gray(noise().continentalness),
    RenderMode::Erosion => Color::from_gray(noise().erosion),
    RenderMode::PeaksValleys => Color::from_gray(noise().peaks_valleys),
    RenderMode::Voronoi => Color::from_hex(noise().region_roll).fade(Color::from_gray(0.65), 0.75),
    RenderMode::LandWater => Color::from_hex(if noise().land { LAND } else { NAVY }),
    RenderMode::BroadElevation if noise().land => {
      let high = ((watershed().broad_elevation - 64.0) / 100.0).clamp(0.0, 1.0);
      Color::from_hex(HIGH_LAND).fade(Color::from_hex(LOW_LAND), high as f32)
    }
    RenderMode::Drainage => watershed().outlet.map_or(water, basin_color),
    RenderMode::WatershedChannels => watershed()
      .outlet
      .map_or(water, |outlet| basin_color(outlet).fade(Color::from_hex(CHANNEL_LAND), 0.45)),
    RenderMode::Runoff | RenderMode::Channels if noise().land => Color::from_hex(CHANNEL_LAND),
    RenderMode::BroadElevation | RenderMode::Runoff | RenderMode::Channels => water,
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
  // The shore is traced from this, so it is put on the side of the shore
  // that the column is painted as.
  let ground = |x, z| {
    let column = surface.get(x, z);
    if column.water { column.height.min(SEA_LEVEL - 1.0) } else { column.height.max(SEA_LEVEL) }
  };
  contours::trace(ground, |x, z| relief.get(x, z), REGION_SIZE, stride, origin)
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
        surface: Some(Arc::new(SurfaceLayer::new(&world, region, false))),
        ..Facts::default()
      };
      let image = paint(RenderMode::Terrain, region, &facts, WaterOverlay::default());
      for (x, z) in (0..REGION_SIZE).step_by(5).flat_map(|x| [(x, 0), (x, 64), (x, x)]) {
        let pos = crate::facts::sample_pos(region, x, z);
        let west = pos + rgen_base::Pos::new(-SHADE_SPAN, 0, 0);
        let expected = terrain_color(
          world.surface(pos, false).height,
          world.surface(west, false).height,
          world.surface(pos, false).water,
        );
        assert_eq!(image.pixels[(z * REGION_SIZE + x) as usize], expected, "{level} {x} {z}");
      }
    }
  }

  #[test]
  fn json_climates_show_their_defined_ecoregion_shades() {
    use rgen_biome::{ClimateType, config::Config};
    use crate::facts::BiomesLayer;

    for climate in ["Wet Temperate", "Tropical Monsoon"].map(|n| ClimateType::from_name(n).unwrap()) {
      let world = World::with_config(1234, Config {
        climate_override: Some(climate), ..Config::game()
      });
      let region = RegionPos::new(4, 0, 0);
      let facts = Facts {
        biomes: Some(Arc::new(BiomesLayer::new(&world, region))),
        ..Facts::default()
      };
      let image = paint(RenderMode::Biomes, region, &facts, WaterOverlay::default());
      let mut colors = image.pixels;
      colors.sort_unstable_by_key(|pixel| pixel.to_array());
      colors.dedup();
      assert_eq!(colors.len(), 4);
      for row in 0..4 {
        assert!(colors.contains(&ecoregion_color(climate, row, 4).to_egui()));
      }
    }
  }

  #[test]
  fn ecoregions_use_topographic_relief_on_land_and_solid_water() {
    use crate::facts::BiomesLayer;
    use rgen_biome::config::Config;
    let world = World::with_config(1234, Config { flat_terrain: false, ..Config::game() });
    let region = RegionPos::new(3, -1, 1);
    let biomes = Arc::new(BiomesLayer::new(&world, region));
    let surface = Arc::new(SurfaceLayer::new(&world, region, false));
    let relief = Relief::new(&surface, region.stride());
    let facts = Facts { biomes: Some(biomes.clone()), surface: Some(surface.clone()), ..Facts::default() };
    let water = WaterOverlay { fill: true, hatching: false };
    let image = paint(RenderMode::Biomes, region, &facts, water);
    let mut shaded_land = false;
    for z in 0..REGION_SIZE {
      for x in 0..REGION_SIZE {
        let expected = if surface.get(x, z).water {
          Color::from_hex(NAVY)
        } else {
          let (climate, row, count) = biomes.ecoregion(x, z);
          let base = ecoregion_color(climate, row, count);
          let slope = relief::gradient(|dx, dz| relief.get(x + dx, z + dz), region.stride());
          let color = relief::hillshade(base, slope, topo::HILLSHADE_STRENGTH);
          shaded_land |= color.to_egui() != base.to_egui();
          color
        };
        assert_eq!(image.pixels[(z * REGION_SIZE + x) as usize], expected.to_egui());
      }
    }
    assert!(shaded_land);
  }

  /// Water is where the generator places it, in one color.
  #[test]
  fn water_is_painted_where_there_is_water() {
    let world = World::new(1234);
    let navy = Color::from_hex(NAVY).to_egui();
    let mut wet = 0;
    for level in [0, 3] {
      let region = RegionPos::new(level, -1, 1);
      let facts = Facts {
        surface: Some(Arc::new(SurfaceLayer::new(&world, region, false))),
        ..Facts::default()
      };
      for mode in [RenderMode::Terrain, RenderMode::Topo] {
        let image = paint(mode, region, &facts, WaterOverlay::default());
        let hatched = paint(mode, region, &facts, WaterOverlay { hatching: true, fill: false });
        let border = (image.size[0] as i32 - REGION_SIZE) / 2;
        for (x, z) in (0..REGION_SIZE).flat_map(|x| (0..REGION_SIZE).map(move |z| (x, z))) {
          let water = facts.surface.as_deref().unwrap().get(x, z).water;
          let index = (z + border) as usize * image.size[0] + (x + border) as usize;
          let pixel = image.pixels[index];
          assert_eq!(pixel == navy, water, "{mode:?} {level} {x} {z}");
          if !water {
            assert_eq!(hatched.pixels[index], pixel, "{mode:?} {level} {x} {z}");
          }
          wet += u32::from(water);
        }
      }
    }
    assert!(wet > 0);
  }

  #[test]
  fn water_outline_is_two_samples_wide_and_stays_inside_the_shore() {
    let is_water = |x, _| x >= 0;
    assert_eq!(water_ink(-1, 1, is_water), None);
    assert_eq!(water_ink(0, 1, is_water), Some(Color::from_hex(SHORELINE_BLUE)));
    assert_eq!(water_ink(1, 1, is_water), Some(Color::from_hex(SHORELINE_BLUE)));
    assert_eq!(water_ink(2, 1, is_water), None);
    assert_eq!(water_ink(2, 6, is_water), Some(Color::from_hex(HATCH_BLUE)));
  }

  #[test]
  fn ecoregion_outlines_follow_cell_ownership_across_tile_edges() {
    use crate::facts::{Layer, generate, sample_pos};
    let world = World::new(1234);
    let mut edge_pixels = 0;
    for region in [RegionPos::new(3, -1, 0), RegionPos::new(3, 0, 0)] {
      let mut facts = Facts {
        noise: Some(Arc::new(NoiseLayer::new(&world, region))),
        ..Facts::default()
      };
      let base = paint(RenderMode::Voronoi, region, &facts, WaterOverlay::default());
      let [Layer::Ecoregions(labels)] = &generate(&world, LayerKind::Ecoregions, region, None)[..]
      else { panic!("expected ecoregion cells") };
      facts.ecoregions = Some(labels.clone());
      let outlined = paint(RenderMode::Voronoi, region, &facts, WaterOverlay::default());
      let cell = |x, z| world.generator.ecoregion_cell(sample_pos(region, x, z));
      for z in 0..REGION_SIZE {
        for x in 0..REGION_SIZE {
          let index = (z * REGION_SIZE + x) as usize;
          let here = cell(x, z);
          let expected = if here != cell(x - 1, z) || here != cell(x, z - 1) {
            edge_pixels += 1;
            Color32::from_gray(144)
          } else {
            base.pixels[index]
          };
          assert_eq!(outlined.pixels[index], expected);
        }
      }
    }
    assert!(edge_pixels > 0);
  }

  #[test]
  fn climate_formula_channels_and_solid_water_use_the_sampled_fields() {
    let world = World::new(1234);
    let region = RegionPos::new(3, -1, 1);
    let facts = Facts {
      noise: Some(Arc::new(NoiseLayer::new(&world, region))),
      surface: Some(Arc::new(SurfaceLayer::new(&world, region, false))),
      ..Facts::default()
    };
    for channels in [FormulaChannels::Both, FormulaChannels::Temperature, FormulaChannels::Humidity] {
      let mode = RenderMode::ClimateFormula(channels);
      let image = paint(mode, region, &facts, WaterOverlay::default());
      let filled = paint(mode, region, &facts, WaterOverlay { fill: true, hatching: false });
      for x in 0..REGION_SIZE {
        for z in 0..REGION_SIZE {
          let sample = facts.noise.as_ref().unwrap().get(x, z);
          let red = if channels == FormulaChannels::Humidity { 0 } else { (255.0 * sample.temperature) as u8 };
          let blue = if channels == FormulaChannels::Temperature { 0 } else { (255.0 * sample.humidity) as u8 };
          let index = (z * REGION_SIZE + x) as usize;
          let base = Color32::from_rgb(red, 0, blue);
          assert_eq!(image.pixels[index], base);
          let water = facts.surface.as_ref().unwrap().get(x, z).water;
          assert_eq!(filled.pixels[index], if water { Color::from_hex(NAVY).to_egui() } else { base });
        }
      }
    }
  }

  #[test]
  fn surfaces_only_shade_what_has_them() {
    let world = World::new(1234);
    let region = RegionPos::new(0, 0, 0);
    let mut facts =
      Facts { noise: Some(Arc::new(NoiseLayer::new(&world, region))), ..Facts::default() };
    let flat = paint(RenderMode::Climate, region, &facts, WaterOverlay::default());
    facts.surface = Some(Arc::new(SurfaceLayer::new(&world, region, false)));
    assert_ne!(paint(RenderMode::Climate, region, &facts, WaterOverlay::default()).pixels, flat.pixels);
  }
}
