//! The colors of the render modes and overlays, and their names.

use rgen_biome::{ClimateType, GeographicType};

use crate::{color::Color, contours::Style, render::RenderMode};

const fn geography_legend() -> [(GeographicType, &'static str); 9] {
  [
    (GeographicType::MushroomIsland, "Mushroom Island"),
    (GeographicType::Ocean, "Ocean"),
    (GeographicType::Beach, "Beach"),
    (GeographicType::Canyon, "Canyon"),
    (GeographicType::River, "River"),
    (GeographicType::Delta, "Delta"),
    (GeographicType::Standard, "Standard"),
    (GeographicType::Hills, "Hills"),
    (GeographicType::Mountains, "Mountains"),
  ]
}

const fn climate_legend() -> [(ClimateType, &'static str); 14] {
  [
    (ClimateType::IceCap, "Ice Cap"),
    (ClimateType::Tundra, "Tundra"),
    (ClimateType::SubArctic, "Sub-Arctic"),
    (ClimateType::CoolTemperate, "Cool Temperate"),
    (ClimateType::DryTemperate, "Dry Temperate"),
    (ClimateType::WarmTemperate, "Warm Temperate"),
    (ClimateType::WetTemperate, "Wet Temperate"),
    (ClimateType::Mediterranean, "Mediterranean"),
    (ClimateType::Monsoon, "Monsoon"),
    (ClimateType::Savanna, "Savanna"),
    (ClimateType::HotDesert, "Hot Desert"),
    (ClimateType::BadLands, "Badlands"),
    (ClimateType::Tropical, "Tropical"),
    (ClimateType::DebugClimate, "Debug Climate"),
  ]
}

/// The fewest upstream cells of each band of channel lines, with its color and
/// label. Lines get one point wider per band.
const RUNOFF_BANDS: [(u64, u32, &str); 9] = [
  (1, 0x497975, "1-3"),
  (4, 0x58aaae, "4-15"),
  (16, 0x67d3eb, "16-63"),
  (64, 0xc6f7ff, "64-255"),
  (256, 0xffe553, "256-1,023"),
  (1024, 0xff9a37, "1,024-4,095"),
  (4096, 0xff5151, "4,096-16,383"),
  (16384, 0xf57bd0, "16,384-65,535"),
  (65536, 0xc7a1ff, "65,536+"),
];

/// The color and width of a channel line.
pub fn runoff_line(runoff: u64) -> (Color, f32) {
  let band = RUNOFF_BANDS.partition_point(|&(min, _, _)| min <= runoff).saturating_sub(1);
  (Color::from_hex(RUNOFF_BANDS[band].1), (band + 1) as f32)
}

/// The lowest height of each color of elevation sample point but the first,
/// which is for the ocean.
const POINT_EDGES: [f64; 5] = [64.0, 80.0, 96.0, 112.0, 128.0];

const POINT_BANDS: [(u32, &str); 6] = [
  (0x46d3ff, "Point: ocean"),
  (0x51f19b, "Point: Y 64-79"),
  (0xf4df46, "Point: Y 80-95"),
  (0xff9b31, "Point: Y 96-111"),
  (0xf24e31, "Point: Y 112-127"),
  (0x9b2470, "Point: Y 128+"),
];

/// The color of an elevation sample point.
pub fn point_color(height: f64) -> Color {
  Color::from_hex(POINT_BANDS[POINT_EDGES.partition_point(|&edge| height >= edge)].0)
}

/// The heights of the terrain map's color ramp, with their colors and names.
pub const TERRAIN_STOPS: [(f64, u32, &str); 5] = [
  (64.0, 0x78a064, "Y 64"),
  (80.0, 0xbebe78, "Y 80"),
  (104.0, 0xaa8250, "Y 104"),
  (140.0, 0x7d5f50, "Y 140"),
  (200.0, 0xf0f0f0, "Y 200+"),
];
/// Land at or below the water level, in the terrain map.
pub const RIVER_BLUE: u32 = 0x468cdc;
/// The sea of the terrain map and river network.
pub const NAVY: u32 = 0x2e5280;
/// The land under the river network.
pub const BEIGE: u32 = 0xded8c4;

/// The color of a line of the river network. Lines are drawn in the order of
/// these classes, so that rivers end up on top.
pub const NETWORK_CLASSES: [(u64, u32, &str); 3] =
  [(1, 0x969080, "1-15"), (16, 0xaa6432, "16-63"), (64, 0x1e64c8, "64+ (wider with more)")];

/// The class of a line of the river network, and its width.
pub fn network_line(runoff: u64) -> (usize, f32) {
  let class = NETWORK_CLASSES.partition_point(|&(min, _, _)| min <= runoff).saturating_sub(1);
  let width = match class {
    0 => 1.0,
    1 => 3.0,
    // One point wider on each side per doubling of the runoff.
    _ => 3.0 + 2.0 * (runoff as f64 / 64.0).log2().min(3.0).floor() as f32,
  };
  (class, width)
}

/// Water on land, in the topographic map. Its sea and land are [`NAVY`] and
/// [`BEIGE`].
pub const TOPO_WATER: u32 = 0x1e64c8;
pub const CONTOUR: u32 = 0x969080;
pub const INDEX_CONTOUR: u32 = 0xaa6432;

/// The rows of the color key for contour lines.
pub fn contour_key(interval: i32, style: Style) -> [(Color, &'static str); 3] {
  let (plain, index) = match interval {
    5 => ("Contour, every 5 blocks", "Index contour, every 25"),
    10 => ("Contour, every 10 blocks", "Index contour, every 50"),
    20 => ("Contour, every 20 blocks", "Index contour, every 100"),
    _ => ("Contour, every 40 blocks", "Index contour, every 200"),
  };
  // Over other modes the lines are translucent, so they are shown as they look
  // on beige.
  let [shore, plain_color, index_color] = style.colors().map(|color| {
    let alpha = f32::from(color.a()) / 255.0;
    let below = Color::from_hex(BEIGE);
    let mix = |c: u8, b: f32| f32::from(c) / 255.0 + b * (1.0 - alpha);
    Color { r: mix(color.r(), below.r), g: mix(color.g(), below.g), b: mix(color.b(), below.b) }
  });
  [(shore, "Shore"), (plain_color, plain), (index_color, index)]
}

pub const WATER: u32 = 0x009dc4;
pub const LAND: u32 = 0x70a65b;
pub const OCEAN: u32 = 0x4263a8;
/// The land under channel lines.
pub const CHANNEL_LAND: u32 = 0x25392e;
pub const LOW_LAND: u32 = 0x356b42;
pub const HIGH_LAND: u32 = 0xfff2cc;

/// The color of the drainage basin that flows out at `outlet`.
pub fn basin_color((x, z): (i32, i32)) -> Color {
  let mut h = (x as u32).wrapping_mul(0x85ebca6b) ^ (z as u32).rotate_left(16);
  h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
  Color::from_hex(0x404040 | ((h ^ (h >> 15)) & 0xbfbfbf))
}

pub fn geography_color(category: GeographicType) -> Color {
  Color::from_hex(match category {
    GeographicType::MushroomIsland => 0xb56acb,
    GeographicType::Ocean => 0x2456a6,
    GeographicType::Beach => 0xe8d47a,
    GeographicType::Canyon => 0xa64b32,
    GeographicType::River => 0x38b4d8,
    GeographicType::Delta => 0xe58a32,
    GeographicType::Standard => 0x78ad55,
    GeographicType::Hills => 0xb1bd55,
    GeographicType::Mountains => 0x8999b0,
  })
}

pub fn climate_color(category: ClimateType) -> Color {
  Color::from_hex(match category {
    ClimateType::IceCap => 0xe8f4ff,
    ClimateType::Tundra => 0xc1d8d0,
    ClimateType::SubArctic => 0x719e98,
    ClimateType::CoolTemperate => 0x4b9b82,
    ClimateType::DryTemperate => 0xb7ae67,
    ClimateType::WarmTemperate => 0x80bd55,
    ClimateType::WetTemperate => 0x299b83,
    ClimateType::Mediterranean => 0xd7b64e,
    ClimateType::Monsoon => 0x168b63,
    ClimateType::Savanna => 0xd3a43b,
    ClimateType::HotDesert => 0xe4772c,
    ClimateType::BadLands => 0xb24d3c,
    ClimateType::Tropical => 0x176b4b,
    ClimateType::DebugClimate => 0xff00ff,
    ClimateType::GeoTest => 0xffffff,
  })
}

/// The title and rows of the color key of a render mode. `points` is whether
/// the elevation sample points are shown, and `interval` is that of the
/// contours.
pub fn color_key(
  mode: RenderMode,
  points: bool,
  interval: i32,
) -> (&'static str, Vec<(Color, &'static str)>) {
  let rows = |rows: &[(u32, &'static str)]| -> Vec<(Color, &'static str)> {
    rows.iter().map(|&(c, name)| (Color::from_hex(c), name)).collect()
  };
  let runoff = || RUNOFF_BANDS.iter().map(|&(_, c, name)| (Color::from_hex(c), name)).collect();
  let gray = || rows(&[(0x000000, "Low"), (0xffffff, "High")]);
  const UPSTREAM: &str = "Upstream cells (64x64 blocks)";

  match mode {
    RenderMode::Biomes => ("Biomes", rows(&[(LAND, "Biome surface"), (WATER, "Water")])),
    RenderMode::Height => ("Height", gray()),
    RenderMode::Geography => (
      "Geography",
      geography_legend().into_iter().map(|(c, name)| (geography_color(c), name)).collect(),
    ),
    RenderMode::Climate => {
      ("Climate", climate_legend().into_iter().map(|(c, name)| (climate_color(c), name)).collect())
    }
    RenderMode::Terrain => {
      let mut key = rows(&[(NAVY, "Sea"), (RIVER_BLUE, "Water on land, Y 63-")]);
      key.extend(TERRAIN_STOPS.iter().map(|&(_, c, name)| (Color::from_hex(c), name)));
      ("Terrain", key)
    }
    RenderMode::RiverNetwork => {
      let mut key = rows(&[(NAVY, "Sea"), (BEIGE, "Land")]);
      key.extend(NETWORK_CLASSES.iter().rev().map(|&(_, c, name)| (Color::from_hex(c), name)));
      (UPSTREAM, key)
    }
    RenderMode::Topo => {
      let mut key = rows(&[(NAVY, "Sea"), (TOPO_WATER, "Water on land"), (BEIGE, "Land")]);
      key.extend(contour_key(interval, Style::Topo));
      ("Topographic", key)
    }
    RenderMode::Voronoi => ("Biome regions", rows(&[(0xff00ff, "Colors identify regions")])),
    RenderMode::Continentalness => ("Continentalness", gray()),
    RenderMode::Erosion => ("Erosion", gray()),
    RenderMode::PeaksValleys => ("Peaks and valleys", gray()),
    RenderMode::LandWater => ("Continents", rows(&[(LAND, "Land"), (OCEAN, "Ocean")])),
    RenderMode::BroadElevation => {
      let mut key =
        rows(&[(OCEAN, "Ocean"), (LOW_LAND, "Land, Y 64"), (HIGH_LAND, "Land, Y 164+")]);
      if points {
        key.extend(rows(&POINT_BANDS));
      }
      ("Broad elevation", key)
    }
    RenderMode::Drainage => (
      "Drainage",
      rows(&[
        (OCEAN, "Ocean"),
        (0xbfa764, "Colors group outlets"),
        (0xffffff, "Hover: downstream"),
      ]),
    ),
    RenderMode::Runoff | RenderMode::Channels => (UPSTREAM, runoff()),
    RenderMode::WatershedChannels => {
      let mut key: Vec<_> = runoff();
      key.extend(rows(&[(0x72624d, "Tints group outlets")]));
      (UPSTREAM, key)
    }
  }
}
