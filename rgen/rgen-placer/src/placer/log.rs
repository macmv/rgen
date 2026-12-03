use rgen_base::{BlockFilter, BlockState, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng};

/// Places a mossy tree stump and a fallen log, optionally with mushrooms.
pub struct LogAndStump {
  pub log:            BlockState,
  pub moss_log:       BlockState,
  pub ground:         BlockState,
  pub plants:         BlockFilter,
  pub avg_per_chunk:  f64,
  pub chance_of_moss: i32,
  pub is_shrooms:     bool,
  pub shroom:         BlockState,
}

impl Default for LogAndStump {
  fn default() -> Self {
    Self {
      log:            block![log[variant = "oak"]],
      moss_log:       block![rgen:covered_oak_log[axis = "y"]],
      ground:         block![grass],
      plants:         block![red_flower].into(),
      avg_per_chunk:  0.5,
      chance_of_moss: 8,
      is_shrooms:     true,
      shroom:         block![rgen:polypore],
    }
  }
}

impl Placer for LogAndStump {
  fn radius(&self) -> u8 { 9 }

  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    // Ensure a 3x3 area is free for the stump
    for dx in -1..=1 {
      for dz in -1..=1 {
        if world.get(pos + Pos::new(dx, 0, dz)) != block![air] {
          return Err(UndoError);
        }
      }
    }

    // Ensure the stump sits on the correct ground type
    let below = pos + Pos::new(0, -1, 0);
    if world.get(below) != self.ground {
      return Err(UndoError);
    }

    if self.place_stump(world, rng, pos) {
      self.place_log(world, rng, pos);
    }

    Ok(())
  }
}

impl LogAndStump {
  fn place_stump(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> bool {
    // Check for air in a 3x3 area
    for dx in -1..=1 {
      for dz in -1..=1 {
        if world.get(pos + Pos::new(dx, 0, dz)) != block![air] {
          return false;
        }
      }
    }

    world.set(pos, self.moss_log);

    if self.is_shrooms {
      for dx in -1..=1 {
        for dz in -1..=1 {
          let offset = Pos::new(dx, 0, dz);
          let target_pos = pos + offset;

          if world.get(target_pos) != block![air] {
            continue;
          }

          if rng.range(0..9) < 3 {
            // Avoid corners and center
            if (dx == 0 && dz == 0) || dx.abs() == dz.abs() {
              continue;
            }

            let mut data = rng.range(0..3) as u8;

            // Encode orientation
            data |= match (dx, dz) {
              (1, 0) => 0b1000,
              (-1, 0) => 0b1100,
              (0, 1) => 0b0100,
              (0, -1) => 0b0000,
              _ => continue,
            };

            world.set(target_pos, self.shroom.with_data(data));
          }
        }
      }
    }

    true
  }

  fn place_log(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> bool {
    let mut directions = [((-1, 0), "x"), ((1, 0), "x"), ((0, -1), "z"), ((0, 1), "z")];
    rng.shuffle(&mut directions);

    for &((dx, dz), direction_name) in &directions {
      // You can now use `direction_name` in debug output or for
      // orientation-based logic
      let length = rng.range(4..=6);
      let start = pos + Pos::new(dx * 2, -1, dz * 2);
      let end = pos + Pos::new(dx * length, -1, dz * length);

      // Ensure both ends are not air or water
      let valid_ground = |p: Pos| {
        let block = world.get(p);
        block != block![air] && block != block![water]
      };
      if !valid_ground(start) || !valid_ground(end) {
        continue;
      }

      // Make sure log path is clear
      let mut path_clear = true;
      for i in 1..=length {
        let path_pos = pos + Pos::new(i * dx, 0, i * dz);
        if world.get(path_pos) != block![air] {
          path_clear = false;
          break;
        }
      }

      if !path_clear {
        continue;
      }

      // Place the log
      for i in 2..=length {
        let log_pos = pos + Pos::new(i * dx, 0, i * dz);
        let is_mossy = self.chance_of_moss < rng.range(0..=10);
        //let mut base_block =
        if is_mossy {
          let mut base_block = self.moss_log;
          base_block.set_prop("axis", direction_name);
          world.set(log_pos, base_block);
          //println!("dir: {direction_name} on mossy");
        } else {
          let mut base_block = self.log;
          base_block.set_prop("axis", direction_name);
          world.set(log_pos, base_block);
          //println!("dir: {direction_name} on loggy");
        };
      }

      return true;
    }

    false
  }
}

pub struct FallenLog {
  pub log: BlockState,
  pub covered: Option<BlockState>,
  pub ground: BlockFilter,
  pub avg_per_chunk: f64,
}

impl Placer for FallenLog {
  fn radius(&self) -> u8 { 5 }

  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let (dx, dz, axis, sides) = if rng.range(0..2) == 0 {
      (1, 0, "x", [(0, -1, "north"), (0, 1, "south")])
    } else {
      (0, 1, "z", [(-1, 0, "west"), (1, 0, "east")])
    };
    let length = rng.range(3..=5);
    let positions = (0..length).map(|i| pos + Pos::new(dx * i, 0, dz * i));
    if !positions.clone().all(|at| {
      world.get(at) == block![air]
        && self.ground.contains(world.get(at + Pos::new(0, -1, 0)))
    }) {
      return Err(UndoError);
    }

    let mut normal = self.log;
    normal.set_prop("axis", axis);
    let covered = self.covered.map(|mut log| {
      log.set_prop("axis", axis);
      log
    });
    let start = rng.range(0..length);
    let attachment = (0..length).find_map(|i| {
      let offset = (start + i) % length;
      let at = pos + Pos::new(dx * offset, 0, dz * offset);
      let mut sides = sides;
      rng.shuffle(&mut sides);
      sides.into_iter().find_map(|(x, z, facing)| {
        let target = at + Pos::new(x, 0, z);
        (world.get(target) == block![air]).then_some((offset, target, facing))
      })
    });
    let Some((fungus_index, target, facing)) = attachment else {
      return Err(UndoError);
    };

    for (i, at) in positions.enumerate() {
      let log = if i as i32 == fungus_index || rng.range(0..3) == 0 {
        covered.unwrap_or(normal)
      } else {
        normal
      };
      world.set(at, log);
    }
    let mut polypore = block![rgen:polypore[type = "one"]];
    polypore.set_prop("facing", facing);
    world.set(target, polypore);
    Ok(())
  }
}

pub struct DeadSnag {
  pub ground: BlockFilter,
  pub avg_per_chunk: f64,
}

impl Placer for DeadSnag {
  fn radius(&self) -> u8 { 0 }

  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let height = rng.range(3..=6);
    if pos.y < 1
      || pos.y + height > 256
      || !self.ground.contains(world.get(pos + Pos::new(0, -1, 0)))
      || (0..height).any(|y| world.get(pos + Pos::new(0, y, 0)) != block![air])
    {
      return Err(UndoError);
    }
    for y in 0..height {
      world.set(pos + Pos::new(0, y, 0), block![rgen:log2[variant = "dead", axis = "y"]]);
    }
    Ok(())
  }
}

/// A two-block stump with a covered top log.
pub struct TallStump {
  pub place_above:   BlockFilter,
  pub log:           BlockState,
  pub covered_log:   BlockState,
  pub avg_per_chunk: f64,
}

impl Placer for TallStump {
  fn radius(&self) -> u8 { 1 }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, _rng: &mut Rng, pos: Pos) -> Result {
    let below = pos + Pos::new(0, -1, 0);
    let above = pos + Pos::new(0, 1, 0);
    if pos.y <= 1
      || pos.y + 1 >= 255
      || !self.place_above.contains(world.get(below))
      || world.get(pos) != block![air]
      || world.get(above) != block![air]
      || any_wood_adjacent(world, pos)
      || any_wood_adjacent(world, above)
    {
      return Err(UndoError);
    }

    world.set(pos, self.log);
    world.set(above, self.covered_log);
    Ok(())
  }
}

fn any_wood_adjacent(world: &PartialWorld, pos: Pos) -> bool {
  [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().any(|(x, z)| {
    is_wood(world, pos + Pos::new(x, 0, z))
  })
}

fn is_wood(world: &PartialWorld, pos: Pos) -> bool {
  let logs = [
    block![log], block![log2], block![rgen:log], block![rgen:log2],
    block![rgen:covered_oak_log], block![rgen:covered_spruce_log],
    block![rgen:covered_birch_log], block![rgen:covered_jungle_log],
    block![rgen:covered_acacia_log], block![rgen:covered_dark_oak_log],
    block![rgen:covered_fir_log], block![rgen:covered_palm_log],
    block![rgen:covered_cherry_log], block![rgen:covered_cedar_log],
    block![rgen:covered_dead_log],
  ];
  let neighbor = world.get(pos);
  logs.iter().any(|log| log.block == neighbor.block_kind())
}

pub enum DriftwoodSpecies {
  Fir,
  Spruce,
  Oak,
}

pub struct BetterDriftwood {
  pub species: DriftwoodSpecies,
  pub allow_polypores: bool,
  pub allow_cover: bool,
  pub ground: BlockFilter,
  pub avg_per_chunk: f64,
}

impl Placer for BetterDriftwood {
  fn radius(&self) -> u8 { 9 }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    if !(1..255).contains(&pos.y) || !self.ground.contains(world.get(pos + Pos::new(0, -1, 0))) {
      return Err(UndoError);
    }

    let (lengths, mut log, mut covered) = match self.species {
      DriftwoodSpecies::Fir => (7..=9, block![rgen:log[variant = "fir"]], block![rgen:covered_fir_log]),
      DriftwoodSpecies::Spruce => (5..=7, block![log[variant = "spruce"]], block![rgen:covered_spruce_log]),
      DriftwoodSpecies::Oak => (4..=5, block![log[variant = "oak"]], block![rgen:covered_oak_log]),
    };
    let mut directions = [(1, 0), (0, 1), (0, -1), (-1, 0)];
    rng.shuffle(&mut directions);
    let clear = |world: &PartialWorld, at| {
      world.get(at) == block![air]
        && !any_wood_adjacent(world, at)
        && !is_wood(world, at + Pos::new(0, 1, 0))
    };
    if !clear(world, pos) {
      return Err(UndoError);
    }

    for (dx, dz) in directions.into_iter().take(2) {
      let at = |i| pos + Pos::new(dx * i, 0, dz * i);
      let endpoints: Vec<_> = lengths.clone().filter(|&length| {
        self.ground.contains(world.get(at(length - 1) + Pos::new(0, -1, 0)))
      }).collect();
      if endpoints.is_empty() {
        continue;
      }
      let length = *rng.choose(&endpoints);
      if !(1..length).all(|i| clear(world, at(i))) {
        continue;
      }

      let axis = if dx == 0 { "z" } else { "x" };
      log.set_prop("axis", axis);
      covered.set_prop("axis", axis);
      let cover = if self.allow_cover && rng.range(0..100) < 85 {
        let count = if length <= 5 { 3 } else { rng.range(4..=6).min(length) };
        let start = rng.range(0..=length - count);
        start..start + count
      } else {
        0..0
      };
      for i in 0..length {
        world.set(at(i), if cover.contains(&i) { covered } else { log });
      }
      if self.allow_polypores {
        let sides = if dx == 0 { [(-1, 0, "west"), (1, 0, "east")] }
          else { [(0, -1, "north"), (0, 1, "south")] };
        let mut spots: Vec<_> = (0..length).flat_map(|i| {
          sides.map(|(sx, sz, facing)| (at(i) + Pos::new(sx, 0, sz), facing))
        }).filter(|&(point, _)| world.get(point) == block![air]).collect();
        rng.shuffle(&mut spots);
        for (point, facing) in spots.into_iter().take((length / 3) as usize) {
          let mut polypore = block![rgen:polypore[type = "one"]];
          polypore.set_prop("facing", facing);
          world.set(point, polypore);
        }
      }
      return Ok(());
    }
    Err(UndoError)
  }
}
