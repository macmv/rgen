use rgen_base::Pos;
use rgen_biome::WorldBiomes;
use rgen_world::Context;

pub const SEA_LEVEL: f64 = 64.0;

/// The generator for one seed.
pub struct World {
  pub seed:      u64,
  pub generator: WorldBiomes,
}

/// The top of one column.
#[derive(Clone, Copy)]
pub struct Surface {
  /// The height of this column, in blocks.
  pub height: f64,
  pub water:  bool,
}

impl World {
  pub fn new(seed: u64) -> World {
    let context = Context::new_test(seed);
    World { seed, generator: WorldBiomes::new(&context.blocks, context.seed) }
  }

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
