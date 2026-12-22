use rgen_base::{BlockFilter, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng, placer::wood_clearance::any_wood_adjacent};

/// The original tall birch crown with clearance checks before placing blocks.
pub struct BasicBirch {
  pub polypores:     bool,
  pub place_above:   BlockFilter,
  pub avg_per_chunk: f64,
}

impl Placer for BasicBirch {
  fn radius(&self) -> u8 { 3 }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let height = rng.range(8..=9);
    if pos.y <= 1
      || pos.y + height + 2 >= 255
      || !self.place_above.contains(world.get(pos + Pos::new(0, -1, 0)))
      || super::basic::trunk_in_3x3(world, pos, block![log[variant = "birch", axis = "y"]])
      || super::basic::boulder_in_3x3(world, pos)
    {
      return Err(UndoError);
    }
    let log = block![log[variant = "birch", axis = "y"]];
    let leaves = block![leaves[variant = "birch", check_decay = false, decayable = false]];
    let mut crown = Vec::new();
    for y in height - 3..=height - 2 {
      for x in -2_i32..=2 {
        for z in -2_i32..=2 {
          if x.abs() == 2 && z.abs() == 2 && rng.range(0..5) == 0 {
            continue;
          }
          crown.push(pos + Pos::new(x, y, z));
        }
      }
    }
    for y in height - 1..=height {
      for x in -1_i32..=1 {
        for z in -1_i32..=1 {
          if x.abs() == 1 && z.abs() == 1 && (y == height || rng.range(0..5) == 0) {
            continue;
          }
          crown.push(pos + Pos::new(x, y, z));
        }
      }
    }
    for y in 0..height {
      let trunk_pos = pos + Pos::new(0, y, 0);
      if world.get(trunk_pos) != block![air] || any_wood_adjacent(world, trunk_pos) {
        return Err(UndoError);
      }
    }
    let blocked = crown
      .iter()
      .filter(|&&p| {
        let state = world.get(p);
        state != block![air] && state.block_kind() != leaves.block
      })
      .count();
    if blocked * 100 > crown.len() * 15 {
      return Err(UndoError);
    }
    for p in crown {
      if world.get(p) == block![air] {
        world.set(p, leaves);
      }
    }
    for y in 0..height {
      world.set(pos + Pos::new(0, y, 0), log);
    }
    if !self.polypores {
      return Ok(());
    }
    for y in 2..=4 {
      for (x, z, facing) in [(1, 0, "east"), (-1, 0, "west"), (0, 1, "south"), (0, -1, "north")] {
        let p = pos + Pos::new(x, y, z);
        if world.get(p) == block![air] && rng.range(0..9) < 3 {
          let mut shroom = block![rgen:polypore[type = "one"]];
          shroom.set_prop("type", *rng.choose(&["one", "two", "three"]));
          shroom.set_prop("facing", facing);
          world.set(p, shroom);
        }
      }
    }
    Ok(())
  }
}

pub struct NorthernBirch {
  pub place_above:   BlockFilter,
  pub avg_per_chunk: f64,
  pub stunted:       bool,
}

impl Placer for NorthernBirch {
  fn radius(&self) -> u8 { 5 }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    if pos.y <= 1
      || pos.y + 9 >= 256
      || !self.place_above.contains(world.get(pos + Pos::new(0, -1, 0)))
      || super::basic::boulder_in_3x3(world, pos)
    {
      return Err(UndoError);
    }

    let vertical = block![log[variant = "birch", axis = "y"]];
    let height = if self.stunted { rng.range(2..=3) } else { rng.range(1..=3) };
    let mut wood: Vec<_> = (0..height).map(|y| (pos + Pos::new(0, y, 0), vertical)).collect();
    let mut tips = Vec::new();
    if self.stunted {
      tips.push(pos + Pos::new(0, height - 1, 0));
    } else {
      let (x, z) = *rng.choose(&[(1, 1), (1, -1), (-1, 1), (-1, -1)]);
      let junction = pos + Pos::new(0, height, 0);
      for (direction, horizontal) in [
        (Pos::new(x, 0, 0), block![log[variant = "birch", axis = "x"]]),
        (Pos::new(0, 0, z), block![log[variant = "birch", axis = "z"]]),
      ] {
        let mut tip = junction;
        for _ in 0..rng.range(1..=2) {
          tip = tip + direction;
          wood.push((tip, horizontal));
        }
        for _ in 0..rng.range(1..=2) {
          tip = tip + direction + Pos::new(0, 1, 0);
          wood.push((tip, horizontal));
        }
        tips.push(tip);
      }
      let diagonal = junction + Pos::new(-x, 0, -z);
      let rise = rng.range(2..=3);
      for y in 0..rise {
        wood.push((diagonal + Pos::new(0, y, 0), vertical));
      }
      tips.push(diagonal + Pos::new(0, rise - 1, 0));
    }

    if wood.iter().any(|&(p, _)| world.get(p) != block![air] || any_wood_adjacent(world, p)) {
      return Err(UndoError);
    }
    for (p, log) in wood {
      world.set(p, log);
    }
    let leaves = block![leaves[variant = "birch", check_decay = false, decayable = false]];
    for tip in tips {
      for y in 0..=2 {
        for x in -1_i32..=1 {
          for z in -1_i32..=1 {
            let corner = x != 0 && z != 0;
            let arm = (x != 0) != (z != 0);
            let place = match y {
              0 => true,
              1 => !corner || rng.range(0..100) >= 10,
              _ if corner => rng.range(0..100) < 30,
              _ if arm => rng.range(0..100) >= 5,
              _ => true,
            };
            let p = tip + Pos::new(x, y, z);
            if place && world.get(p) == block![air] {
              world.set(p, leaves);
            }
          }
        }
      }
      let top = tip + Pos::new(0, 3, 0);
      if world.get(top) == block![air] {
        world.set(top, leaves);
      }
      let extra = tip + Pos::new(0, 4, 0);
      if rng.range(0..100) < 4 && world.get(extra) == block![air] {
        world.set(extra, leaves);
      }
    }
    Ok(())
  }
}
