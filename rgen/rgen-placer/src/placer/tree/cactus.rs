use rgen_base::{BlockFilter, BlockState, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng};

pub struct Cactus {
  pub place_above:         BlockFilter,
  pub body:                BlockState,
  pub arms:                BlockState,
  pub avg_per_chunk:       f64,
  pub arm_flower_chance:   i32,
  pub trunk_flower_chance: i32,
}

impl Default for Cactus {
  fn default() -> Self {
    Cactus {
      place_above:         block![sand].into(),
      body:                block![rgen:cactus],
      arms:                block![rgen:cactus_arm],
      avg_per_chunk:       1.0,
      arm_flower_chance:   4,
      trunk_flower_chance: 5,
    }
  }
}

impl Placer for Cactus {
  fn radius(&self) -> u8 { 2 }

  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let height = rng.range(2..=3);

    if pos.y + height >= 255 || pos.y <= 1 {
      return Err(UndoError);
    }

    let below_pos = pos + Pos::new(0, -1, 0);
    if !self.place_above.contains(world.get(below_pos)) || world.get(pos) != block![air] {
      return Err(UndoError);
    }

    // Check the whole body and its four horizontal neighbors before writing.
    // Reject slopes/obstacles touching the column rather than burying the
    // cactus.
    for y in 0..=height {
      for (x, z) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
        if world.get(pos + Pos::new(x, y, z)) != block![air] {
          return Err(UndoError);
        }
      }
    }

    let x_or_y = rng.range(0..=1) == 1;

    for unit in -1..=1_i32 {
      if unit == 0 {
        continue;
      }

      let y_chance = rng.range(-1..=1);
      if y_chance != 1 {
        // Arms sit below the tip and above the bottom body block.
        let arm_y = (height + y_chance - 1).max(1);
        let mut arm_pos = pos;

        if x_or_y {
          arm_pos = arm_pos + Pos::new(unit, arm_y, 0);
        } else {
          arm_pos = arm_pos + Pos::new(0, arm_y, unit);
        }

        if world.get(arm_pos) == block![air] {
          let arm_state = if !x_or_y && unit == -1 {
            2
          } else if !x_or_y && unit == 1 {
            0
          } else if unit == -1 {
            1
          } else {
            3
          };

          world.set(arm_pos, self.arms.with_data(arm_state));
          // A small flower occasionally grows on the arm tip.
          let flower_pos = arm_pos + Pos::new(0, 1, 0);
          if rng.range(0..self.arm_flower_chance) == 0 && world.get(flower_pos) == block![air] {
            world.set(flower_pos, block![rgen:small_cactus_flower].with_data(arm_state));
          }
        }
      } else {
        continue;
      }
    }

    // Builds the trunk.
    for y in 0..=height {
      world.set(pos + Pos::new(0, y, 0), self.body);
    }

    // Large flowers occasionally grow on the green cactus trunk tip.
    let flower_pos = pos + Pos::new(0, height + 1, 0);
    if rng.range(0..self.trunk_flower_chance) == 0 && world.get(flower_pos) == block![air] {
      world.set(flower_pos, block![rgen:large_cactus_flower]);
    }

    Ok(())
  }
}
