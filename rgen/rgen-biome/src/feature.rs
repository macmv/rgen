//! Constant time features for enabling/disabling things in the world
//! generation.
//!
//! These are mostly for testing, or for new features that are in progress.

use crate::table::{ClimateType, GeographicType};

/// Removes all chunks from 0-8 on the X axis, which gives a side view of all
/// the ores in a chunk.
pub const DEBUG_ORES: bool = false;

/// Select an isolated generation layer for visual inspection of mangrove trees.
pub const MANGROVE_VIEW: rgen_placer::placer::MangroveView = rgen_placer::placer::MangroveView::Tree;

/// Enables village generation.
pub const VILLAGES: bool = false;

/// Use a grass-covered Acacia log on the exposed base trunk block.
pub const ACACIA_GRASS_PANTS: bool = true;

/// Overrides the geographic type of the world.
pub const GEOGRAPHIC_TYPE_OVERRIDE: Option<GeographicType> = None;

/// Overrides the climate type of the world.
pub const CLIMATE_TYPE_OVERRIDE: Option<ClimateType> = None;

/// Use 4,000-block climate noise and preview Sub-Arctic with concrete.
/// Disable this to use the original temperature and humidity noise.
/// A single-climate override above takes priority.
pub const WORKING_CLIMATE_MIX: bool = true;

/// Override the entire world to be a single biome (the blank biome).
/// In table.rs To change the biome, modify the biome_categories macro, and
/// change the blank biome composition
pub const BIOME_OVERRIDE: bool = false;

/// Replaces everything with a superflat world.
pub const SUPERFLAT: bool = false;

/// Temporary flat land baseline while the terrain generator is being
/// redesigned. Biome surface layers and decoration still run on top of this
/// baseline.
pub const FLAT_TERRAIN: bool = true;

/// Select an ecoregion in a climate mix while retaining geography-specific variants.
/// Use an ecoregion name such as `wooded_savanna`; set to None to use the mix.
pub const ECOREGION_OVERRIDE: Option<(ClimateType, &str)> = None;

/// Optional single-biome override for testing, independent of climate mixes.
pub const NAMED_BIOME_OVERRIDE: Option<(&str, crate::biome::BiomeFn)> = None;

/// Geography-specific variants of a named test override.
/// Entries apply only when their parent biome name matches
/// NAMED_BIOME_OVERRIDE.
pub const NAMED_BIOME_VARIANTS: &[(&str, GeographicType, &str, crate::biome::BiomeFn)] = &[
  (
    "conifer_woodland",
    GeographicType::Mountains,
    "conifer_woodland_mountains",
    crate::biome::conifer_woodland_mountains,
  ),
  (
    "conifer_woodland",
    GeographicType::Hills,
    "conifer_woodland_hills",
    crate::biome::conifer_woodland_hills,
  ),
  (
    "conifer_woodland",
    GeographicType::River,
    "conifer_woodland_river",
    crate::biome::conifer_woodland_river,
  ),
  (
    "cherry_blossom_grove",
    GeographicType::River,
    "cherry_blossom_grove_river",
    crate::biome::cherry_blossom_grove_river,
  ),
  (
    "cherry_blossom_grove",
    GeographicType::Mountains,
    "cherry_blossom_grove_mountains",
    crate::biome::cherry_blossom_grove_mountains,
  ),
  ("lush_desert", GeographicType::River, "lush_desert_river", crate::biome::lush_desert_river),
  ("lush_desert", GeographicType::Canyon, "lush_desert_canyon", crate::biome::lush_desert_canyon),
  (
    "lush_desert",
    GeographicType::Hills,
    "desert_mountain_hills",
    crate::biome::desert_mountain_hills,
  ),
  (
    "lush_desert",
    GeographicType::Mountains,
    "desert_mountain_scrub",
    crate::biome::desert_mountain_scrub,
  ),
  ("lush_desert", GeographicType::Beach, "lush_desert_beach", crate::biome::lush_desert_beach),
  ("lush_desert", GeographicType::Delta, "lush_desert_delta", crate::biome::lush_desert_delta),
  (
    "arid_woodland",
    GeographicType::River,
    "arid_woodland_river",
    crate::biome::arid_woodland_river,
  ),
  ("arid_woodland", GeographicType::Hills, "painted_mesa", crate::biome::painted_mesa),
  ("arid_woodland", GeographicType::Mountains, "painted_mesa", crate::biome::painted_mesa),
  ("arid_woodland", GeographicType::Beach, "red_rock_shore", crate::biome::red_rock_shore),
  ("arid_woodland", GeographicType::Delta, "red_reed_marsh", crate::biome::red_reed_marsh),
  (
    "red_scrubland",
    GeographicType::River,
    "red_scrubland_river",
    crate::biome::red_scrubland_river,
  ),
  ("red_scrubland", GeographicType::Hills, "painted_mesa", crate::biome::painted_mesa),
  ("red_scrubland", GeographicType::Mountains, "painted_mesa", crate::biome::painted_mesa),
  ("red_scrubland", GeographicType::Beach, "red_rock_shore", crate::biome::red_rock_shore),
  ("red_scrubland", GeographicType::Delta, "red_reed_marsh", crate::biome::red_reed_marsh),
  ("painted_mesa", GeographicType::River, "painted_mesa_river", crate::biome::painted_mesa_river),
  ("painted_mesa", GeographicType::Beach, "painted_mesa_beach", crate::biome::painted_mesa_beach),
  ("painted_mesa", GeographicType::Delta, "painted_mesa_delta", crate::biome::painted_mesa_delta),
];

/// Experimental bounded drainage graph, replacing noise-band rivers.
pub const WATERSHEDS: bool = false;

// The switches that tools can change at runtime, see `config`. These are read
// through functions, which are the constants without the `inspector` feature.
macro_rules! switches {
  ($($name:ident: $ty:ty = $constant:ident;)*) => {
    $(
      #[cfg(not(feature = "inspector"))]
      #[inline(always)]
      pub fn $name() -> $ty { $constant }

      #[cfg(feature = "inspector")]
      #[inline]
      pub fn $name() -> $ty { crate::config::flags().$name }
    )*
  };
}

switches! {
  flat_terrain: bool = FLAT_TERRAIN;
  watersheds: bool = WATERSHEDS;
  working_climate_mix: bool = WORKING_CLIMATE_MIX;
  climate_override: Option<ClimateType> = CLIMATE_TYPE_OVERRIDE;
  geographic_override: Option<GeographicType> = GEOGRAPHIC_TYPE_OVERRIDE;
}
