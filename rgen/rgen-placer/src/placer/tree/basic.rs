use std::ops::RangeInclusive;

use rgen_base::{BlockFilter, BlockState, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng};

pub struct BasicTree {
  pub place_above:   BlockFilter,
  pub trunk:         BlockState,
  pub leaves:        BlockState,
  pub avg_per_chunk: f64,
  /// Number of log blocks, excluding the leaf above the trunk. Minimum three.
  pub trunk_height: RangeInclusive<i32>,
}

impl Default for BasicTree {
  fn default() -> Self {
    BasicTree {
      place_above:   block![grass].into(),
      trunk:         block![log[variant = "oak"]],
      leaves:        block![leaves[variant = "oak"]],
      avg_per_chunk: 0.8,
      trunk_height: 6..=9,
    }
  }
}

impl Placer for BasicTree {
  fn radius(&self) -> u8 { 2 }

  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    self.place_tree(world, rng, pos, |_| {})
  }
}

pub struct OakTreeWithLitter(pub BasicTree);

impl Placer for OakTreeWithLitter {
  fn radius(&self) -> u8 { self.0.radius() }
  fn avg_per_chunk(&self) -> f64 { self.0.avg_per_chunk() }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let mut lowest = [[None::<Pos>; 5]; 5];
    self.0.place_tree(world, rng, pos, |leaf| {
      if leaf.x != pos.x || leaf.z != pos.z {
        let column = &mut lowest[(leaf.x - pos.x + 2) as usize][(leaf.z - pos.z + 2) as usize];
        // BasicTree visits leaves from bottom to top.
        column.get_or_insert(leaf);
      }
    })?;
    for leaf in lowest.into_iter().flatten().flatten() {
      super::seasonal::scatter_leaf_litter(world, rng, leaf, &self.0.place_above, None);
    }
    Ok(())
  }
}

impl BasicTree {
  fn place_tree(
    &self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos, mut on_leaf: impl FnMut(Pos),
  ) -> Result {
    if self.trunk_height.is_empty() || *self.trunk_height.start() < 3 {
      return Err(UndoError);
    }
    let height = rng.range(self.trunk_height.clone()) - 1;

    if pos.y + height + 2 >= 255 || pos.y <= 1 {
      return Err(UndoError);
    }

    let below_pos = pos + Pos::new(0, -1, 0);
    if !self.place_above.contains(world.get(below_pos)) || world.get(pos) != block![air] {
      return Err(UndoError);
    }

    // Builds the main body.
    for y in -2..=-1_i32 {
      for x in -2..=2_i32 {
        for z in -2..=2_i32 {
          // Remove the corners.
          if (x.abs() == 2 && z.abs() == 2) && rng.range(0..=1) == 0 {
            continue;
          }

          let pos = pos + Pos::new(x, y + height, z);
          if world.get(pos) == BlockState::AIR {
            world.set(pos, self.leaves);
            on_leaf(pos);
          }
        }
      }
    }

    // Builds the peak.
    for y in 0..=1_i32 {
      for x in -1..=1_i32 {
        for z in -1..=1_i32 {
          // Remove the corners.
          if x.abs() == 1 && z.abs() == 1 && y == 1 {
            continue; // next loop
          }

          let pos = pos + Pos::new(x, y + height, z);
          if world.get(pos) == BlockState::AIR {
            world.set(pos, self.leaves);
            on_leaf(pos);
          }
        }
      }
    }

    // Builds the trunk.
    for y in 0..=height {
      world.set(pos + Pos::new(0, y, 0), self.trunk);
    }

    Ok(())
  }
}
