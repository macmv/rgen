//! Switches and splines that tools can change while the generator is running.
//! This only exists with the `inspector` feature.
//!
//! A [`Config`] applies to the threads that have [entered](Settings::enter) its
//! [`Settings`], so changing it never affects a column that is half way through
//! being generated. Other threads generate what the game does, apart from
//! [`set_splines`](crate::set_splines) and the [`toggles`](crate::toggles).
//!
//! The generator's caches are per thread, or keyed by what they depend on, and
//! entering other settings drops the ones that are out of date.

use std::{
  cell::{Cell, RefCell},
  sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
  },
};

use crate::{
  ClimateType, GeographicType, HeightParts, RawNoise, Splines, feature, toggles::Toggle,
};

#[derive(Debug, Clone)]
pub struct Config {
  /// Block heights come from the watershed path, and the splines do nothing.
  pub flat_terrain:        bool,
  /// The bounded drainage graph, in place of noise band rivers.
  pub watersheds:          bool,
  /// Use 8,000-block noise fields and smooth the JSON climate table junctions.
  pub working_climate_mix: bool,
  pub climate_override:    Option<ClimateType>,
  pub geographic_override: Option<GeographicType>,
  /// 3D density noise, for overhangs and floating land.
  pub noise_3d:            bool,
  /// Off is the blank biome everywhere.
  pub biomes:              bool,
  pub splines:             Splines,
}

impl Config {
  /// What the game generates.
  pub fn game() -> Config {
    Config {
      flat_terrain:        feature::FLAT_TERRAIN,
      watersheds:          feature::WATERSHEDS,
      working_climate_mix: feature::WORKING_CLIMATE_MIX,
      climate_override:    feature::CLIMATE_TYPE_OVERRIDE,
      geographic_override: feature::GEOGRAPHIC_TYPE_OVERRIDE,
      noise_3d:            true,
      biomes:              true,
      splines:             Splines::game(),
    }
  }
}

/// A [`Config`] that threads can generate with.
pub struct Settings {
  /// Never zero, and unique to these settings.
  id:     u64,
  config: Config,
}

/// The parts of the entered settings that are cheap to copy.
#[derive(Clone, Copy)]
pub(crate) struct Flags {
  /// Zero if no settings have been entered.
  id:                             u64,
  pub(crate) flat_terrain:        bool,
  pub(crate) watersheds:          bool,
  pub(crate) working_climate_mix: bool,
  pub(crate) climate_override:    Option<ClimateType>,
  pub(crate) geographic_override: Option<GeographicType>,
  noise_3d:                       bool,
  biomes:                         bool,
}

const GAME: Flags = Flags {
  id:                  0,
  flat_terrain:        feature::FLAT_TERRAIN,
  watersheds:          feature::WATERSHEDS,
  working_climate_mix: feature::WORKING_CLIMATE_MIX,
  climate_override:    feature::CLIMATE_TYPE_OVERRIDE,
  geographic_override: feature::GEOGRAPHIC_TYPE_OVERRIDE,
  noise_3d:            true,
  biomes:              true,
};

thread_local! {
  static FLAGS: Cell<Flags> = const { Cell::new(GAME) };
  static ENTERED: RefCell<Option<Arc<Settings>>> = const { RefCell::new(None) };
}

impl Settings {
  pub fn new(config: Config) -> Arc<Settings> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    Arc::new(Settings { id: NEXT.fetch_add(1, Ordering::Relaxed), config })
  }

  pub fn config(&self) -> &Config { &self.config }

  /// Generates with these settings on this thread, from now on. This is cheap
  /// if they were the last ones entered.
  pub fn enter(self: &Arc<Settings>) {
    let old = FLAGS.get();
    if old.id == self.id {
      return;
    }
    let config = &self.config;
    FLAGS.set(Flags {
      id:                  self.id,
      flat_terrain:        config.flat_terrain,
      watersheds:          config.watersheds,
      working_climate_mix: config.working_climate_mix,
      climate_override:    config.climate_override,
      geographic_override: config.geographic_override,
      noise_3d:            config.noise_3d,
      biomes:              config.biomes,
    });
    ENTERED.set(Some(self.clone()));

    // Surfaces and their shapes depend on most of the settings.
    crate::hilliness::clear_caches();
    // The noise and drainage only depend on this one, and are slow to rebuild.
    if old.watersheds != config.watersheds {
      crate::terrain::clear_caches();
      crate::continents::clear_caches();
      crate::drainage::clear_caches();
      crate::watershed::clear_caches();
    }
  }
}

pub(crate) fn flags() -> Flags { FLAGS.get() }

/// Whether caches of what depends on the settings can be used. Without entered
/// settings, the splines and toggles can change at any time.
pub(crate) fn caching() -> bool { FLAGS.get().id != 0 }

/// The height function with the entered splines, if any are.
pub(crate) fn height_parts(noise: RawNoise) -> Option<HeightParts> {
  ENTERED.with_borrow(|entered| entered.as_ref().map(|s| s.config.splines.height_parts(noise)))
}

/// Whether the entered settings have this part of the generator on.
pub(crate) fn allows(toggle: Toggle) -> bool {
  match toggle {
    Toggle::Noise3d => FLAGS.get().noise_3d,
    Toggle::Biomes => FLAGS.get().biomes,
    _ => true,
  }
}
