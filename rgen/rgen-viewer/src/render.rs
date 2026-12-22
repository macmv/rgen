//! Turns one region of the world into an image. This is a pure function of the
//! world and the settings, and knows nothing about the screen.

use eframe::egui::{Color32, ColorImage};
use rgen_base::Pos;

use crate::{
  color::Color,
  contours::{self, Contour},
  facts::{LayerKind, PAINT_BORDER, SHADE_SPAN as FACT_SHADE_SPAN, SurfaceLayer},
  legend::{
    BEIGE, CHANNEL_LAND, HIGH_LAND, LAND, LOW_LAND, NAVY, OCEAN, RIVER_BLUE, TERRAIN_STOPS, WATER,
    basin_color, climate_color, geography_color,
  },
  region::{REGION_SIZE, RegionPos},
  relief,
  store::Facts,
  topo,
  world::{SEA_LEVEL, Surface, World},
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

/// Settings, other than the mode, that change the pixels of a tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderOptions {
  pub water_hatch:     bool,
  /// Find the surface by scanning each column, rather than from the height
  /// function alone.
  pub accurate_height: bool,
  /// Trace contour lines in modes other than the topographic map, which always
  /// has them.
  pub contour_lines:   bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderSettings {
  pub mode:    RenderMode,
  pub options: RenderOptions,
}

/// Samples around a tile that are needed to outline the water at its edges.
const MARGIN: i32 = 1;

/// Samples that are painted past each edge of a topographic tile. Its texture
/// is smoothed, which needs the neighbors of the texels at the edges, or the
/// tiles show as squares.
pub const TOPO_BORDER: i32 = 1;

/// The surface at every sample of a tile, plus the margin around it.
struct SurfaceGrid {
  surfaces: Vec<Surface>,
  margin:   i32,
  /// The heights of the land's shape, for hillshading and contours. Empty
  /// unless they were asked for.
  relief:   Vec<f64>,
}

impl SurfaceGrid {
  fn new(world: &World, region: RegionPos, accurate: bool, relief: bool) -> SurfaceGrid {
    let stride = region.stride();
    let smoothing = relief::smoothing_radius(stride);
    // Smoothing needs samples further out, as far as it reaches past the
    // neighbors of the edges.
    let margin = MARGIN + if relief { TOPO_BORDER + relief::PASSES * smoothing } else { 0 };
    let size = REGION_SIZE + margin * 2;
    let min = region.min_block_pos() + Pos::new(-margin * stride, 255, -margin * stride);
    let surfaces: Vec<Surface> = (0..size * size)
      .map(|i| {
        let offset = Pos::new(i % size * stride, 0, i / size * stride);
        world.surface(min + offset, accurate)
      })
      .collect();
    let relief = if relief {
      // Water is flat, whatever the ground under it does.
      let heights = surfaces.iter().map(|s| s.height.max(SEA_LEVEL)).collect();
      relief::smooth(heights, size as usize, smoothing)
    } else {
      vec![]
    };
    SurfaceGrid { surfaces, margin, relief }
  }

  fn index(&self, x: i32, z: i32) -> usize {
    ((z + self.margin) * (REGION_SIZE + self.margin * 2) + x + self.margin) as usize
  }

  /// The column of this sample of the tile.
  fn get(&self, x: i32, z: i32) -> Surface { self.surfaces[self.index(x, z)] }

  /// The smoothed height of this sample of the tile.
  fn relief(&self, x: i32, z: i32) -> f64 { self.relief[self.index(x, z)] }
}

/// How far west of a column the terrain map looks for its slope, in blocks.
/// This is the same at every level, so a column is shaded alike at every zoom.
const SHADE_SPAN: i32 = 8;

/// The heights of the columns [`SHADE_SPAN`] blocks west of the samples along
/// the west edge of a tile.
fn west_heights(world: &World, region: RegionPos, accurate: bool) -> Vec<f64> {
  let min = region.min_block_pos() + Pos::new(-SHADE_SPAN, 255, 0);
  let stride = region.stride();
  // Only this many samples along the west edge have their neighbor outside of
  // the tile.
  let outside = SHADE_SPAN / stride;
  (0..REGION_SIZE * outside)
    .map(|i| {
      let offset = Pos::new(i % outside * stride, 0, i / outside * stride);
      world.surface(min + offset, accurate).height
    })
    .collect()
}

/// The color of a column of the terrain map. `west` is the height of the column
/// [`SHADE_SPAN`] blocks west of it.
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

/// One region, as it is drawn.
pub struct TileImage {
  pub image:    ColorImage,
  /// The lines to draw over the image, if contours were asked for.
  pub contours: Vec<Contour>,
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

pub fn render_tile(world: &World, settings: RenderSettings, region: RegionPos) -> TileImage {
  let mode = settings.mode;
  let water_hatch =
    settings.options.water_hatch && !matches!(mode, RenderMode::Voronoi | RenderMode::Topo);
  // Finding surfaces is the slow part, so it is only done where they show.
  let contour_lines = settings.options.contour_lines || mode == RenderMode::Topo;
  let needs_surfaces = water_hatch
    || contour_lines
    || matches!(
      mode,
      RenderMode::Biomes
        | RenderMode::Height
        | RenderMode::Terrain
        | RenderMode::Topo
        | RenderMode::Geography
        | RenderMode::Climate
    );
  let needs_relief = contour_lines
    || matches!(
      mode,
      RenderMode::Biomes | RenderMode::Height | RenderMode::Geography | RenderMode::Climate
    );
  let surfaces = needs_surfaces
    .then(|| SurfaceGrid::new(world, region, settings.options.accurate_height, needs_relief));
  // Zoomed out, a sample is barely a pixel, so there is no room to subdivide
  // it.
  let border = if mode == RenderMode::Topo { TOPO_BORDER } else { 0 };
  let mut tile = Tile::new(if water_hatch && region.level == 0 { 4 } else { 1 }, border);
  let stride = region.stride();
  let scale = tile.scale;
  let west = (mode == RenderMode::Terrain)
    .then(|| west_heights(world, region, settings.options.accurate_height));

  for rel_x in -border..REGION_SIZE + border {
    for rel_z in -border..REGION_SIZE + border {
      // Sample at the top of the world for surface biomes.
      let pos = region.min_block_pos() + Pos::new(rel_x * stride, 255, rel_z * stride);
      let color = match (&surfaces, &west) {
        (Some(surfaces), Some(west)) => {
          let outside = SHADE_SPAN / stride;
          let west = if rel_x < outside {
            west[(rel_z * outside + rel_x) as usize]
          } else {
            surfaces.get(rel_x - outside, rel_z).height
          };
          let height = surfaces.get(rel_x, rel_z).height;
          Color::from_egui(terrain_color(height, west, world.generator.is_continent_land(pos)))
        }
        (Some(surfaces), None) => {
          color_at(world, mode, pos, Some((surfaces, rel_x, rel_z, stride)))
        }
        (None, _) => color_at(world, mode, pos, None),
      };

      // The outline of water, on the sides where it meets land.
      let water = |dx, dz| {
        surfaces.as_ref().is_some_and(|surfaces| surfaces.get(rel_x + dx, rel_z + dz).water)
      };
      let wet = water_hatch && water(0, 0);
      let border_left = wet && !water(-1, 0);
      let border_right = wet && !water(1, 0);
      let border_top = wet && !water(0, -1);
      let border_bottom = wet && !water(0, 1);

      for sub_x in 0..scale {
        for sub_z in 0..scale {
          let on_outline = (border_left && sub_x == 0)
            || (border_right && sub_x == scale - 1)
            || (border_top && sub_z == 0)
            || (border_bottom && sub_z == scale - 1);
          // The hatching is spaced in samples, so it looks alike at every
          // level.
          let stripe =
            (pos.x.div_euclid(stride) + pos.z.div_euclid(stride)) * scale + sub_x + sub_z;
          let on_hatch = wet && stripe.rem_euclid(12) < 2;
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

  let contours = match &surfaces {
    Some(surfaces) if contour_lines => {
      let min = region.min_block_pos();
      // Samples are at the middle of their pixel.
      let half = f64::from(stride) / 2.0;
      let origin = (f64::from(min.x) + half, f64::from(min.z) + half);
      contours::trace(
        |x, z| surfaces.get(x, z).height,
        |x, z| surfaces.relief(x, z),
        REGION_SIZE,
        stride,
        origin,
      )
    }
    _ => vec![],
  };

  TileImage { image: tile.image, contours }
}

/// The color of one column. The surfaces, the position of the column in them,
/// and their spacing, are given for the modes that show them.
fn color_at(
  world: &World,
  mode: RenderMode,
  pos: Pos,
  surfaces: Option<(&SurfaceGrid, i32, i32, i32)>,
) -> Color {
  let g = &world.generator;
  let surface = || {
    let (surfaces, x, z, stride) = surfaces.expect("this mode needs surfaces");
    let relief = move |dx, dz| surfaces.relief(x + dx, z + dz);
    (surfaces.get(x, z), relief::gradient(relief, stride))
  };
  let lit = |color| relief::hillshade(color, surface().1, 0.65);
  let ocean = Color::from_hex(OCEAN);

  match mode {
    RenderMode::Biomes => {
      let water = surface().0.water;
      lit(Color::from_hex(if water { WATER } else { g.choose_biome(pos).color() }))
    }
    RenderMode::Height => lit(Color::from_gray(surface().0.height as f32 / 256.0)),
    RenderMode::Topo => {
      let (surface, slope) = surface();
      topo::base_color(surface.height, g.is_continent_land(pos), slope)
    }
    RenderMode::Terrain => unreachable!("terrain is colored from its own samples"),
    RenderMode::RiverNetwork => {
      Color::from_hex(if g.is_continent_land(pos) { BEIGE } else { NAVY })
    }
    RenderMode::Geography => lit(geography_color(g.geographic_type(pos))),
    RenderMode::Climate => lit(climate_color(g.climate_type(pos))),
    RenderMode::Continentalness => Color::from_gray(g.sample_continentalness(pos) as f32),
    RenderMode::Erosion => Color::from_gray(g.sample_erosion(pos) as f32),
    RenderMode::PeaksValleys => Color::from_gray(g.sample_peaks_valleys(pos) as f32),
    RenderMode::Voronoi => {
      Color::from_hex(g.biome_region_roll(pos)).fade(Color::from_gray(0.65), 0.75)
    }
    RenderMode::LandWater => Color::from_hex(if g.is_continent_land(pos) { LAND } else { OCEAN }),
    RenderMode::BroadElevation if g.is_continent_land(pos) => {
      let high = ((g.broad_elevation(pos) - 64.0) / 100.0).clamp(0.0, 1.0);
      Color::from_hex(HIGH_LAND).fade(Color::from_hex(LOW_LAND), high as f32)
    }
    RenderMode::Drainage if g.is_continent_land(pos) => basin_color(g.drainage(pos).outlet),
    RenderMode::WatershedChannels if g.is_continent_land(pos) => {
      basin_color(g.drainage(pos).outlet).fade(Color::from_hex(CHANNEL_LAND), 0.45)
    }
    RenderMode::Runoff | RenderMode::Channels if g.is_continent_land(pos) => {
      Color::from_hex(CHANNEL_LAND)
    }
    RenderMode::BroadElevation
    | RenderMode::Drainage
    | RenderMode::Runoff
    | RenderMode::Channels
    | RenderMode::WatershedChannels => ocean,
  }
}

/// The layers that a mode can't be painted without.
pub fn base_layers(mode: RenderMode, accurate: bool) -> &'static [LayerKind] {
  use LayerKind::{Biomes, Noise, Watershed};

  const FAST: LayerKind = LayerKind::Surface { accurate: false };
  const ACCURATE: LayerKind = LayerKind::Surface { accurate: true };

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
      let water = facts.surface.as_deref().is_some_and(|s| s.get(x, z).water);
      lit(Color::from_hex(if water { WATER } else { biomes().biome(x, z).color }))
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
mod compare {
  use super::*;
  use crate::facts::{self, Layer};

  fn facts_of(world: &World, region: RegionPos, kinds: &[LayerKind]) -> Facts {
    let mut facts = Facts::default();
    for &kind in kinds {
      for layer in facts::generate(world, kind, region, facts.noise.as_deref()) {
        match layer {
          Layer::Noise(l) => facts.noise = Some(l),
          Layer::Surface(l) => facts.surface = Some(l),
          Layer::Biomes(l) => facts.biomes = Some(l),
          Layer::Watershed(l) => facts.watershed = Some(l),
        }
      }
    }
    facts
  }

  #[test]
  fn painting_matches_render_tile() {
    use RenderMode::*;
    assert_eq!(FACT_SHADE_SPAN, SHADE_SPAN);
    let modes = [
      Biomes,
      Continentalness,
      Erosion,
      PeaksValleys,
      Height,
      Terrain,
      Topo,
      Voronoi,
      LandWater,
      BroadElevation,
      Drainage,
      Runoff,
      Channels,
      WatershedChannels,
      RiverNetwork,
      Geography,
      Climate,
    ];
    let mut checked = 0;
    for seed in [1234, 99] {
      let world = World::new(seed);
      for (level, x, z) in [(0, -3, 5), (0, 1, 1), (1, 2, -2), (2, 0, 0), (3, -1, -1)] {
        let region = RegionPos::new(level, x, z);
        for accurate in [false, true] {
          if accurate && !(seed == 1234 && level == 0 && x == 1) {
            continue;
          }
          let surface = facts_of(&world, region, &[LayerKind::Surface { accurate }]).surface;
          for mode in modes {
            let mut facts = facts_of(&world, region, base_layers(mode, accurate));
            facts.surface = surface.clone();
            for water_hatch in [false, true] {
              let options =
                RenderOptions { water_hatch, accurate_height: accurate, contour_lines: true };
              let old = render_tile(&world, RenderSettings { mode, options }, region);
              let new = paint(mode, region, &facts, water_hatch);
              assert_eq!(old.image.size, new.size, "{mode:?} {level} {accurate} {water_hatch}");
              let differ = old.image.pixels.iter().zip(&new.pixels).filter(|(a, b)| a != b).count();
              assert_eq!(differ, 0, "{mode:?} {level} {accurate} {water_hatch}");
              let lines = contour_lines(region, surface.as_ref().unwrap());
              let points = |c: &[Contour]| {
                let mut all: Vec<String> = c.iter().map(|c| c.debug()).collect();
                all.sort();
                all
              };
              assert_eq!(points(&old.contours), points(&lines));
              checked += 1;
            }
          }
        }
      }
    }
    println!("compared {checked} tiles");
  }
}
