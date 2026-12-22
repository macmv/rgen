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

  pub fn surface(&self, pos: Pos) -> Surface {
    let height = self.generator.sample_height(pos);
    Surface { height, water: height < SEA_LEVEL }
  }
}
