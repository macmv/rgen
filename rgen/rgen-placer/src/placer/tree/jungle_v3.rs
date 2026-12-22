use rgen_base::{BlockFilter, BlockInfo, BlockState, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng};

const LOWER_BRANCH_Y: i32 = 9;
const UPPER_SPLIT_Y: i32 = LOWER_BRANCH_Y + 5;
const UPPER_BRANCH_LENGTH: i32 = 3;
const UPPER_STEM_HEIGHT: i32 = 4;

pub struct JungleTreeV3 {
  pub ground:            BlockFilter,
  pub avg_per_chunk:     f64,
  pub epiphytes:         Vec<(BlockState, i32)>,
  pub lean_toward_water: bool,
  pub thicket:           bool,
  pub extra_vines:       bool,
}

impl Placer for JungleTreeV3 {
  fn radius(&self) -> u8 { 11 }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let trunk_top = if self.thicket { rng.range(10..=13) } else { UPPER_SPLIT_Y };
    let branch_y = if self.thicket { trunk_top - 4 } else { LOWER_BRANCH_Y };
    let crown_clearance =
      if self.thicket { 1 } else { UPPER_STEM_HEIGHT.max(UPPER_BRANCH_LENGTH) + 2 };
    if pos.y < 2 || pos.y + trunk_top + crown_clearance > 255 {
      return Err(UndoError);
    }

    let flower = (rng.range(0..4) == 0).then(|| *rng.choose(&["white", "pink", "red", "orange"]));
    let up = Pos::new(0, 1, 0);
    let log = block![log[variant = "jungle", axis = "y"]];
    let trunk_height = trunk_top + 1;
    let margin = (trunk_height + 4) / 5;
    let mut candidates = Vec::new();
    for start in margin..trunk_height - margin {
      for length in 2..=3 {
        let end = start + length - 1;
        if end < trunk_height - margin && (end < branch_y - 1 || start > branch_y) {
          candidates.push((start, end));
        }
      }
    }
    let mut notches = Vec::new();
    if !candidates.is_empty() && rng.range(0..10) != 0 {
      let separated = |(a, b), (c, d)| b + 1 < c || d + 1 < a;
      let paired: Vec<_> = candidates
        .iter()
        .copied()
        .filter(|&first| candidates.iter().any(|&second| separated(first, second)))
        .collect();
      let first = *rng.choose(if paired.is_empty() { &candidates } else { &paired });
      let corner = rng.range(0..4);
      notches.push((corner % 2, corner / 2, first));
      candidates.retain(|&second| separated(first, second));
      if !candidates.is_empty() {
        let other = (corner + rng.range(1..4)) % 4;
        notches.push((other % 2, other / 2, *rng.choose(&candidates)));
      }
    }
    let (x_lean, z_lean) =
      if let Some((dx, dz)) = self.lean_toward_water.then(|| nearest_water(world, pos)).flatten() {
        let strength = rng.range(10..=15);
        let reach = dx.abs().max(dz.abs());
        (dx * strength / reach, dz * strength / reach)
      } else {
        (rng.range(-15..=15), rng.range(-15..=15))
      };
    let lean_at = |y: i32| {
      let offset = |percent: i32| (y * percent + 50 * percent.signum()) / 100;
      Pos::new(offset(x_lean), 0, offset(z_lean))
    };
    let lean_pos = |p: Pos| p + lean_at(p.y - pos.y);
    let mut logs = Vec::new();
    for x in 0..=1 {
      for z in 0..=1 {
        let base = pos + Pos::new(x, 0, z);
        let lower_ground = world.get(base - up * 2);
        if !self.ground.contains(lower_ground) {
          return Err(UndoError);
        }
        let support = world.get(base - up);
        let planting_surface = if support == BlockState::AIR { lower_ground } else { support };
        if planting_surface.block_kind() == block![sand].block {
          return Err(UndoError);
        }
        if support == BlockState::AIR {
          logs.push((base - up, log));
        } else if !self.ground.contains(support) {
          return Err(UndoError);
        }
        for y in 0..=trunk_top {
          if !notches
            .iter()
            .any(|&(nx, nz, (start, end))| nx == x && nz == z && (start..=end).contains(&y))
          {
            logs.push((base + up * y + lean_at(y), log));
          }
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

    let mut crowns = Vec::new();
    let mut upper_tips = Vec::with_capacity(5);
    if self.thicket {
      let branch_count = rng.range(0..=2) as usize;
      for &(edge, forward) in &arms[..branch_count] {
        let branch = pos + edge + up * branch_y;
        let length = rng.range(1..=2);
        for distance in 1..=length {
          logs.push((lean_pos(branch + forward * distance), log));
        }
        crowns.push((branch + forward * length, forward));
      }
    } else {
      let lower_count = match rng.range(0..8) {
        0 => 1,
        1 => 3,
        _ => 2,
      };
      for &(edge, forward) in &arms[..lower_count] {
        let first = pos + edge + up * LOWER_BRANCH_Y + forward;
        let tip = first + forward + up;
        logs.extend([(lean_pos(first), log), (lean_pos(tip), log)]);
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
        logs.extend([(lean_pos(first), log), (lean_pos(tip), log)]);
        crowns.push((tip, forward));
      }

      for (edge, forward) in arms {
        let column = rng.range(0..2);
        let edge =
          if forward.x != 0 { Pos::new(edge.x, 0, column) } else { Pos::new(column, 0, edge.z) };
        let start = pos + edge + up * UPPER_SPLIT_Y;
        for step in 1..=UPPER_BRANCH_LENGTH {
          let corner = start + forward * step + up * (step - 1);
          let lower = lean_pos(corner);
          let higher = lean_pos(corner + up);
          logs.extend([(lower, log), (higher, log)]);
          if lower.x != higher.x || lower.z != higher.z {
            logs.push((lower + up, log));
            if lower.x != higher.x && lower.z != higher.z {
              logs.push((Pos::new(higher.x, higher.y, lower.z), log));
            }
          }
        }
        upper_tips.push(start + (forward + up) * UPPER_BRANCH_LENGTH);
      }
      for y in 1..=UPPER_STEM_HEIGHT {
        let height = UPPER_SPLIT_Y + y;
        let previous = lean_at(height - 1);
        let current = lean_at(height);
        if previous != current {
          logs.push((pos + previous + up * height, log));
          if previous.x != current.x && previous.z != current.z {
            logs.push((pos + Pos::new(current.x, height, previous.z), log));
          }
        }
        logs.push((pos + current + up * height, log));
      }
      let top = UPPER_SPLIT_Y + UPPER_STEM_HEIGHT;
      upper_tips.push(pos + up * top);
    }

    if logs.iter().any(|&(p, _)| world.get(p) != BlockState::AIR) {
      return Err(UndoError);
    }
    for &(p, state) in &logs {
      world.set(p, state);
    }
    let mut lower_logs: Vec<_> = logs.into_iter().map(|(p, _)| p).collect();
    place_roots(world, rng, pos, log, &self.ground, &mut lower_logs);
    for step in 1..=trunk_top {
      let lower = lean_at(step - 1);
      let upper = lean_at(step);
      if lower == upper {
        continue;
      }
      for (height, direction, from, to) in [(step - 1, 1, lower, upper), (step, -1, upper, lower)] {
        let mut exposed_columns = Vec::new();
        for x in 0..=1 {
          for z in 0..=1 {
            let column = from + Pos::new(x, 0, z);
            let relative = column - to;
            let start = pos + up * height + column;
            if (!(0..=1).contains(&relative.x) || !(0..=1).contains(&relative.z))
              && world.get(start) == log
            {
              exposed_columns.push(column);
            }
          }
        }
        if exposed_columns.is_empty() {
          continue;
        }
        let column = *rng.choose(&exposed_columns);
        for length in 1..=rng.range(1..=2) {
          let y = height + direction * length;
          let relative = column - lean_at(y);
          let extension = pos + up * y + column;
          if !(0..=trunk_top).contains(&y)
            || ((0..=1).contains(&relative.x) && (0..=1).contains(&relative.z))
            || world.get(extension) != BlockState::AIR
          {
            break;
          }
          world.set(extension, log);
          lower_logs.push(extension);
        }
      }
    }
    let mut lower_rims = Vec::new();
    for (tip, forward) in crowns {
      place_lower_crown(world, rng, tip, forward, &mut lower_rims, lean_pos);
    }
    let mut vine_anchors = if self.thicket {
      place_thicket_canopy(world, pos, trunk_top, lean_pos)
    } else {
      place_upper_crowns(world, rng, &upper_tips, lean_pos)
    };
    let upper_count = vine_anchors.len() as i32;
    let leaves = block![leaves[variant = "jungle", check_decay = false, decayable = false]];
    for mut anchor in lower_rims {
      for _ in 0..rng.range(0..=2) {
        let below = anchor - up;
        if world.get(below) != BlockState::AIR {
          break;
        }
        world.set(below, leaves);
        anchor = below;
      }
      vine_anchors.push(anchor);
    }

    // Double the old upper-only vine budget and spread it across both crowns.
    let vine_frequency = if self.extra_vines { 2 } else { 4 };
    let anchor_count = vine_anchors.len() as i32;
    for anchor in vine_anchors {
      if rng.range(0..anchor_count * vine_frequency) >= upper_count {
        continue;
      }
      let mut vine = block![rgen:hanging_vines[type = "bottom", flower = "none"]];
      if let Some(color) = flower.filter(|_| rng.range(0..100) < 35) {
        vine.set_prop("flower", color);
      }
      for depth in 1..=rng.range(2..=5) {
        let below = anchor - up * depth;
        if world.get(below) != BlockState::AIR {
          break;
        }
        world.set(below, vine);
      }
    }
    let mut cocoa_supports = Vec::new();
    for (edge, along, outward, attachment) in [
      (Pos::new(0, 0, 0), Pos::new(0, 0, 1), Pos::new(-1, 0, 0), "east"),
      (Pos::new(1, 0, 0), Pos::new(0, 0, 1), Pos::new(1, 0, 0), "west"),
      (Pos::new(0, 0, 0), Pos::new(1, 0, 0), Pos::new(0, 0, -1), "south"),
      (Pos::new(0, 0, 1), Pos::new(1, 0, 0), Pos::new(0, 0, 1), "north"),
    ] {
      let patch_bottom = rng.range(2..=8);
      let patch_top =
        patch_bottom + if self.extra_vines { rng.range(6..=9) } else { rng.range(4..=6) };
      let edge_lane = rng.range(0..=1);
      let mut vine =
        block![vine[east = false, west = false, north = false, south = false, up = false]];
      vine.set_prop(attachment, true);
      for y in 2..=trunk_top {
        for lane in 0..=1 {
          let support = lean_pos(pos + edge + along * lane + up * y);
          let target = support + outward;
          if world.get(support) != log || world.get(target) != BlockState::AIR {
            continue;
          }
          if y >= branch_y
            && !crate::placer::wood_clearance::is_wood_log(world.get(target - up))
            && rng.range(0..28) == 0
          {
            let mut cocoa = block![cocoa[age = 0, facing = "north"]];
            cocoa.set_prop("age", rng.range(0..=2));
            cocoa.set_prop("facing", attachment);
            world.set(target, cocoa);
            cocoa_supports.push(support);
          } else if (patch_bottom..=patch_top).contains(&y)
            && (lane == edge_lane || (y != patch_bottom && y != patch_top))
          {
            world.set(target, vine);
          }
        }
      }
    }
    if !self.epiphytes.is_empty() {
      for &support in &lower_logs {
        let target = support + up;
        if support.y - pos.y < LOWER_BRANCH_Y || world.get(target) != BlockState::AIR {
          continue;
        }
        let mut roll = rng.range(0..100);
        for &(plant, chance) in &self.epiphytes {
          if roll < chance {
            world.set(target, plant);
            break;
          }
          roll -= chance;
        }
      }
    }
    let cover = block![rgen:covered_jungle_log[axis = "y"]];
    for p in lower_logs {
      let above = world.get(p + up);
      if (0..8).contains(&(p.y - pos.y))
        && (above == BlockState::AIR
          || above.block_kind() == block![vine].block
          || above.block_kind() == block![rgen:hanging_vines].block)
        && !cocoa_supports.contains(&p)
        && rng.range(0..10) < 9
      {
        world.set(p, cover);
      }
    }
    Ok(())
  }
}

fn is_water(state: BlockInfo<'_>) -> bool { state.block_kind() == block![water].block }

fn nearest_water(world: &PartialWorld, pos: Pos) -> Option<(i32, i32)> {
  let mut best = None;
  let mut best_distance = 101;
  for dx in -10..=10 {
    for dz in -10..=10 {
      let distance = dx * dx + dz * dz;
      if distance == 0 || distance >= best_distance {
        continue;
      }
      for dy in -6..=1 {
        let water = pos + Pos::new(dx, dy, dz);
        if water.y >= 0
          && is_water(world.get(water))
          && world.get(water + Pos::new(0, 1, 0)) == BlockState::AIR
        {
          best = Some((dx, dz));
          best_distance = distance;
          break;
        }
      }
    }
  }
  best
}

fn side_root_open(state: BlockInfo<'_>) -> bool { state == BlockState::AIR || is_water(state) }

fn extend_exposed_root_end(
  world: &mut PartialWorld,
  pos: Pos,
  ground: &BlockFilter,
  log: BlockState,
  logs: &mut Vec<Pos>,
) {
  let sides = [Pos::new(1, 0, 0), Pos::new(-1, 0, 0), Pos::new(0, 0, 1), Pos::new(0, 0, -1)];
  for depth in 0..=1 {
    let block = pos + Pos::new(0, -depth, 0);
    if block.y < 0
      || !ground.contains(world.get(block))
      || !sides.iter().any(|&offset| side_root_open(world.get(block + offset)))
    {
      break;
    }
    world.set(block, log);
    logs.push(block);
  }
}

fn place_roots(
  world: &mut PartialWorld,
  rng: &mut Rng,
  pos: Pos,
  log: BlockState,
  ground: &BlockFilter,
  logs: &mut Vec<Pos>,
) {
  let up = Pos::new(0, 1, 0);
  // North, west, east, south. Each pair runs west to east or north to south.
  let sides = [
    [Pos::new(0, 0, -1), Pos::new(1, 0, -1)],
    [Pos::new(-1, 0, 0), Pos::new(-1, 0, 1)],
    [Pos::new(2, 0, 0), Pos::new(2, 0, 1)],
    [Pos::new(0, 0, 2), Pos::new(1, 0, 2)],
  ];
  let mut starts = [[None; 2]; 4];
  for (side, columns) in sides.iter().enumerate() {
    let first_height = rng.range(2..=3);
    for (lane, &offset) in columns.iter().enumerate() {
      let base = pos + offset;
      let height = if lane == 0 { first_height } else { 5 - first_height };
      let start = if side_root_open(world.get(base)) {
        let mut depth = 0;
        for down in 1..=3 {
          let below = base - up * down;
          if below.y < 0 {
            break;
          }
          if !side_root_open(world.get(below)) {
            extend_exposed_root_end(world, below, ground, log, logs);
            break;
          }
          world.set(below, log);
          logs.push(below);
          depth = down;
        }
        world.set(base, log);
        logs.push(base);
        Some(if depth == 3 { -1 } else { 0 })
      } else {
        None
      };
      let mut first_air = start;
      for y in 1..=height {
        let block = base + up * y;
        if side_root_open(world.get(block)) {
          world.set(block, log);
          logs.push(block);
          first_air.get_or_insert(y);
        }
      }
      starts[side][lane] = first_air;
    }
  }

  // NW, NE, SW, SE. Each corner meets one lane from each adjacent side.
  let corners = [
    (Pos::new(-1, 0, -1), (0, 0), (1, 0)),
    (Pos::new(2, 0, -1), (0, 1), (2, 0)),
    (Pos::new(-1, 0, 2), (3, 0), (1, 1)),
    (Pos::new(2, 0, 2), (3, 1), (2, 1)),
  ];
  let average = |a, b| match (a, b) {
    (Some(a), Some(b)) => Some((a + b) / 2),
    (a, b) => a.or(b),
  };
  let corner_starts = corners.map(|(_, (a, i), (b, j))| average(starts[a][i], starts[b][j]));
  for ((offset, _, _), height) in corners.into_iter().zip(corner_starts) {
    let Some(height) = height else { continue };
    let root = pos + offset + up * height;
    for depth in 0..=2 {
      let block = root - up * depth;
      if block.y < 0 {
        break;
      }
      if world.get(block) != BlockState::AIR {
        extend_exposed_root_end(world, block, ground, log, logs);
        break;
      }
      world.set(block, log);
      logs.push(block);
    }
    let top = root + up;
    if world.get(top) == BlockState::AIR {
      world.set(top, log);
      logs.push(top);
    }
  }

  let mut tendrils: Vec<(Pos, Pos)> = Vec::new();
  for (side, (outward, left, right)) in [
    (Pos::new(0, 0, -1), 0, 1),
    (Pos::new(-1, 0, 0), 0, 2),
    (Pos::new(1, 0, 0), 1, 3),
    (Pos::new(0, 0, 1), 2, 3),
  ]
  .into_iter()
  .enumerate()
  {
    let corner_average = average(corner_starts[left], corner_starts[right]);
    let mut candidates = Vec::new();
    let columns = [corners[left].0, sides[side][0], sides[side][1], corners[right].0];
    for (index, offset) in columns.into_iter().enumerate() {
      let height = match index {
        1 => starts[side][0],
        2 => starts[side][1],
        _ => corner_average,
      };
      if let Some(height) = height {
        let point = pos + offset + outward + up * height;
        let state = world.get(point);
        if (side_root_open(state) || ground.contains(state))
          && side_root_open(world.get(point + up))
        {
          candidates.push(point);
        }
      }
    }
    rng.shuffle(&mut candidates);
    let mut count = 0;
    for point in candidates {
      if tendrils
        .iter()
        .any(|(other, _)| (other.x - point.x).abs() + (other.z - point.z).abs() <= 1)
      {
        continue;
      }
      tendrils.push((point, outward));
      count += 1;
      if count == 2 {
        break;
      }
    }
  }
  let bush = super::TallBush {
    ground: ground.clone(),
    plantable: log.into(),
    plants: block![air].into(),
    log,
    leaves: block![leaves[variant = "jungle", check_decay = false, decayable = false]],
    allow_water_under_leaves: false,
    avg_per_chunk: 0.0,
  };
  for (start, forward) in tendrils {
    if let Some(end) = grow_root_tendril(world, rng, start, forward, ground) {
      let stem = end + up;
      let crown = stem + up;
      if rng.range(0..8) == 0
        && crown.y + 4 <= 255
        && world.get(stem) == BlockState::AIR
        && world.get(crown) == BlockState::AIR
      {
        world.set(stem, log);
        bush.place_shape(world, rng, crown);
      }
    }
  }
}

fn grow_root_tendril(
  world: &mut PartialWorld,
  rng: &mut Rng,
  mut tip: Pos,
  forward: Pos,
  ground: &BlockFilter,
) -> Option<Pos> {
  let up = Pos::new(0, 1, 0);
  let side = Pos::new(-forward.z, 0, forward.x);
  let mut covered_remaining = 0;
  let mut end = None;
  let mut dip = false;
  let mut following_surface = false;
  // Cap the forward reach so growth stays within the tree placer radius.
  for forwards_used in 0..=5 {
    let state = world.get(tip);
    if is_water(state) {
      finish_tendril_in_water(world, tip);
      return None;
    }
    let starts_in_air = state == BlockState::AIR;
    if !starts_in_air && !ground.contains(state) {
      return if crate::placer::wood_clearance::is_wood_log(state) { None } else { end };
    }

    if following_surface {
      let above = tip + up;
      let below = tip - up;
      if starts_in_air && below.y >= 0 && is_water(world.get(below)) {
        place_tendril_log(world, rng, tip, &mut covered_remaining);
        finish_tendril_in_water(world, below);
        return None;
      }
      if starts_in_air && below.y >= 0 && ground.contains(world.get(below)) {
        tip = below;
      } else if !starts_in_air
        && ground.contains(world.get(above))
        && world.get(above + up) == BlockState::AIR
      {
        tip = above;
      } else if starts_in_air || world.get(above) != BlockState::AIR {
        return end;
      }
      place_tendril_log(world, rng, tip, &mut covered_remaining);
      end = Some(tip);
    } else {
      if world.get(tip + up) != BlockState::AIR {
        return end;
      }
      place_tendril_log(world, rng, tip, &mut covered_remaining);
      end = Some(tip);
      if dip && !starts_in_air {
        following_surface = true;
      } else {
        for _ in 0..5 {
          let below = tip - up;
          if below.y < 0 || world.get(below) != BlockState::AIR {
            break;
          }
          place_tendril_log(world, rng, below, &mut covered_remaining);
          tip = below;
          end = Some(tip);
        }
        let below = tip - up;
        if below.y < 0 {
          return end;
        }
        let surface = world.get(below);
        if is_water(surface) {
          finish_tendril_in_water(world, below);
          return None;
        }
        if !ground.contains(surface) {
          return if crate::placer::wood_clearance::is_wood_log(surface) { None } else { end };
        }
        if dip {
          place_tendril_log(world, rng, below, &mut covered_remaining);
          tip = below;
          end = Some(tip);
          following_surface = true;
        }
      }
    }

    if forwards_used == 5 {
      return end;
    }
    let late_growth = forwards_used >= 2;
    let diagonal_chance = if late_growth { 35 } else { 10 };
    let heading = match rng.range(0..100) {
      roll if roll < diagonal_chance => forward - side,
      roll if roll < 2 * diagonal_chance => forward + side,
      _ => forward,
    };
    tip = tip + heading;
    dip = late_growth && rng.range(0..100) < 55 + (forwards_used - 2) * 10;
    if late_growth && !following_surface && !dip && ground.contains(world.get(tip)) {
      tip = tip + up;
    }
  }
  end
}

fn finish_tendril_in_water(world: &mut PartialWorld, first: Pos) {
  for depth in 0..2 {
    let pos = first - Pos::new(0, depth, 0);
    if pos.y < 0 || !is_water(world.get(pos)) {
      break;
    }
    world.set(pos, block![log[variant = "jungle", axis = "none"]]);
  }
}

fn place_tendril_log(
  world: &mut PartialWorld,
  rng: &mut Rng,
  pos: Pos,
  covered_remaining: &mut i32,
) {
  let mut log = block![log[variant = "jungle", axis = "none"]];
  if world.get(pos + Pos::new(0, 1, 0)) == BlockState::AIR {
    if *covered_remaining > 0 {
      *covered_remaining -= 1;
      log = block![rgen:covered_jungle_log[axis = "none"]];
    } else if rng.range(0..3) == 0 {
      *covered_remaining = rng.range(1..=2);
      log = block![rgen:covered_jungle_log[axis = "none"]];
    }
  }
  world.set(pos, log);
}

fn place_thicket_canopy(
  world: &mut PartialWorld,
  pos: Pos,
  trunk_top: i32,
  lean_pos: impl Fn(Pos) -> Pos,
) -> Vec<Pos> {
  let leaves = block![leaves[variant = "jungle", check_decay = false, decayable = false]];
  let mut rims = Vec::new();
  for (y, reach) in [(trunk_top - 1, 4), (trunk_top, 3), (trunk_top + 1, 2)] {
    for x in -reach..=reach + 1 {
      for z in -reach..=reach + 1 {
        // Bevel the corners around the central 2×2, leaving two blocks
        // along the middle of each outer edge.
        let distance = |coordinate: i32| (-coordinate).max(coordinate - 1);
        let from_center = distance(x) + distance(z);
        if from_center > reach {
          continue;
        }
        let leaf = lean_pos(pos + Pos::new(x, y, z));
        if world.get(leaf) == BlockState::AIR {
          world.set(leaf, leaves);
          if y == trunk_top - 1 && from_center == reach {
            rims.push(leaf);
          }
        }
      }
    }
  }
  rims
}

fn place_upper_crowns(
  world: &mut PartialWorld,
  rng: &mut Rng,
  tips: &[Pos],
  lean_pos: impl Fn(Pos) -> Pos,
) -> Vec<Pos> {
  let leaves = block![leaves[variant = "jungle", check_decay = false, decayable = false]];
  let mut edges = Vec::new();
  for &tip in tips {
    for x in -1..=1 {
      for z in -1..=1 {
        let pos = lean_pos(tip + Pos::new(x, 0, z));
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
        let pos = lean_pos(tip + outward + along * offset);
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
        let pos = lean_pos(tip + Pos::new(x, 1, z));
        if world.get(pos) == BlockState::AIR {
          world.set(pos, leaves);
        }
      }
    }
    for (x, z) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
      let pos = lean_pos(tip + Pos::new(x, 2, z));
      if world.get(pos) == BlockState::AIR {
        world.set(pos, leaves);
      }
    }
  }

  // Build the crown layers before hanging leaves down from the lower rims.
  let mut vine_anchors = Vec::new();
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
      let mut anchor = pos;
      for depth in 1..=length {
        let below = pos + Pos::new(0, -depth, 0);
        if world.get(below) != BlockState::AIR {
          break;
        }
        world.set(below, leaves);
        anchor = below;
      }
      vine_anchors.push(anchor);
    }
  }
  vine_anchors
}

fn place_lower_crown(
  world: &mut PartialWorld,
  rng: &mut Rng,
  tip: Pos,
  forward: Pos,
  rims: &mut Vec<Pos>,
  lean_pos: impl Fn(Pos) -> Pos,
) {
  let up = Pos::new(0, 1, 0);
  let side = Pos::new(-forward.z, 0, forward.x);
  let leaves = block![leaves[variant = "jungle", check_decay = false, decayable = false]];
  // From front to back, the fifth row nearest the trunk is empty.
  for (row, half_width) in [(2, 0), (1, 1), (0, 2), (-1, 1)] {
    for lateral in -half_width..=half_width {
      let pos = lean_pos(tip + forward * row + side * lateral);
      if world.get(pos) == BlockState::AIR {
        world.set(pos, leaves);
        if row >= 0 && lateral.abs() == half_width {
          rims.push(pos);
        }
      }
    }
  }
  let mut place = |pos| {
    let pos = lean_pos(pos);
    if world.get(pos) == BlockState::AIR {
      world.set(pos, leaves);
    }
  };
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
