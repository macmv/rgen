use std::sync::Arc;

use rgen_base::Pos;
use rgen_biome::{
  WorldBiomes,
  config::{Config, Settings},
};
use rgen_world::Context;

pub const SEA_LEVEL: f64 = 64.0;

/// The generator for one seed, and what it generates with.
pub struct World {
  pub seed:      u64,
  pub generator: Arc<WorldBiomes>,
  settings:      Arc<Settings>,
}

/// The top of one column.
#[derive(Clone, Copy)]
pub struct Surface {
  /// The height of this column, in blocks.
  pub height: f64,
  pub water:  bool,
}

impl World {
  /// The world of this seed, as the game generates it.
  #[cfg(test)]
  pub fn new(seed: u64) -> World { World::with_config(seed, Config::game()) }

  pub fn with_config(seed: u64, config: Config) -> World {
    let context = Context::new_test(seed);
    let generator = Arc::new(WorldBiomes::new(&context.blocks, context.seed));
    World { seed, generator, settings: Settings::new(config) }
  }

  /// The same world, generated with other settings.
  pub fn reconfigured(&self, config: Config) -> World {
    World {
      seed:      self.seed,
      generator: self.generator.clone(),
      settings:  Settings::new(config),
    }
  }

  /// Makes this thread generate with the settings of this world. Call this
  /// before using the generator.
  pub fn enter(&self) { self.settings.enter(); }

  /// The top of the column at `pos`. An accurate surface includes the 3D noise,
  /// but is much slower.
  pub fn surface(&self, pos: Pos, accurate: bool) -> Surface {
    if accurate {
      self.scanned_surface(pos)
    } else {
      let height = self.generator.sample_height(pos);
      Surface { height, water: height < SEA_LEVEL }
    }
  }

  /// Walks down the column to the highest solid block.
  fn scanned_surface(&self, pos: Pos) -> Surface {
    let mut column = self.generator.height_info(pos);
    // The generator only places water in columns that are this low.
    let low = column.max_height() < SEA_LEVEL;
    for y in (0..column.max_height() as i32).rev() {
      column.move_to(pos.with_y(y));
      if column.underground() {
        let height = f64::from(y + 1);
        return Surface { height, water: low && height < SEA_LEVEL };
      }
    }
    Surface { height: 0.0, water: low }
  }
}
