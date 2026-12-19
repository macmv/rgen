use rgen_base::{BlockFilter, BlockState, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng};

pub struct PalmTree {
  pub place_above:   BlockFilter,
  pub trunk:         BlockState,
  pub leaves:        BlockState,
  pub avg_per_chunk: f64,
}

impl Default for PalmTree {
  fn default() -> Self {
    PalmTree {
      avg_per_chunk: 2.0,
      place_above:   block![sand].into(),
      trunk:         block![rgen:log[variant = "palm", axis = "y"]],
      leaves:        block![rgen:leaves[variant = "palm", check_decay = false, decayable = false]],
    }
  }
}

impl Placer for PalmTree {
  fn radius(&self) -> u8 { 12 }

  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, mut pos: Pos) -> Result {
    let height = rng.range(8..=13);

    if pos.y + height + 2 >= 255 || pos.y <= 1 {
      return Err(UndoError);
    }

    let below_pos = pos + Pos::new(0, -1, 0);
    if !self.place_above.contains(world.get(below_pos)) || world.get(pos) != block![air] {
      return Err(UndoError);
    }

    let origin = pos;
    let mut trunk = Vec::new();
    let mut crown = Vec::new();
    let sway_x = rng.range(-1.0..=1.0);
    let sway_z = rng.range(-1.0..=1.0);
    let mut x = 0.0_f64;
    let mut z = 0.0_f64;
    for y in 0..height {
      x += sway_x * (1.0 - y as f64 / height as f64);
      z += sway_z * (1.0 - y as f64 / height as f64);

      trunk.push(pos);
      let next_x = origin.x + x.round() as i32;
      let next_z = origin.z + z.round() as i32;
      while pos.x != next_x {
        pos.x += (next_x - pos.x).signum();
        trunk.push(pos);
      }
      while pos.z != next_z {
        pos.z += (next_z - pos.z).signum();
        trunk.push(pos);
      }
      pos.y += 1;
    }

    // Leaves.
    for i in 0..5_i32 {
      let y_offset = if i <= 2 { i } else { 4 - i };

      let chance = match i {
        0 => 10,
        1 => 9,
        2 => 7,
        3 => 5,
        4 => 1,
        _ => unreachable!(),
      };

      let radius = i + 1;
      for x in -radius..=radius {
        for z in -radius..=radius {
          let dist = x.pow(2) + z.pow(2);

          if dist > radius.pow(2) - 4 && dist <= radius.pow(2) + 3 && rng.range(0..=10) < chance {
            crown.push(pos + Pos::new(x, y_offset, z));
          }
        }
      }
    }

    // Add a couple more leaves down the trunk.
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
      for i in 1..rng.range(1..=3) {
        crown.push(pos + Pos::new(dx, -i, dz));
      }
    }

    if trunk.iter().chain(&crown).any(|&p| world.get(p) != block![air]) {
      return Err(UndoError);
    }
    for p in crown {
      world.set(p, self.leaves);
    }
    for p in trunk {
      world.set(p, self.trunk);
    }

    Ok(())
  }
}
