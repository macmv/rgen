use std::ops::RangeInclusive;

use rgen_base::{BlockFilter, BlockState, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng, placer::wood_clearance::any_wood_adjacent};

pub struct BasicTree {
  pub place_above:   BlockFilter,
  pub trunk:         BlockState,
  pub leaves:        BlockState,
  pub avg_per_chunk: f64,
  /// Number of log blocks, excluding the leaf above the trunk. Minimum three.
  pub trunk_height:  RangeInclusive<i32>,
}

impl Default for BasicTree {
  fn default() -> Self {
    BasicTree {
      place_above:   block![grass].into(),
      trunk:         block![log[variant = "oak"]],
      leaves:        block![leaves[variant = "oak"]],
      avg_per_chunk: 0.8,
      trunk_height:  6..=9,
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

pub struct BasicJungleTree {
  pub place_above:   BlockFilter,
  pub avg_per_chunk: f64,
  pub water_only: bool,
  pub extra_vines: bool,
  pub canopy_vines: bool,
}

impl BasicJungleTree {
  pub fn above_ground_height(self, min_ground_y: i32) -> impl Placer {
    RaisedJungleTree { tree: self, min_ground_y }
  }
}

struct RaisedJungleTree {
  tree: BasicJungleTree,
  min_ground_y: i32,
}

impl Placer for RaisedJungleTree {
  fn radius(&self) -> u8 { self.tree.radius() }
  fn avg_per_chunk(&self) -> f64 { self.tree.avg_per_chunk() }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    if pos.y - 1 < self.min_ground_y { return Err(UndoError); }
    self.tree.place(world, rng, pos)
  }
}

impl Placer for BasicJungleTree {
  fn radius(&self) -> u8 { if self.canopy_vines { 3 } else { 2 } }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let up = Pos::new(0, 1, 0);
    let mut depth = 0;
    if self.water_only {
      if !self.place_above.contains(world.get(pos - up)) {
        return Err(UndoError);
      }
      while depth < 4 && world.get(pos + up * depth).block_kind() == block![water].block {
        depth += 1;
      }
      if !(1..=3).contains(&depth) {
        return Err(UndoError);
      }
    }

    let base = pos;
    let pos = base + up * depth;
    let height = rng.range(7..=11);
    if pos.y <= 1
      || pos.y + height + 1 >= 255
      || (0..height).any(|y| world.get(pos + Pos::new(0, y, 0)) != block![air])
    {
      return Err(UndoError);
    }
    let cocoa_base = pos + Pos::new(0, height - 4, 0);
    let mut crown = Vec::new();
    let trunk = block![log[variant = "jungle", axis = "y"]];
    let leaves = block![leaves[variant = "jungle", check_decay = false, decayable = false]];
    BasicTree {
      place_above: if self.water_only { block![water].into() } else { self.place_above.clone() },
      trunk,
      leaves,
      avg_per_chunk: self.avg_per_chunk,
      trunk_height: height..=height,
    }
    .place_tree(world, rng, pos, |leaf| crown.push(leaf))?;
    for y in 0..depth {
      world.set(base + up * y, trunk);
    }

    let mut sides = [
      (Pos::new(1, 0, 0), "west"),
      (Pos::new(-1, 0, 0), "east"),
      (Pos::new(0, 0, 1), "north"),
      (Pos::new(0, 0, -1), "south"),
    ];
    rng.shuffle(&mut sides);
    if rng.range(0..10) == 0 {
      for &(offset, facing) in &sides {
        let target = cocoa_base + offset;
        if world.get(target) == block![air] {
          let mut cocoa = block![cocoa[age = 0, facing = "north"]];
          cocoa.set_prop("age", rng.range(0..=2));
          cocoa.set_prop("facing", facing);
          world.set(target, cocoa);
          break;
        }
      }
    }
    let face_count = if self.extra_vines { 4 } else { rng.range(1..=3) as usize };
    for &(offset, attachment) in sides.iter().take(face_count) {
      let length = if self.extra_vines { 6 } else { rng.range(3..=5) }.min(height - 3);
      let start = rng.range(1..=height - 2 - length);
      let mut vine =
        block![vine[east = false, west = false, north = false, south = false, up = false]];
      vine.set_prop(attachment, true);
      for y in start..start + length {
        let target = pos + offset + Pos::new(0, y, 0);
        if world.get(target) == block![air] {
          world.set(target, vine);
        }
      }
    }
    if self.canopy_vines {
      for leaf in crown.iter().copied().filter(|p| p.y < pos.y + height - 1) {
        if world.get(leaf) != leaves { continue; }
        for &(offset, attachment) in &sides {
          let mut target = leaf + offset;
          if world.get(target) != block![air] || rng.range(0..5) != 0 { continue; }
          let mut vine = block![vine[east = false, west = false, north = false, south = false, up = false]];
          vine.set_prop(attachment, true);
          for _ in 0..rng.range(2..=5) {
            if target.y < pos.y || world.get(target) != block![air] { break; }
            world.set(target, vine);
            target = target - up;
          }
        }
      }
    }
    if self.extra_vines {
      hang_jungle_vines(world, rng, &crown, leaves);
    }
    Ok(())
  }
}

pub(super) fn hang_jungle_vines(
  world: &mut PartialWorld,
  rng: &mut Rng,
  crown: &[Pos],
  leaves: BlockState,
) {
  let down = Pos::new(0, -1, 0);
  let vine = block![rgen:hanging_vines[type = "bottom", flower = "none"]];
  for &leaf in crown {
    if world.get(leaf) != leaves || world.get(leaf + down) != block![air] || rng.range(0..4) != 0 {
      continue;
    }
    for length in 1..=rng.range(2..=5) {
      let target = leaf + down * length;
      if target.y < 0 || world.get(target) != block![air] {
        break;
      }
      world.set(target, vine);
    }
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
    &self,
    world: &mut PartialWorld,
    rng: &mut Rng,
    pos: Pos,
    mut on_leaf: impl FnMut(Pos),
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
    if self.trunk == block![log[variant = "oak", axis = "y"]]
      && (trunk_in_3x3(world, pos, self.trunk) || boulder_in_3x3(world, pos))
    {
      return Err(UndoError);
    }
    if (0..=height).any(|y| any_wood_adjacent(world, pos + Pos::new(0, y, 0))) {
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

/// Two or three basic oaks placed together on nearby terrain columns.
pub struct OakGrove(pub BasicTree);

impl Placer for OakGrove {
  fn radius(&self) -> u8 { 8 }
  fn avg_per_chunk(&self) -> f64 { self.0.avg_per_chunk() }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let count = rng.range(2..=3);
    let mut directions = [(5, 0), (-5, 0), (0, 5), (0, -5)];
    rng.shuffle(&mut directions);
    self.0.place(world, rng, pos)?;
    let mut placed = 1;
    for (x, z) in directions {
      let column = pos + Pos::new(x, 0, z);
      let Some(y) = world
        .surfaces(column)
        .iter()
        .map(|&y| i32::from(y) + 1)
        .filter(|&y| (y - pos.y).abs() <= 3)
        .min_by_key(|&y| (y - pos.y).abs())
      else {
        continue;
      };
      if self.0.place(world, rng, column.with_y(y)).is_ok() {
        placed += 1;
        if placed == count {
          return Ok(());
        }
      }
    }
    Err(UndoError)
  }
}

/// A basic tree with a bracket fungus on an exposed trunk face.
pub struct TreeWithPolypore(pub BasicTree);

impl Placer for TreeWithPolypore {
  fn radius(&self) -> u8 { self.0.radius() }
  fn avg_per_chunk(&self) -> f64 { self.0.avg_per_chunk() }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    self.0.place(world, rng, pos)?;
    let mut sides = [(1, 0, "east"), (-1, 0, "west"), (0, 1, "south"), (0, -1, "north")];
    rng.shuffle(&mut sides);
    for y in [1, 0, 2] {
      for (x, z, facing) in sides {
        let at = pos + Pos::new(x, y, z);
        if world.get(at) == block![air] {
          let mut polypore = block![rgen:polypore[type = "one"]];
          polypore.set_prop("facing", facing);
          world.set(at, polypore);
          return Ok(());
        }
      }
    }
    Ok(())
  }
}

pub(super) fn trunk_in_3x3(world: &PartialWorld, pos: Pos, trunk: BlockState) -> bool {
  for x in -1..=1 {
    for z in -1..=1 {
      for y in -2..=8 {
        if world.get(pos + Pos::new(x, y, z)) == trunk {
          return true;
        }
      }
    }
  }
  false
}

pub(super) fn boulder_in_3x3(world: &PartialWorld, pos: Pos) -> bool {
  for x in -1..=1 {
    for z in -1..=1 {
      for y in -1..=2 {
        let block = world.get(pos + Pos::new(x, y, z)).block_kind();
        if block == block![mossy_cobblestone].block
          || block == block![rgen:mossy_cobblestone_rgen].block
          || block == block![rgen:mossy_stone].block
          || block == block![stone_slab].block
          || block == block![stone_stairs].block
        {
          return true;
        }
      }
    }
  }
  false
}

pub struct SwampOak {
  pub ground: BlockFilter,
  pub avg_per_chunk: f64,
  pub vine_density: i32,
}

impl Placer for SwampOak {
  fn radius(&self) -> u8 { 3 }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let trunk = block![log[variant = "oak", axis = "y"]];
    let leaves = block![leaves[variant = "oak", check_decay = false, decayable = true]];
    let height = rng.range(5..=8);
    let up = Pos::new(0, 1, 0);
    if pos.y <= 1 || pos.y + height + 1 >= 255
      || (0..height).any(|y| world.get(pos + up * y) != block![air]) {
      return Err(UndoError);
    }
    let mut crown = Vec::new();
    BasicTree {
      place_above: self.ground.clone(), trunk, leaves, avg_per_chunk: self.avg_per_chunk,
      trunk_height: height..=height,
    }.place_tree(world, rng, pos, |p| crown.push(p))?;

    for (direction, attachment) in [
      (Pos::new(1, 0, 0), "west"), (Pos::new(-1, 0, 0), "east"),
      (Pos::new(0, 0, 1), "north"), (Pos::new(0, 0, -1), "south"),
    ] {
      let mut vine = block![vine[east = false, west = false, north = false, south = false, up = false]];
      vine.set_prop(attachment, true);
      for _ in 0..self.vine_density {
        let bottom = rng.range(0..height - 2);
        for y in bottom..(bottom + rng.range(2..=4)).min(height) {
          let target = pos + up * y + direction;
          if world.get(target) == block![air] { world.set(target, vine); }
        }
      }

    }

    for leaf in crown {
      let mut target = leaf - up;
      if world.get(leaf) != leaves || world.get(target) != block![air]
        || rng.range(0..12) >= self.vine_density {
        continue;
      }
      for _ in 0..rng.range(2..=4) {
        if target.y < pos.y || world.get(target) != block![air] { break; }
        world.set(target, block![rgen:hanging_vines[type = "bottom", flower = "none"]]);
        target = target - up;
      }
    }
    Ok(())
  }
}
