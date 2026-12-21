use std::collections::BTreeSet;

use rgen_base::Pos;

use crate::{Random, Rng};

pub struct RandomSpreadFoliage {
  pub radius:   i32,
  pub height:   i32,
  pub attempts: u32,
}

impl Default for RandomSpreadFoliage {
  fn default() -> Self { Self { radius: 3, height: 2, attempts: 70 } }
}

impl RandomSpreadFoliage {
  pub fn sample(
    &self,
    anchors: &[Pos],
    rng: &mut Rng,
    can_place: impl Fn(Pos) -> bool,
  ) -> BTreeSet<Pos> {
    let mut leaves = BTreeSet::new();
    for &anchor in anchors {
      for _ in 0..self.attempts {
        let mut offset = |size| rng.range(0..size) - rng.range(0..size);
        let pos = anchor + Pos::new(offset(self.radius), offset(self.height), offset(self.radius));
        if !leaves.contains(&pos) && can_place(pos) {
          leaves.insert(pos);
        }
      }
    }
    leaves
  }
}

/// Count face-connected steps from any supporting log. Disconnected sampled
/// leaves never reach the world.
pub(super) fn supported_leaves(
  logs: impl Iterator<Item = Pos>,
  mut candidates: BTreeSet<Pos>,
  distance: u8,
) -> BTreeSet<Pos> {
  let mut supported = BTreeSet::new();
  let mut front: Vec<_> = logs.collect();
  for _ in 0..distance {
    let mut next = Vec::new();
    for pos in front {
      for (x, y, z) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
        let neighbor = pos + Pos::new(x, y, z);
        if candidates.remove(&neighbor) {
          supported.insert(neighbor);
          next.push(neighbor);
        }
      }
    }
    front = next;
    if front.is_empty() {
      break;
    }
  }
  supported
}
