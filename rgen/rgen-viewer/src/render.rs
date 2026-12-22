//! Turns one region of the world into an image. This is a pure function of the
//! world and the settings, and knows nothing about the screen.

use eframe::egui::{Color32, ColorImage};
use rgen_base::Pos;

use crate::{
  color::Color,
  contours::{self, Contour},
  legend::{
    BEIGE, CHANNEL_LAND, HIGH_LAND, LAND, LOW_LAND, NAVY, OCEAN, RIVER_BLUE, TERRAIN_STOPS, WATER,
    basin_color, climate_color, geography_color,
  },
  region::{REGION_SIZE, RegionPos},
  relief, topo,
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
