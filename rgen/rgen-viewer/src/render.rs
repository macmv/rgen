//! Turns one region of the world into an image. This is a pure function of the
//! world and the settings, and knows nothing about the screen.

use eframe::egui::{Color32, ColorImage};
use rgen_base::Pos;

use crate::{
  color::Color,
  legend::{
    CHANNEL_LAND, HIGH_LAND, LAND, LOW_LAND, OCEAN, WATER, basin_color, climate_color,
    geography_color,
  },
  region::{REGION_SIZE, RegionPos},
  world::{Surface, World},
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderSettings {
  pub mode:    RenderMode,
  pub options: RenderOptions,
}

/// Samples around a tile that are needed to shade its edges.
const MARGIN: i32 = 1;
const GRID_SIZE: i32 = REGION_SIZE + MARGIN * 2;

/// The surface at every sample of a tile, plus the margin around it.
struct SurfaceGrid(Vec<Surface>);

impl SurfaceGrid {
  fn new(world: &World, region: RegionPos, accurate: bool) -> SurfaceGrid {
    let stride = region.stride();
    let min = region.min_block_pos() + Pos::new(-MARGIN * stride, 255, -MARGIN * stride);
    let surfaces = (0..GRID_SIZE * GRID_SIZE)
      .map(|i| {
        let offset = Pos::new(i % GRID_SIZE * stride, 0, i / GRID_SIZE * stride);
        world.surface(min + offset, accurate)
      })
      .collect();
    SurfaceGrid(surfaces)
  }

  /// The column of this sample of the tile.
  fn get(&self, x: i32, z: i32) -> Surface {
    self.0[((z + MARGIN) * GRID_SIZE + x + MARGIN) as usize]
  }
}

struct Tile {
  scale: i32,
  image: ColorImage,
}

impl Tile {
  fn new(scale: i32) -> Tile {
    let size = (REGION_SIZE * scale) as usize;
    Tile { scale, image: ColorImage::new([size, size], Color32::BLACK) }
  }

  fn set(&mut self, x: i32, z: i32, color: Color) {
    let width = self.image.size[0];
    self.image.pixels[z as usize * width + x as usize] = color.to_egui();
  }
}

pub fn render_tile(world: &World, settings: RenderSettings, region: RegionPos) -> ColorImage {
  let mode = settings.mode;
  let water_hatch = settings.options.water_hatch && mode != RenderMode::Voronoi;
  // Finding surfaces is the slow part, so it is only done where they show.
  let needs_surfaces = water_hatch
    || matches!(
      mode,
      RenderMode::Biomes | RenderMode::Height | RenderMode::Geography | RenderMode::Climate
    );
  let surfaces =
    needs_surfaces.then(|| SurfaceGrid::new(world, region, settings.options.accurate_height));
  // Zoomed out, a sample is barely a pixel, so there is no room to subdivide
  // it.
  let mut tile = Tile::new(if water_hatch && region.level == 0 { 4 } else { 1 });
  let stride = region.stride();
  let scale = tile.scale;

  for rel_x in 0..REGION_SIZE {
    for rel_z in 0..REGION_SIZE {
      // Sample at the top of the world for surface biomes.
      let pos = region.min_block_pos() + Pos::new(rel_x * stride, 255, rel_z * stride);
      let color = match &surfaces {
        Some(surfaces) => color_at(world, mode, pos, Some((surfaces, rel_x, rel_z, stride))),
        None => color_at(world, mode, pos, None),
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

  tile.image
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
    (surfaces.get(x, z), shade(surfaces, x, z, stride))
  };
  let ocean = Color::from_hex(OCEAN);

  match mode {
    RenderMode::Biomes => {
      let (surface, shade) = surface();
      let biome = Color::from_hex(if surface.water { WATER } else { g.choose_biome(pos).color() });
      shade.fade(biome, 0.4)
    }
    RenderMode::Height => Color::from_gray(surface().0.height as f32 / 256.0),
    RenderMode::Geography => surface().1.fade(geography_color(g.geographic_type(pos)), 0.4),
    RenderMode::Climate => surface().1.fade(climate_color(g.climate_type(pos)), 0.4),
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

/// The brightness of a column: a hillshade of its slope, lightened by height.
fn shade(surfaces: &SurfaceGrid, x: i32, z: i32, stride: i32) -> Color {
  let at = |dx, dz| surfaces.get(x + dx, z + dz).height;

  // a b c
  // d e f
  // g h i
  let (a, b, c) = (at(-1, 1), at(0, 1), at(1, 1));
  let (d, f) = (at(-1, 0), at(1, 0));
  let (g, h, i) = (at(-1, -1), at(0, -1), at(1, -1));

  let dz_dx = ((c + 2.0 * f + i) * 4.0 - (a + 2.0 * d + g) * 4.0) / 8.0 / f64::from(stride);
  let dz_dy = ((g + 2.0 * h + i) * 4.0 - (a + 2.0 * b + c) * 4.0) / 8.0 / f64::from(stride);

  let slope = (dz_dx.powi(2) + dz_dy.powi(2)).sqrt().atan();
  // The direction the column is facing.
  let aspect = dz_dx.atan2(-dz_dy);

  let azimuth = 315.0_f64.to_radians();
  let altitude = 45.0_f64.to_radians();
  let incidence =
    (altitude.sin() * slope.sin() + altitude.cos() * slope.cos() * (azimuth - aspect).cos()).acos();
  let brightness = (incidence.cos() + 1.0) / 2.0;

  Color::from_gray(brightness as f32 * 0.2 + (surfaces.get(x, z).height as f32 / 256.0) * 2.0)
}
