use rgen_base::{BlockFilter, BlockState, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng};

pub struct TerraceJungleTree {
  place_above: BlockFilter,
  trunk:       BlockState,
  leaves:      BlockState,
  cocoa:       BlockState,

  avg_per_chunk: f64,
  epiphytes:     Vec<(BlockState, i32)>,
}

impl TerraceJungleTree {
  pub fn new(
    place_above: BlockFilter,
    avg_per_chunk: f64,
    epiphytes: Vec<(BlockState, i32)>,
  ) -> Self {
    Self {
      avg_per_chunk,
      epiphytes,
      place_above,
      trunk: block![log[3]],
      leaves: block![leaves[variant = "jungle", check_decay = false, decayable = false]],
      cocoa: block![cocoa[0]],
    }
  }
}

impl Placer for TerraceJungleTree {
  fn radius(&self) -> u8 { 7 }

  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let height = rng.range(15..=20);

    if pos.y + height + 2 >= 255 || pos.y <= 1 {
      return Err(UndoError);
    }

    let below_pos = pos + Pos::new(0, -1, 0);
    if !self.place_above.contains(world.get(below_pos)) || world.get(pos) != block![air] {
      return Err(UndoError);
    }

    let mut logs = vec![pos];
    let mut terraces = Vec::new();
    let mut tops = Vec::new();
    for _ in 0..rng.range(1..=3) {
      Self::plan_trunk(rng, pos, height, &mut logs, &mut terraces, &mut tops);
    }
    if logs.iter().any(|&p| world.get(p) != block![air]) {
      return Err(UndoError);
    }
    for &p in &logs {
      world.set(p, self.trunk);
    }
    for &terrace in &terraces {
      self.place_leaves(world, rng, terrace);
    }
    for top in tops {
      self.place_top_leaves(world, rng, top);
    }
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
      for i in 0..rng.range(1..=3) {
        let pos = pos + Pos::new(dx, i, dz);
        if world.get(pos) == block![air] {
          world.set(pos, self.leaves);
        }
      }
    }

    logs.sort_unstable_by_key(|p| (p.y, p.x, p.z));
    logs.dedup();
    let cover = block![rgen:covered_jungle_log[axis = "y"]];
    for support in logs {
      let target = support + Pos::new(0, 1, 0);
      if support.y - pos.y >= (height + 2) / 3 || world.get(target) != block![air] {
        self.place_cocoa_beans(world, rng, support);
        continue;
      }

      world.set(support, cover);
      let mut roll = rng.range(0..100);
      for &(plant, chance) in &self.epiphytes {
        if roll < chance {
          world.set(target, plant);
          break;
        }
        roll -= chance;
      }
    }

    Ok(())
  }
}

impl TerraceJungleTree {
  fn plan_trunk(
    rng: &mut Rng,
    base: Pos,
    height: i32,
    logs: &mut Vec<Pos>,
    terraces: &mut Vec<Pos>,
    tops: &mut Vec<Pos>,
  ) {
    let sway_x = rng.range(-0.8..=0.8);
    let sway_z = rng.range(-0.8..=0.8);
    let mut x = 0.0_f64;
    let mut z = 0.0_f64;
    let mut trunk = base;
    let mut next_terrace = rng.range(4..=7);
    for y in 0..height {
      x = (x + sway_x * rng.range(-1.0..=2.0)).clamp(-4.0, 4.0);
      z = (z + sway_z * rng.range(-1.0..=2.0)).clamp(-4.0, 4.0);

      trunk.y = base.y + y;
      logs.push(trunk);
      let next_x = base.x + x.round() as i32;
      let next_z = base.z + z.round() as i32;
      while trunk.x != next_x {
        trunk.x += (next_x - trunk.x).signum();
        logs.push(trunk);
      }
      while trunk.z != next_z {
        trunk.z += (next_z - trunk.z).signum();
        logs.push(trunk);
      }
      if y == next_terrace {
        terraces.push(trunk + Pos::new(0, 1, 0));
        next_terrace += rng.range(4..=7);
      }
    }
    terraces.push(trunk + Pos::new(0, 1, 0));
    tops.push(trunk + Pos::new(0, 2, 0));
  }

  fn place_leaves(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) {
    let radius = 3_i32;
    for x in -radius..=radius {
      for z in -radius..=radius {
        let dist = x.pow(2) + z.pow(2);

        if dist <= radius.pow(2) {
          let pos = pos + Pos::new(x, 0, z);
          if world.get(pos) == block![air] {
            world.set(pos, self.leaves);
          }
        }
      }
    }

    // Add a couple more leaves down the trunk.
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
      for i in 1..rng.range(1..=3) {
        let pos = pos + Pos::new(dx, -i, dz);
        if world.get(pos) == block![air] {
          world.set(pos, self.leaves);
        }
      }
    }
  }

  fn place_top_leaves(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) {
    for x in -1..=1_i32 {
      for z in -1..=1_i32 {
        if (x.abs() + z.abs()) >= 2 && rng.range(0..=1) == 0 {
          continue;
        }

        let pos = pos + Pos::new(x, 0, z);
        if world.get(pos) == block![air] {
          world.set(pos, self.leaves);
        }
      }
    }
  }

  fn place_cocoa_beans(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) {
    if rng.range(0..16) != 0 {
      return;
    }

    let mut dirs = [
      (Pos::new(1, 0, 0), 1),  // East, so place facing west.
      (Pos::new(-1, 0, 0), 3), // West, so place facing east.
      (Pos::new(0, 0, 1), 2),  // South, so place facing north.
      (Pos::new(0, 0, -1), 0), // North, so place facing south.
    ];
    rng.shuffle(&mut dirs);

    for (dir, data) in dirs {
      if world.get(pos + dir) == block![air] {
        // Place fully grown.
        world.set(pos + dir, self.cocoa.with_data(data | 8));
        return;
      }
    }
  }
}
