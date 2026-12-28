//! What is known about the samples of a region, apart from how it is colored.
//!
//! The facts are split into layers, by what they cost to generate, so that only
//! the layers that a view needs are generated, and views can share them. A
//! layer is a pure function of the world, the region (which includes the zoom
//! level) and its [`LayerKind`].

use std::{ops::Range, sync::Arc};

use rgen_base::Pos;
use rgen_biome::{ClimateType, GeographicType};

use crate::{
  region::{REGION_SIZE, RegionPos},
  relief,
  world::{Surface, World},
};

/// Samples around each side of a region that are painted along with it, so
/// that a smoothed texture has neighbors for the texels at its edges.
pub const PAINT_BORDER: i32 = 1;

/// Samples of surface around each side of a region. Past the painted ones,
/// this takes the neighbors of the edges, for hillshading,
/// and then as far as smoothing the heights reaches.
pub fn surface_border(stride: i32) -> i32 {
  PAINT_BORDER + 1 + relief::PASSES * relief::smoothing_radius(stride)
}

/// How far west of a column the terrain map looks for its slope, in blocks.
/// This is the same at every level, so a column is shaded alike at every zoom.
pub const SHADE_SPAN: i32 = 8;

/// Columns are sampled at the top of the world, for surface biomes.
const SAMPLE_Y: i32 = 255;

/// The position of one sample of a region. Samples outside of the region, such
/// as those of the border, have coordinates below 0 or from [`REGION_SIZE`].
pub fn sample_pos(region: RegionPos, x: i32, z: i32) -> Pos {
  let stride = region.stride();
  region.min_block_pos() + Pos::new(x * stride, SAMPLE_Y, z * stride)
}

/// A rectangle of samples, addressed by sample coordinates of its region.
struct Grid<T> {
  xs:    Range<i32>,
  zs:    Range<i32>,
  cells: Vec<T>,
}

impl<T: Copy> Grid<T> {
  fn new(xs: Range<i32>, zs: Range<i32>, mut sample: impl FnMut(i32, i32) -> T) -> Grid<T> {
    let mut cells = Vec::with_capacity(xs.len() * zs.len());
    for z in zs.clone() {
      for x in xs.clone() {
        cells.push(sample(x, z));
      }
    }
    Grid { xs, zs, cells }
  }

  /// One sample for each in the region, and `border` more around each side.
  fn region(border: i32, sample: impl FnMut(i32, i32) -> T) -> Grid<T> {
    let edge = -border..REGION_SIZE + border;
    Grid::new(edge.clone(), edge, sample)
  }

  fn get(&self, x: i32, z: i32) -> T {
    // Checked, as an x outside of the grid would otherwise read another row.
    assert!(self.xs.contains(&x) && self.zs.contains(&z), "sample {x}, {z} is not in this layer");
    self.cells[(z - self.zs.start) as usize * self.xs.len() + (x - self.xs.start) as usize]
  }

  fn byte_size(&self) -> usize { self.cells.len() * size_of::<T>() }
}

/// The point noise of one column, all of which is cheap to sample.
#[derive(Clone, Copy)]
pub struct NoiseSample {
  pub continentalness: f32,
  pub erosion:         f32,
  pub peaks_valleys:   f32,
  /// The continent land/water mask.
  pub land:            bool,
  pub climate:         ClimateType,
  pub temperature:     f32,
  pub humidity:        f32,
  /// The weighted biome roll.
  pub region_roll:     u32,
}

pub struct RegionLabels<T>(Grid<T>);

impl<T: Copy + Eq> RegionLabels<T> {
  pub fn boundary(&self, x: i32, z: i32) -> bool {
    let here = self.0.get(x, z);
    here != self.0.get(x - 1, z) || here != self.0.get(x, z - 1)
  }
}

pub struct NoiseLayer {
  region:  RegionPos,
  samples: Grid<NoiseSample>,
}

impl NoiseLayer {
  pub fn new(world: &World, region: RegionPos) -> NoiseLayer {
    world.enter();
    let g = &world.generator;
    let samples = Grid::region(PAINT_BORDER, |x, z| {
      let pos = sample_pos(region, x, z);
      let (climate, temperature, humidity) = g.climate_inputs(pos);
      NoiseSample {
        continentalness: g.sample_continentalness(pos) as f32,
        erosion:         g.sample_erosion(pos) as f32,
        peaks_valleys:   g.sample_peaks_valleys(pos) as f32,
        land:            g.is_continent_land(pos),
        climate,
        temperature: temperature as f32,
        humidity: humidity as f32,
        region_roll:     g.biome_region_roll(pos),
      }
    });
    NoiseLayer { region, samples }
  }

  /// The noise of this sample, which may be up to [`PAINT_BORDER`] outside of
  /// the region.
  pub fn get(&self, x: i32, z: i32) -> NoiseSample { self.samples.get(x, z) }

  pub fn byte_size(&self) -> usize { self.samples.byte_size() }
}

/// The top of each column, with a [`surface_border`] around the region, and the
/// extra heights that the terrain map needs to its west.
pub struct SurfaceLayer {
  accurate: bool,
  border:   i32,
  /// How many samples [`SHADE_SPAN`] is.
  shade:    i32,
  surfaces: Grid<Surface>,
  /// The heights west of the border that [`SurfaceLayer::west_height`] needs.
  /// This is empty when samples are far enough apart.
  west:     Grid<f64>,
}

impl SurfaceLayer {
  /// An accurate surface includes the 3D noise, but is much slower.
  pub fn new(world: &World, region: RegionPos, accurate: bool) -> SurfaceLayer {
    world.enter();
    let surface = |x, z| world.surface(sample_pos(region, x, z), accurate);
    let border = surface_border(region.stride());
    let shade = SHADE_SPAN / region.stride();
    let surfaces = Grid::region(border, surface);
    let west =
      Grid::new(-shade..(-border).max(-shade), 0..REGION_SIZE, |x, z| surface(x, z).height);
    SurfaceLayer { accurate, border, shade, surfaces, west }
  }

  /// The samples around each side of the region.
  pub fn border(&self) -> i32 { self.border }

  /// The column of this sample, which may be in the border.
  pub fn get(&self, x: i32, z: i32) -> Surface { self.surfaces.get(x, z) }

  /// The height of the column [`SHADE_SPAN`] blocks west of this sample of the
  /// region.
  pub fn west_height(&self, x: i32, z: i32) -> f64 {
    let x = x - self.shade;
    if x >= -self.border { self.surfaces.get(x, z).height } else { self.west.get(x, z) }
  }

  pub fn byte_size(&self) -> usize { self.surfaces.byte_size() + self.west.byte_size() }
}

#[derive(Clone, Copy)]
struct BiomeSample {
  geography: GeographicType,
  climate: ClimateType,
  row: u16,
  row_count: u16,
}

pub struct BiomesLayer {
  samples: Grid<BiomeSample>,
}

impl BiomesLayer {
  pub fn new(world: &World, region: RegionPos) -> BiomesLayer {
    world.enter();
    let g = &world.generator;
    let samples = Grid::region(0, |x, z| {
      let pos = sample_pos(region, x, z);
      let (climate, row) = g.ecoregion_row_at(pos);
      let count = g.ecoregion_rows(climate).len();
      BiomeSample {
        geography: g.geographic_type(pos),
        climate,
        row: u16::try_from(row).expect("ecoregion row fits in a tile sample"),
        row_count: u16::try_from(count).expect("ecoregion count fits in a tile sample"),
      }
    });
    BiomesLayer { samples }
  }

  pub fn ecoregion(&self, x: i32, z: i32) -> (ClimateType, usize, usize) {
    let sample = self.samples.get(x, z);
    (sample.climate, usize::from(sample.row), usize::from(sample.row_count))
  }

  pub fn geography(&self, x: i32, z: i32) -> GeographicType { self.samples.get(x, z).geography }

  pub fn byte_size(&self) -> usize { self.samples.byte_size() }
}

/// How one column drains.
#[derive(Clone, Copy)]
pub struct WatershedSample {
  /// The elevation that drainage is planned with.
  pub broad_elevation: f64,
  /// The block x and z of where water flows out to. This is `None` at sea.
  pub outlet:          Option<(i32, i32)>,
}

/// Runoff isn't included: only the channel overlay and hover use it, and it is
/// far too slow to work out for every sample of a region.
pub struct WatershedLayer {
  samples: Grid<WatershedSample>,
}

impl WatershedLayer {
  /// `noise` must be of the same region.
  pub fn new(world: &World, region: RegionPos, noise: &NoiseLayer) -> WatershedLayer {
    assert!(noise.region == region, "noise is of another region");
    world.enter();
    let g = &world.generator;
    let samples = Grid::region(0, |x, z| {
      let pos = sample_pos(region, x, z);
      WatershedSample {
        broad_elevation: g.broad_elevation(pos),
        outlet:          noise.get(x, z).land.then(|| g.drainage(pos).outlet),
      }
    });
    WatershedLayer { samples }
  }

  pub fn get(&self, x: i32, z: i32) -> WatershedSample { self.samples.get(x, z) }

  pub fn byte_size(&self) -> usize { self.samples.byte_size() }
}

/// Which layer of a region. With a [`RegionPos`], this is everything that a
/// layer of one world depends on, so the two make a cache key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LayerKind {
  RegionClimates,
  Ecoregions,
  Noise,
  Surface {
    /// Find the surface by scanning each column, rather than from the height
    /// function alone.
    accurate: bool,
  },
  Biomes,
  Watershed,
}

/// A generated layer, which is cheap to clone.
#[derive(Clone)]
pub enum Layer {
  RegionClimates(Arc<RegionLabels<ClimateType>>),
  Ecoregions(Arc<RegionLabels<u16>>),
  Noise(Arc<NoiseLayer>),
  Surface(Arc<SurfaceLayer>),
  Biomes(Arc<BiomesLayer>),
  Watershed(Arc<WatershedLayer>),
}

impl Layer {
  pub fn kind(&self) -> LayerKind {
    match self {
      Layer::Ecoregions(_) => LayerKind::Ecoregions,
      Layer::RegionClimates(_) => LayerKind::RegionClimates,
      Layer::Noise(_) => LayerKind::Noise,
      Layer::Surface(surface) => LayerKind::Surface { accurate: surface.accurate },
      Layer::Biomes(_) => LayerKind::Biomes,
      Layer::Watershed(_) => LayerKind::Watershed,
    }
  }

  /// The memory that this layer takes up.
  pub fn byte_size(&self) -> usize {
    match self {
      Layer::Ecoregions(layer) => layer.0.byte_size(),
      Layer::RegionClimates(layer) => layer.0.byte_size(),
      Layer::Noise(layer) => layer.byte_size(),
      Layer::Surface(layer) => layer.byte_size(),
      Layer::Biomes(layer) => layer.byte_size(),
      Layer::Watershed(layer) => layer.byte_size(),
    }
  }
}

/// Generates a layer of a region. The layer asked for is last in the result.
/// Before it are the layers that had to be generated along the way, which are
/// worth keeping.
///
/// The noise layer of this region can be given if it is cached, to save
/// generating it again.
pub fn generate(
  world: &World,
  kind: LayerKind,
  region: RegionPos,
  noise: Option<&NoiseLayer>,
) -> Vec<Layer> {
  let new_noise = || Arc::new(NoiseLayer::new(world, region));
  match kind {
    LayerKind::Ecoregions => {
      let grid = Grid::region(PAINT_BORDER + 1, |x, z| {
        world.generator.ecoregion_cell(sample_pos(region, x, z))
      });
      vec![Layer::Ecoregions(Arc::new(RegionLabels(grid)))]
    }
    LayerKind::RegionClimates => {
      world.enter();
      let grid = Grid::region(PAINT_BORDER + 1, |x, z| {
        world.generator.region_climate_at(sample_pos(region, x, z))
      });
      vec![Layer::RegionClimates(Arc::new(RegionLabels(grid)))]
    }
    LayerKind::Noise => vec![Layer::Noise(new_noise())],
    LayerKind::Surface { accurate } => {
      vec![Layer::Surface(Arc::new(SurfaceLayer::new(world, region, accurate)))]
    }
    LayerKind::Biomes => vec![Layer::Biomes(Arc::new(BiomesLayer::new(world, region)))],
    LayerKind::Watershed => {
      let watershed =
        |noise: &NoiseLayer| Layer::Watershed(Arc::new(WatershedLayer::new(world, region, noise)));
      match noise {
        Some(noise) => vec![watershed(noise)],
        None => {
          let noise = new_noise();
          let watershed = watershed(&noise);
          vec![Layer::Noise(noise), watershed]
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// A fine region and a coarse one, at negative coordinates.
  const REGIONS: [(u8, i32, i32); 2] = [(0, -3, 5), (3, -1, -1)];

  fn regions() -> impl Iterator<Item = RegionPos> {
    REGIONS.into_iter().map(|(level, x, z)| RegionPos::new(level, x, z))
  }

  /// Sample coordinates spread over a region, including all of its corners.
  fn samples() -> impl Iterator<Item = (i32, i32)> {
    let along = || (0..REGION_SIZE).step_by(9).chain([REGION_SIZE - 1]);
    along().flat_map(move |z| along().map(move |x| (x, z)))
  }

  #[test]
  fn noise_matches_generator() {
    let world = World::new(1234);
    let g = &world.generator;
    for region in regions() {
      let layer = NoiseLayer::new(&world, region);
      for (x, z) in samples() {
        let pos = sample_pos(region, x, z);
        let sample = layer.get(x, z);
        assert_eq!(sample.continentalness, g.sample_continentalness(pos) as f32);
        assert_eq!(sample.erosion, g.sample_erosion(pos) as f32);
        assert_eq!(sample.peaks_valleys, g.sample_peaks_valleys(pos) as f32);
        assert_eq!(sample.land, g.is_continent_land(pos));
        assert_eq!(sample.climate, g.climate_type(pos));
        assert_eq!(sample.region_roll, g.biome_region_roll(pos));
      }
    }
  }

  #[test]
  fn surface_matches_generator() {
    let world = World::new(1234);
    for level in 0..=crate::region::MAX_LEVEL {
      let region = RegionPos::new(level, -1, 2);
      for accurate in [false, true] {
        // Accurate surfaces are slow, and nothing about them depends on level.
        if accurate && level != 0 {
          continue;
        }
        let layer = SurfaceLayer::new(&world, region, accurate);
        let border = surface_border(region.stride());
        let edges = [-border, -1, 0, 1, 7, 8, 64, REGION_SIZE - 1, REGION_SIZE + border - 1];
        let check = |x, z| {
          let actual = layer.get(x, z);
          let expected = world.surface(sample_pos(region, x, z), accurate);
          assert_eq!((actual.height, actual.water), (expected.height, expected.water));
        };
        for z in edges {
          for x in edges {
            check(x, z);
          }
        }
        for x in (0..10).chain([REGION_SIZE - 1]) {
          let west = sample_pos(region, x, 3) + Pos::new(-SHADE_SPAN, 0, 0);
          assert_eq!(layer.west_height(x, 3), world.surface(west, accurate).height);
        }
      }
    }
  }

  #[test]
  fn ecoregion_shades_match_weighted_climate_rows() {
    let world = World::new(1234);
    let g = &world.generator;
    for region in regions() {
      let layer = BiomesLayer::new(&world, region);
      for (x, z) in samples() {
        let pos = sample_pos(region, x, z);
        let climate = g.region_climate_at(pos);
        let rows = g.ecoregion_rows(climate);
        let mut roll = g.biome_region_roll(pos) % rows.iter().map(|b| b.rarity).sum::<u32>();
        let row = rows.iter().position(|b| {
          if roll < b.rarity { true } else { roll -= b.rarity; false }
        }).unwrap();
        assert_eq!(layer.ecoregion(x, z), (climate, row, rows.len()));
        assert_eq!(layer.geography(x, z), g.geographic_type(pos));
      }
    }
  }

  #[test]
  fn watershed_matches_generator_and_fills_noise() {
    let world = World::new(1234);
    let g = &world.generator;
    let mut on_land = 0;
    for region in regions() {
      let layers = generate(&world, LayerKind::Watershed, region, None);
      let [Layer::Noise(noise), Layer::Watershed(watershed)] = &layers[..] else {
        panic!("expected noise, then watershed");
      };
      for (x, z) in samples() {
        let pos = sample_pos(region, x, z);
        let land = g.is_continent_land(pos);
        on_land += u32::from(land);
        assert_eq!(noise.get(x, z).land, land);
        assert_eq!(noise.get(x, z).erosion, g.sample_erosion(pos) as f32);
        assert_eq!(watershed.get(x, z).broad_elevation, g.broad_elevation(pos));
        assert_eq!(watershed.get(x, z).outlet, land.then(|| g.drainage(pos).outlet));
      }

      // With the noise at hand, only the watershed is generated.
      let layers = generate(&world, LayerKind::Watershed, region, Some(noise));
      assert!(matches!(layers[..], [Layer::Watershed(_)]));
    }
    assert!(on_land > 0, "no outlets were compared");
  }

  #[test]
  fn generated_layers_are_of_the_kind_asked_for() {
    let world = World::new(1234);
    let region = RegionPos::new(1, 0, 0);
    let kinds = [
      LayerKind::Noise,
      LayerKind::Surface { accurate: false },
      LayerKind::Biomes,
      LayerKind::Watershed,
    ];
    for kind in kinds {
      let layers = generate(&world, kind, region, None);
      let layer = layers.last().unwrap();
      assert_eq!(layer.kind(), kind);
      assert!(layer.byte_size() > 0);
    }
  }
}
