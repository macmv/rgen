use std::collections::{BTreeMap, BTreeSet};

use rgen_base::{BlockInfo, BlockKind, BlockState, Pos, block};
use rgen_world::{PartialWorld, UndoError};

use super::random_spread_foliage::{RandomSpreadFoliage, supported_leaves};
use crate::{Placer, Random, Result, Rng};

const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const MAX_WATER_DEPTH: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MangroveView {
  Tree,
  Roots,
  Trunk,
  Branches,
  Attachments,
  Volumes,
  Canopy,
  Decorations,
}

pub struct MangroveTree {
  pub avg_per_chunk:    f64,
  pub foliage:          RandomSpreadFoliage,
  pub view:             MangroveView,
  pub root_spread:      i32,
  pub root_length:      usize,
  pub min_grounded:     usize,
  pub max_root_drop:    i32,
  pub branch_chance:    f64,
  pub secondary_chance: f64,
  pub vine_chance: f64,
  pub allow_tall: bool,
}

impl Default for MangroveTree {
  fn default() -> Self {
    Self {
      avg_per_chunk:    1.0,
      foliage:          RandomSpreadFoliage::default(),
      view:             MangroveView::Tree,
      root_spread:      8,
      root_length:      15,
      min_grounded:     3,
      max_root_drop:    12,
      branch_chance:    0.5,
      secondary_chance: 0.2,
      vine_chance: 0.125,
      allow_tall: true,
    }
  }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
  Air,
  Plant,
  Source,
  Soil,
  Mud,
  Blocked,
}

impl Cell {
  fn open(self) -> bool { matches!(self, Self::Air | Self::Plant) }
  fn soil(self) -> bool { matches!(self, Self::Soil | Self::Mud) }
}

fn terrain(block: BlockInfo<'_>) -> Cell {
  // Unknown mod blocks have no registered RGen kind. Compare air explicitly
  // before matching other kinds.
  if block == BlockKind::Air {
    return Cell::Air;
  }
  match block.block_kind() {
    BlockKind::Water if block.meta() == 0 => Cell::Source,
    BlockKind::RgenMud => Cell::Mud,
    BlockKind::Grass | BlockKind::Dirt | BlockKind::Clay | BlockKind::Gravel | BlockKind::Sand => {
      Cell::Soil
    }
    BlockKind::Tallgrass => Cell::Plant,
    _ => Cell::Blocked,
  }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Piece {
  Root,
  WetRoot,
  MuddyRoot,
  Trunk,
  BranchX,
  BranchY,
  BranchZ,
  Leaf,
  Moss,
  Vine(usize),
}

impl Piece {
  fn root(self) -> bool { matches!(self, Self::Root | Self::WetRoot | Self::MuddyRoot) }
  fn branch(self) -> bool { matches!(self, Self::BranchX | Self::BranchY | Self::BranchZ) }
  fn log(self) -> bool { self == Self::Trunk || self.branch() }

  fn block(self) -> BlockState {
    match self {
      Self::Root => block![rgen:mangrove_roots],
      Self::WetRoot => block![rgen:mangrove_roots[waterlogged = true]],
      Self::MuddyRoot => block![rgen:muddy_mangrove_roots],
      Self::Trunk | Self::BranchY => block![rgen:log2[variant = "mangrove", axis = "y"]],
      Self::BranchX => block![rgen:log2[variant = "mangrove", axis = "x"]],
      Self::BranchZ => block![rgen:log2[variant = "mangrove", axis = "z"]],
      Self::Leaf => {
        block![rgen:leaves2[variant = "mangrove", decayable = true, check_decay = false]]
      }
      Self::Moss => block![rgen:mossy_carpet],
      Self::Vine(side) => {
        let mut vine =
          block![vine[east = false, west = false, north = false, south = false, up = false]];
        vine.set_prop(["west", "east", "north", "south"][side], true);
        vine
      }
    }
  }
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Plan {
  blocks:      BTreeMap<Pos, Piece>,
  attachments: Vec<Pos>,
}

#[derive(Clone, Copy)]
struct Size {
  elevation:     i32,
  height:        i32,
  branch_steps:  i32,
  max_elevation: i32,
}

impl Size {
  fn sample(rng: &mut Rng, tall: bool) -> Self {
    if tall {
      Self {
        elevation:     rng.range(3..=7),
        height:        4 + rng.range(0..=1) + rng.range(0..=9),
        branch_steps:  6,
        max_elevation: 7,
      }
    } else {
      Self {
        elevation:     rng.range(1..=3),
        height:        2 + rng.range(0..=1) + rng.range(0..=4),
        branch_steps:  4,
        max_elevation: 3,
      }
    }
  }
}

fn up(pos: Pos, offset: i32) -> Pos { pos.with_y(pos.y + offset) }

impl MangroveTree {
  /// Accept either the first bed cell above soil or a reported water surface.
  fn trunk_origin(&self, at: &impl Fn(Pos) -> Cell, mut base: Pos, size: Size) -> Option<Pos> {
    for _ in 0..MAX_WATER_DEPTH {
      if at(up(base, -1)) != Cell::Source {
        break;
      }
      base = up(base, -1);
    }
    if !at(up(base, -1)).soil() {
      return None;
    }
    let mut depth = 0;
    while depth <= MAX_WATER_DEPTH && at(up(base, depth)) == Cell::Source {
      depth += 1;
    }
    let elevation = size.elevation.max(depth);
    if elevation > size.max_elevation || depth > MAX_WATER_DEPTH {
      return None;
    }
    Some(up(base, elevation))
  }

  /// A path is kept only once it reaches an allowed substrate. A secondary path
  /// gets the same limits relative to the hub and cannot spawn further paths.
  fn root_path(
    &self,
    at: &impl Fn(Pos) -> Cell,
    rng: &mut Rng,
    hub: Pos,
    start: Pos,
    dx: i32,
    dz: i32,
    budget: usize,
  ) -> Option<Vec<(Pos, Piece)>> {
    let direction = Pos::new(dx, 0, dz);
    let mut pos = start + direction;
    let mut path = Vec::new();
    let min_reach = rng.range(1..=3);
    for _ in 0..budget {
      let spread = (pos.x - hub.x).abs().max((pos.z - hub.z).abs());
      if spread > self.root_spread || hub.y - pos.y > self.max_root_drop {
        break;
      }
      let cell = at(pos);
      if cell == Cell::Soil {
        // The preceding block may abut a rising bank.
        return (!path.is_empty()).then_some(path);
      }
      let root = match cell {
        Cell::Mud => Piece::MuddyRoot,
        Cell::Air | Cell::Plant => Piece::Root,
        Cell::Source => Piece::WetRoot,
        _ => break,
      };
      path.push((pos, root));
      if cell == Cell::Mud {
        return Some(path);
      }
      let below = at(up(pos, -1));
      if below.soil() && spread >= min_reach {
        if below == Cell::Mud && path.len() < budget && hub.y - pos.y < self.max_root_drop {
          path.push((up(pos, -1), Piece::MuddyRoot));
        }
        return Some(path);
      }
      if spread >= self.root_spread || (!below.soil() && rng.range(0..8) < spread) {
        pos = up(pos, -1);
      } else {
        pos = pos + direction;
      }
    }
    None
  }

  fn roots(
    &self,
    at: &impl Fn(Pos) -> Cell,
    rng: &mut Rng,
    hub: Pos,
    plan: &mut Plan,
  ) -> Option<()> {
    let hub_piece = match at(hub) {
      Cell::Air | Cell::Plant => Piece::Root,
      Cell::Source => Piece::WetRoot,
      _ => return None,
    };
    plan.blocks.insert(hub, hub_piece);
    let mut grounded = 0;
    for (dx, dz) in SIDES {
      if let Some(path) = self.root_path(at, rng, hub, hub, dx, dz, self.root_length) {
        grounded += 1;
        if path.len() >= 3 && rng.range(0.0..1.0) < self.secondary_chance {
          let fork = rng.range(0..path.len() as i32 - 1) as usize;
          let sign = if rng.range(0..2) == 0 { 1 } else { -1 };
          if let Some(offshoot) = self.root_path(
            at,
            rng,
            hub,
            path[fork].0,
            sign * dz,
            sign * dx,
            self.root_length - fork - 1,
          ) {
            plan.blocks.extend(offshoot);
          }
        }
        plan.blocks.extend(path);
      }
    }
    (grounded >= self.min_grounded).then_some(())
  }

  fn plan(&self, at: &impl Fn(Pos) -> Cell, rng: &mut Rng, base: Pos, size: Size) -> Option<Plan> {
    let trunk = self.trunk_origin(at, base, size)?;
    let apex = up(trunk, size.height - 1);
    if trunk.y < 1 || apex.y + size.branch_steps + self.foliage.height >= 256 {
      return None;
    }
    let mut plan = Plan::default();
    self.roots(at, rng, up(trunk, -1), &mut plan)?;
    for y in 0..size.height {
      let pos = up(trunk, y);
      if !at(pos).open() {
        return None;
      }
      plan.blocks.insert(pos, Piece::Trunk);
    }
    plan.attachments.push(up(apex, 1));
    for y in 0..size.height {
      if rng.range(0.0..1.0) >= self.branch_chance {
        continue;
      }
      let (dx, dz) = *rng.choose(&SIDES);
      let mut tip = up(trunk, y);
      let mut steps = 0;
      for _ in 0..rng.range(1..=size.branch_steps) {
        let outward = tip + Pos::new(dx, 0, dz);
        let raised = up(outward, 1);
        if [outward, raised]
          .iter()
          .any(|&p| !at(p).open() || plan.blocks.get(&p).is_some_and(|b| !b.log()))
        {
          break;
        }
        plan.blocks.entry(outward).or_insert(if dx != 0 { Piece::BranchX } else { Piece::BranchZ });
        plan.blocks.entry(raised).or_insert(Piece::BranchY);
        tip = raised;
        steps += 1;
        plan.attachments.push(tip);
      }
      if steps >= 2 {
        plan.attachments.extend([up(tip, 1), up(tip, -1)]);
      }
    }
    let leaves = self
      .foliage
      .sample(&plan.attachments, rng, |p| at(p).open() && !plan.blocks.contains_key(&p));
    let logs = plan.blocks.iter().filter(|(_, b)| b.log()).map(|(&p, _)| p);
    let leaves = supported_leaves(logs, leaves, 4);
    if leaves.is_empty() {
      return None;
    }
    plan.blocks.extend(leaves.iter().map(|&p| (p, Piece::Leaf)));
    plan.decorate(at, rng, &leaves, self.vine_chance);
    Some(plan)
  }
}

impl Plan {
  fn decorate(&mut self, at: &impl Fn(Pos) -> Cell, rng: &mut Rng, leaves: &BTreeSet<Pos>, vine_chance: f64) {
    let exposed: Vec<_> = self
      .blocks
      .iter()
      .filter(|(_, b)| b.root())
      .map(|(&p, _)| up(p, 1))
      .filter(|p| at(*p) == Cell::Air && !self.blocks.contains_key(p))
      .collect();
    for p in exposed {
      if rng.range(0..2) == 0 {
        self.blocks.insert(p, Piece::Moss);
      }
    }
    for &leaf in leaves {
      for (side, (dx, dz)) in SIDES.iter().copied().enumerate() {
        let mut p = leaf + Pos::new(dx, 0, dz);
        if at(p) != Cell::Air || self.blocks.contains_key(&p) || rng.range(0.0..1.0) >= vine_chance {
          continue;
        }
        for _ in 0..rng.range(1..=4) {
          if at(p) != Cell::Air || self.blocks.contains_key(&p) {
            break;
          }
          self.blocks.insert(p, Piece::Vine(side));
          p = up(p, -1);
        }
      }
    }
  }
}

impl Placer for MangroveTree {
  fn radius(&self) -> u8 { self.root_spread.max(6 + self.foliage.radius) as u8 }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, base: Pos) -> Result {
    let at = |p: Pos| if (0..256).contains(&p.y) { terrain(world.get(p)) } else { Cell::Blocked };
    let tall = self.allow_tall && rng.range(0..2) == 0;
    let size = Size::sample(rng, tall);
    let plan = self.plan(&at, rng, base, size).ok_or(UndoError)?;
    if matches!(self.view, MangroveView::Attachments | MangroveView::Volumes) {
      let mut markers = BTreeSet::new();
      for anchor in plan.attachments {
        if self.view == MangroveView::Attachments {
          markers.insert(anchor);
          continue;
        }
        let r = self.foliage.radius - 1;
        let h = self.foliage.height - 1;
        for x in -r..=r {
          for y in -h..=h {
            for z in -r..=r {
              // Wire frames leave intersecting sampling volumes visible.
              if [x.abs() == r, y.abs() == h, z.abs() == r].iter().filter(|b| **b).count() >= 2 {
                markers.insert(anchor + Pos::new(x, y, z));
              }
            }
          }
        }
      }
      for p in markers {
        if world.get(p) == BlockKind::Air {
          world.set(p, block![concrete[color = "pink"]]);
        }
      }
    } else {
      for (pos, piece) in plan.blocks {
        let show = match self.view {
          MangroveView::Tree => true,
          MangroveView::Roots => piece.root(),
          MangroveView::Trunk => piece == Piece::Trunk,
          MangroveView::Branches => piece.branch(),
          MangroveView::Canopy => piece == Piece::Leaf,
          MangroveView::Decorations => matches!(piece, Piece::Moss | Piece::Vine(_)),
          _ => false,
        };
        if show {
          world.set(pos, piece.block());
        }
      }
    }
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn reachable(starts: Vec<Pos>, allowed: &BTreeSet<Pos>, steps: usize) -> BTreeSet<Pos> {
    let mut seen = BTreeSet::new();
    let mut front = starts;
    for _ in 0..steps {
      let mut next = Vec::new();
      for p in front {
        for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
          let n = p + Pos::new(dx, dy, dz);
          if allowed.contains(&n) && seen.insert(n) {
            next.push(n);
          }
        }
      }
      if next.is_empty() {
        break;
      }
      front = next;
    }
    seen
  }

  #[test]
  fn profiles_and_structure_across_wetland_terrain() {
    let tree = MangroveTree::default();
    let base = Pos::new(15, 64, -16); // Four neighboring chunks meet beside this trunk.
    for terrain_id in 0..4 {
      let at = |p: Pos| {
        let bed = match terrain_id {
          2 => 63 + ((p.x - base.x).div_euclid(2)).clamp(-3, 2),
          3 => 63 - ((p.z - base.z).abs() / 2).min(4),
          _ => 63,
        };
        if p.y <= bed {
          if terrain_id == 0 { Cell::Soil } else { Cell::Mud }
        } else if terrain_id != 0 && p.y <= 65 {
          Cell::Source
        } else {
          Cell::Air
        }
      };
      let mut successes = [0; 2];
      for seed in 0..512 {
        let tall = seed % 2 == 0;
        let mut rng = Rng::new(seed);
        let size = Size::sample(&mut rng, tall);
        let replay = rng;
        let Some(plan) = tree.plan(&at, &mut rng, base, size) else { continue };
        successes[tall as usize] += 1;
        if seed % 32 == 0 {
          assert_eq!(Some(&plan), tree.plan(&at, &mut replay.clone(), base, size).as_ref());
        }
        let trunk = *plan
          .blocks
          .iter()
          .filter(|(_, b)| **b == Piece::Trunk)
          .map(|(p, _)| p)
          .min_by_key(|p| p.y)
          .unwrap();
        assert_eq!(trunk.x, base.x);
        assert!((if tall { 3..=7 } else { 1..=3 }).contains(&(trunk.y - base.y)));
        assert!((if tall { 4..=14 } else { 2..=7 }).contains(&size.height));
        let logs: BTreeSet<_> =
          plan.blocks.iter().filter(|(_, b)| b.log()).map(|(&p, _)| p).collect();
        let leaves: BTreeSet<_> =
          plan.blocks.iter().filter(|(_, b)| **b == Piece::Leaf).map(|(&p, _)| p).collect();
        assert_eq!(logs, reachable(vec![trunk], &logs, logs.len()));
        assert_eq!(leaves, reachable(logs.iter().copied().collect(), &leaves, 4));
        assert!(plan.blocks.keys().any(|p| p.chunk() != base.chunk()));
        for (&p, &b) in &plan.blocks {
          assert!((p.x - base.x).abs().max((p.z - base.z).abs()) <= tree.radius() as i32);
          match b {
            Piece::WetRoot => assert!(at(p) == Cell::Source),
            Piece::MuddyRoot => assert!(at(p) == Cell::Mud),
            _ => assert!(at(p).open()),
          }
        }
        if terrain_id == 1 {
          assert!(plan.blocks.values().any(|&b| b == Piece::WetRoot));
          assert!(plan.blocks.values().any(|&b| b == Piece::MuddyRoot));
          assert_eq!(tree.trunk_origin(&at, up(base, 2), size), Some(trunk));
        }
      }
      assert!(successes.iter().all(|&n| n > 100), "{successes:?}");
    }
  }

  #[test]
  fn root_budget_obstacles_and_adjacent_trees() {
    let tree = MangroveTree::default();
    let size = Size { height: 6, elevation: 3, max_elevation: 3, branch_steps: 4 };
    let base = Pos::new(0, 64, 0);
    let flat = |p: Pos| if p.y < base.y { Cell::Soil } else { Cell::Air };
    for seed in 0..150 {
      let mut rng = Rng::new(seed);
      for (x, z) in SIDES {
        let hub = up(base, 2);
        let path = tree.root_path(&flat, &mut rng, hub, hub, x, z, tree.root_length).unwrap();
        assert!(path.len() <= tree.root_length);
        assert!(flat(up(path.last().unwrap().0, -1)).soil());
        let mut last = hub;
        for (p, _) in path {
          let d = p - last;
          assert_eq!(d.x.abs() + d.y.abs() + d.z.abs(), 1);
          last = p;
        }
      }
      // Ground under the trunk alone cannot anchor three primary roots.
      let pillar = |p: Pos| if p.x == 0 && p.z == 0 { flat(p) } else { Cell::Air };
      assert!(tree.plan(&pillar, &mut rng, base, size).is_none());
      let obstruction = |p: Pos| if p == up(base, 4) { Cell::Blocked } else { flat(p) };
      assert!(tree.plan(&obstruction, &mut rng, base, size).is_none());
      let deep = |p: Pos| if p.y <= base.y + 5 && p.y >= base.y { Cell::Source } else { flat(p) };
      assert!(tree.plan(&deep, &mut rng, base, size).is_none());
      let first = tree.plan(&flat, &mut rng, base, size).unwrap();
      let occupied = |p: Pos| if first.blocks.contains_key(&p) { Cell::Blocked } else { flat(p) };
      let next_base = base + Pos::new(8, 0, 0);
      if let Some(second) = tree.plan(&occupied, &mut rng, next_base, size) {
        assert!(second.blocks.keys().all(|p| !first.blocks.contains_key(p)));
      }
    }
  }

  #[test]
  fn rejected_placement_never_writes_to_partial_world() {
    use rgen_base::{BlockData, BlockId, PropMapOwned, StateId};
    use rgen_world::{BlockInfoSupplier, PartialWorldStorage};

    // A valid flat shoreline with a protected column where the trunk would go.
    struct ObstructedBank;
    impl PartialWorldStorage for ObstructedBank {
      fn get(&self, p: Pos) -> StateId {
        let id = if p.y < 64 {
          1
        } else if p.x == 15 && p.z == -16 && p.y > 64 {
          2
        } else {
          0
        };
        StateId::new(BlockId(id), 0)
      }
      fn set(&mut self, _: Pos, _: StateId) {
        panic!("rejected tree wrote to terrain");
      }
      fn surfaces(&self, _: Pos) -> &[u8] { &[63] }
    }

    let mut info = BlockInfoSupplier::default();
    for (id, kind) in [BlockKind::Air, BlockKind::Dirt, BlockKind::Stone].into_iter().enumerate() {
      info.info.insert(
        BlockId(id as u16),
        BlockData {
          name:         kind.name().into(),
          block:        Some(kind),
          default_meta: 0,
          prop_types:   Default::default(),
          prop_values:  std::array::from_fn(|_| PropMapOwned::empty()),
        },
      );
    }
    let mut world = PartialWorld::new(&info, ObstructedBank);
    for seed in 0..128 {
      assert!(
        MangroveTree::default()
          .place(&mut world, &mut Rng::new(seed), Pos::new(15, 64, -16))
          .is_err()
      );
    }
  }

  #[test]
  fn attachment_sampling_is_weighted_sparse_and_additive() {
    let foliage = RandomSpreadFoliage::default();
    let center = Pos::new(0, 0, 0);
    let corner = Pos::new(2, 1, 2);
    let (mut central, mut outer) = (0, 0);
    for seed in 0..512 {
      let one = foliage.sample(&[center], &mut Rng::new(seed), |_| true);
      central += one.contains(&center) as usize;
      outer += one.contains(&corner) as usize;
      assert!(one.len() < 70);
      let tip = Pos::new(3, 3, 0);
      let many = foliage.sample(&[center, center, tip], &mut Rng::new(seed), |_| true);
      assert!(one.is_subset(&many));
      assert!(many.iter().any(|p| p.y > 1));
    }
    assert!(central > outer * 2);
  }
}
