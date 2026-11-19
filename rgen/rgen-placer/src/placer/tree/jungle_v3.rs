use rgen_base::{BlockFilter, BlockState, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng};

const LOWER_BRANCH_Y: i32 = 9;
const UPPER_SPLIT_Y: i32 = LOWER_BRANCH_Y + 5;
const UPPER_BRANCH_LENGTH: i32 = 3;
const UPPER_STEM_HEIGHT: i32 = 4;

pub struct JungleTreeV3 {
  pub ground: BlockFilter,
}

impl Placer for JungleTreeV3 {
  fn radius(&self) -> u8 { 6 }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let highest_tip = UPPER_STEM_HEIGHT.max(UPPER_BRANCH_LENGTH);
    if pos.y < 2 || pos.y + UPPER_SPLIT_Y + highest_tip + 2 > 255 {
      return Err(UndoError);
    }

    let up = Pos::new(0, 1, 0);
    let log = block![log[variant = "jungle", axis = "y"]];
    let mut logs = Vec::new();
    for x in 0..=1 {
      for z in 0..=1 {
        let base = pos + Pos::new(x, 0, z);
        if !self.ground.contains(world.get(base - up * 2)) {
          return Err(UndoError);
        }
        let support = world.get(base - up);
        if support == BlockState::AIR {
          logs.push((base - up, log));
        } else if !self.ground.contains(support) {
          return Err(UndoError);
        }
        for y in 0..=UPPER_SPLIT_Y {
          logs.push((base + up * y, log));
        }
      }
    }

    // The anchor is the northwest corner of the 2×2 trunk. Each branch
    // starts from the trunk edge on the side it grows toward.
    let mut arms = [
      (Pos::new(0, 0, 0), Pos::new(-1, 0, 0)),
      (Pos::new(1, 0, 1), Pos::new(1, 0, 0)),
      (Pos::new(1, 0, 0), Pos::new(0, 0, -1)),
      (Pos::new(0, 0, 1), Pos::new(0, 0, 1)),
    ];
    for i in (1..arms.len()).rev() {
      arms.swap(i, rng.range(0..=i as i32) as usize);
    }

    let lower_count = match rng.range(0..8) {
      0 => 1,
      1 => 3,
      _ => 2,
    };
    let mut crowns = Vec::new();
    for &(edge, forward) in &arms[..lower_count] {
      let first = pos + edge + up * LOWER_BRANCH_Y + forward;
      let tip = first + forward + up;
      logs.extend([(first, log), (tip, log)]);
      crowns.push((tip, forward));
    }

    // Add a second, lower arm on each side of the trunk. Starting from the
    // other trunk column keeps these diagonal arms separate from the normal
    // lower arms when they happen to point in the same direction.
    for &(edge, forward) in &arms {
      let alternate_edge = if forward.x != 0 {
        Pos::new(edge.x, 0, 1 - edge.z)
      } else {
        Pos::new(1 - edge.x, 0, edge.z)
      };
      let start = pos + alternate_edge + up * (LOWER_BRANCH_Y - 1);
      let first = start + forward + up;
      let tip = first + forward + up;
      logs.extend([(first, log), (tip, log)]);
      crowns.push((tip, forward));
    }

    let mut upper_tips = Vec::with_capacity(5);
    for (edge, forward) in arms {
      let column = rng.range(0..2);
      let edge = if forward.x != 0 {
        Pos::new(edge.x, 0, column)
      } else {
        Pos::new(column, 0, edge.z)
      };
      let start = pos + edge + up * UPPER_SPLIT_Y;
      for step in 1..=UPPER_BRANCH_LENGTH {
        let corner = start + forward * step + up * (step - 1);
        logs.extend([(corner, log), (corner + up, log)]);
      }
      upper_tips.push(start + (forward + up) * UPPER_BRANCH_LENGTH);
    }
    for y in 1..=UPPER_STEM_HEIGHT {
      logs.push((pos + up * (UPPER_SPLIT_Y + y), log));
    }
    upper_tips.push(pos + up * (UPPER_SPLIT_Y + UPPER_STEM_HEIGHT));

    if logs.iter().any(|&(p, _)| world.get(p) != BlockState::AIR) {
      return Err(UndoError);
    }
    for (p, state) in logs {
      world.set(p, state);
    }
    for (tip, forward) in crowns {
      place_lower_crown(world, rng, tip, forward);
    }
    place_upper_crowns(world, rng, &upper_tips);
    Ok(())
  }
}

fn place_upper_crowns(world: &mut PartialWorld, rng: &mut Rng, tips: &[Pos]) {
  let leaves = block![leaves[variant = "jungle", check_decay = false, decayable = false]];
  let mut edges = Vec::new();
  for &tip in tips {
    for x in -1..=1 {
      for z in -1..=1 {
        let pos = tip + Pos::new(x, 0, z);
        if world.get(pos) == BlockState::AIR {
          world.set(pos, leaves);
        }
      }
    }
    for (outward, along) in [
      (Pos::new(-2, 0, 0), Pos::new(0, 0, 1)),
      (Pos::new(2, 0, 0), Pos::new(0, 0, 1)),
      (Pos::new(0, 0, -2), Pos::new(1, 0, 0)),
      (Pos::new(0, 0, 2), Pos::new(1, 0, 0)),
    ] {
      edges.push([-1, 0, 1].map(|offset| {
        let pos = tip + outward + along * offset;
        if world.get(pos) != BlockState::AIR {
          return None;
        }
        world.set(pos, leaves);
        Some(pos)
      }));
    }
  }

  for &tip in tips {
    for x in -2_i32..=2 {
      for z in -2_i32..=2 {
        if (x.abs() == 2 && z != 0) || (z.abs() == 2 && x != 0) {
          continue;
        }
        let pos = tip + Pos::new(x, 1, z);
        if world.get(pos) == BlockState::AIR {
          world.set(pos, leaves);
        }
      }
    }
    for (x, z) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
      let pos = tip + Pos::new(x, 2, z);
      if world.get(pos) == BlockState::AIR {
        world.set(pos, leaves);
      }
    }
  }

  // Build the crown layers before hanging leaves down from the lower rims.
  for edge in edges {
    let mut lengths = [rng.range(1..=2), rng.range(1..=2), rng.range(1..=2)];
    match lengths.iter().filter(|&&length| length == 2).count() {
      0 => lengths[rng.range(0..3) as usize] = 2,
      2 => {
        let among_twos = rng.range(0..2) as usize;
        if let Some(length) = lengths.iter_mut().filter(|length| **length == 2).nth(among_twos) {
          *length = 3;
        }
      }
      3 => lengths[1] = 1,
      _ => {}
    }
    for (pos, length) in edge.into_iter().zip(lengths) {
      let Some(pos) = pos else { continue };
      for depth in 1..=length {
        let below = pos + Pos::new(0, -depth, 0);
        if world.get(below) != BlockState::AIR {
          break;
        }
        world.set(below, leaves);
      }
    }
  }
}

fn place_lower_crown(world: &mut PartialWorld, rng: &mut Rng, tip: Pos, forward: Pos) {
  let up = Pos::new(0, 1, 0);
  let side = Pos::new(-forward.z, 0, forward.x);
  let leaves = block![leaves[variant = "jungle", check_decay = false, decayable = false]];
  let mut place = |pos| {
    if world.get(pos) == BlockState::AIR {
      world.set(pos, leaves);
    }
  };

  // From front to back, the fifth row nearest the trunk is empty.
  for (row, half_width) in [(2, 0), (1, 1), (0, 2), (-1, 1)] {
    for lateral in -half_width..=half_width {
      place(tip + forward * row + side * lateral);
    }
  }
  let center = tip + up;
  for offset in [Pos::new(0, 0, 0), forward, forward * -1, side, side * -1] {
    place(center + offset);
  }
  for lateral in [-1, 1] {
    if rng.range(0..2) == 0 {
      place(center - forward + side * lateral);
    }
  }
  place(center + up);
}
