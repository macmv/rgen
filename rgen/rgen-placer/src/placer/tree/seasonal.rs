use rgen_base::{BlockFilter, BlockState, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng};

pub enum SeasonalColor {
  Red,
  Orange,
  Yellow,
}

pub struct SeasonalTree {
  pub color:         SeasonalColor,
  pub place_above:   BlockFilter,
  pub avg_per_chunk: f64,
}

const REACH: i32 = 5;
const WIDTH: usize = 11;
const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

impl Placer for SeasonalTree {
  fn radius(&self) -> u8 { REACH as u8 }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, base: Pos) -> Result {
    if base.y < 1
      || base.y + 7 > 255
      || !self.place_above.contains(world.get(base + Pos::new(0, -1, 0)))
    {
      return Err(UndoError);
    }
    let (leaves, litter) = match self.color {
      SeasonalColor::Red => (
        block![rgen:leaves3[variant = "red_seasonal_tree", check_decay = false, decayable = true]],
        block![rgen:red_seasonal_leaf_litter],
      ),
      SeasonalColor::Orange => (
        block![rgen:leaves3[variant = "orange_seasonal_tree", check_decay = false, decayable = true]],
        block![rgen:orange_seasonal_leaf_litter],
      ),
      SeasonalColor::Yellow => (
        block![rgen:leaves3[variant = "yellow_seasonal_tree", check_decay = false, decayable = true]],
        block![rgen:yellow_seasonal_leaf_litter],
      ),
    };
    let (trunk, lower_tip) = trunk_shape(rng);
    let (dx, dz) = *rng.choose(&SIDES);
    let to_world = |p: Pos| base + Pos::new(p.x * dx - p.z * dz, p.y, p.x * dz + p.z * dx);
    let log = block![log[variant = "oak", axis = "y"]];
    if !trunk.iter().all(|&(x, y)| world.get(to_world(Pos::new(x, y, 0))) == block![air]) {
      return Err(UndoError);
    }
    for &(x, y) in trunk {
      world.set(to_world(Pos::new(x, y, 0)), log);
    }

    let &(x, y) = trunk.last().unwrap();
    let (trunk_x, trunk_y) = trunk[trunk.len() - 2];
    let mut crown = Vec::new();
    add_main_crown(&mut crown, rng, Pos::new(x, y, 0));
    // Wrap the second underside plus around the trunk at the same height.
    if trunk_x != x {
      plus(&mut crown, Pos::new(trunk_x, trunk_y, 0));
    }
    if let Some((x, y)) = lower_tip {
      let tip = Pos::new(x, y, 0);
      square(&mut crown, tip, 1, 100, rng);
      square(&mut crown, tip + Pos::new(0, 1, 0), 1, 100, rng);
      plus(&mut crown, tip + Pos::new(0, 2, 0));
      crown.push(tip + Pos::new(0, 3, 0));
    }

    // Keep just the lowest leaf actually placed in each column.
    let mut lowest = [[i32::MAX; WIDTH]; WIDTH];
    for leaf in crown {
      let at = to_world(leaf);
      if world.get(at) == block![air] {
        world.set(at, leaves);
        let column = &mut lowest[(leaf.x + REACH) as usize][(leaf.z + REACH) as usize];
        *column = (*column).min(leaf.y);
      }
    }

    for (x, row) in lowest.into_iter().enumerate() {
      for (z, leaf_y) in row.into_iter().enumerate() {
        if leaf_y != i32::MAX {
          let leaf = to_world(Pos::new(x as i32 - REACH, leaf_y, z as i32 - REACH));
          scatter_leaf_litter(world, rng, leaf, &self.place_above, Some(litter));
        }
      }
    }
    Ok(())
  }
}

fn square(out: &mut Vec<Pos>, center: Pos, radius: i32, corner_chance: i32, rng: &mut Rng) {
  for x in -radius..=radius {
    for z in -radius..=radius {
      if x.abs() != radius || z.abs() != radius || rng.range(0..100) < corner_chance {
        out.push(center + Pos::new(x, 0, z));
      }
    }
  }
}

fn plus(out: &mut Vec<Pos>, center: Pos) {
  out.push(center);
  for (x, z) in SIDES {
    out.push(center + Pos::new(x, 0, z));
  }
}

fn add_main_crown(out: &mut Vec<Pos>, rng: &mut Rng, tip: Pos) {
  let style = rng.range(0..3);
  let bottom_corners = [100, 0, 50][style as usize];
  let upper_corners = [0, 0, 50][style as usize];
  square(out, tip, 2, bottom_corners, rng);
  square(out, tip + Pos::new(0, 1, 0), 2, upper_corners, rng);

  let shoulder = tip + Pos::new(0, 2, 0);
  square(out, shoulder, 1, 100, rng);
  for (x, z) in SIDES {
    if style != 1 || rng.range(0..4) == 0 {
      out.push(shoulder + Pos::new(2 * x, 0, 2 * z));
      if style == 2 && rng.range(0..2) == 0 {
        let side = *rng.choose(&[-1, 1]);
        out.push(shoulder + Pos::new(2 * x - side * z, 0, 2 * z + side * x));
      }
    }
  }

  let top = tip + Pos::new(0, 3, 0);
  plus(out, top);
  if style == 2 {
    for x in [-1, 1] {
      for z in [-1, 1] {
        if rng.range(0..5) == 0 {
          out.push(top + Pos::new(x, 0, z));
        }
      }
    }
  }
  plus(out, tip + Pos::new(0, -1, 0));
}

pub(super) fn scatter_leaf_litter(
  world: &mut PartialWorld,
  rng: &mut Rng,
  leaf: Pos,
  ground_filter: &BlockFilter,
  seasonal: Option<BlockState>,
) {
  scatter_litter(world, rng, leaf, ground_filter, |rng| {
    seasonal.filter(|_| rng.range(0..4) != 0).unwrap_or(block![rgen:oak_leaf_litter])
  });
}

pub(super) fn scatter_needles(
  world: &mut PartialWorld,
  rng: &mut Rng,
  base: Pos,
  ground_filter: &BlockFilter,
  canopy: [[Option<i32>; 7]; 7],
  needles: BlockState,
) {
  for (x, row) in canopy.into_iter().enumerate() {
    for (z, y) in row.into_iter().enumerate() {
      if let Some(y) = y {
        let leaf = base + Pos::new(x as i32 - 3, y, z as i32 - 3);
        scatter_litter(world, rng, leaf, ground_filter, |_| needles);
      }
    }
  }
}

fn scatter_litter(
  world: &mut PartialWorld,
  rng: &mut Rng,
  leaf: Pos,
  ground_filter: &BlockFilter,
  choose_litter: impl FnOnce(&mut Rng) -> BlockState,
) {
  if rng.range(0..4) == 0 {
    return;
  }
  let max_drop = rng.range(12..=15);
  for drop in 1..=max_drop {
    let ground = leaf + Pos::new(0, -drop - 1, 0);
    if ground.y < 0 {
      break;
    }
    let support = world.get(ground);
    if support == block![air] {
      continue;
    }
    let at = ground + Pos::new(0, 1, 0);
    if ground_filter.contains(support) && world.get(at) == block![air] {
      let litter = choose_litter(rng);
      // The low two metadata bits are direction. The upper two are amount.
      world.set(at, litter.with_data(rng.range(0..16) as u8));
    }
    break;
  }
}

type TrunkShape = (&'static [(i32, i32)], Option<(i32, i32)>);

fn trunk_shape(rng: &mut Rng) -> TrunkShape {
  match rng.range(0..4) {
    0 => (&[(0, 0), (0, 1), (1, 2), (1, 3), (2, 4)], None),
    1 => (&[(0, 0), (0, 1), (1, 2), (1, 3)], None),
    2 => (&[(0, 0), (0, 1), (-1, 2), (1, 2), (1, 3), (2, 4)], Some((-1, 2))),
    _ => (&[(0, 0), (0, 1), (0, 2), (0, 3)], None),
  }
}

pub struct BurnedSeasonalTree {
  pub place_above:   BlockFilter,
  pub avg_per_chunk: f64,
}

impl Placer for BurnedSeasonalTree {
  fn radius(&self) -> u8 { 2 }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, base: Pos) -> Result {
    if !(1..=251).contains(&base.y)
      || !self.place_above.contains(world.get(base + Pos::new(0, -1, 0)))
    {
      return Err(UndoError);
    }
    let (trunk, _) = trunk_shape(rng);
    let (dx, dz) = *rng.choose(&SIDES);
    let positions = trunk.iter().map(|&(x, y)| base + Pos::new(x * dx, y, x * dz));
    if !positions.clone().all(|at| world.get(at) == block![air]) {
      return Err(UndoError);
    }
    for at in positions {
      world.set(at, block![rgen:log2[variant = "burned_tree", axis = "y"]]);
    }
    Ok(())
  }
}
