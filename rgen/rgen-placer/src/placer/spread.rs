use std::ops::RangeInclusive;

use rgen_base::{BlockFilter, BlockState, Pos};
use rgen_world::PartialWorld;

use crate::{Placer, Result, Rng, rng::Random};

/// Creates spreads(cirlcesish) of blocks 1 above the ground level.
pub struct Spread {
  pub replace:       BlockFilter,
  pub place:         BlockState,
  pub radius:        RangeInclusive<u8>,
  pub avg_per_chunk: f64,
}

impl Default for Spread {
  fn default() -> Self {
    Spread {
      replace:       block![grass].into(),
      place:         block![gravel],
      radius:        2..=5,
      avg_per_chunk: 1.0,
    }
  }
}

impl Placer for Spread {
  fn radius(&self) -> u8 { *self.radius.end() }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let radius = rng.range::<i32>((*self.radius.start()).into()..=(*self.radius.end()).into());

    let r2 = radius.pow(2);

    for x in -radius..=radius {
      for y in -radius..=radius {
        for z in -radius..=radius {
          let pos = pos + Pos::new(x, y, z);

          let dist2 = x.pow(2) + y.pow(2) + z.pow(2);
          if dist2 > r2 {
            continue;
          }

          if dist2 > rng.range(r2 / 2..=r2) {
            continue;
          }

          let below_pos = pos + Pos::new(0, -1, 0);
          if self.replace.contains(world.get(below_pos)) && world.get(pos) == block![air] {
            world.set(pos, self.place);
          }
        }
      }
    }

    Ok(())
  }
}

/// Surface moss that wraps down by one block wherever the lower ground is exposed.
pub struct MossSplotch {
  pub replace: BlockFilter,
  pub radius: RangeInclusive<u8>,
  pub avg_per_chunk: f64,
}

impl Placer for MossSplotch {
  fn radius(&self) -> u8 { self.radius.end().saturating_add(2) }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    use std::collections::BTreeSet;

    let radius = rng.range(i32::from(*self.radius.start())..=i32::from(*self.radius.end()));
    let footprint = crate::chunk_placer::Footprint::new(rng, radius);
    let up = Pos::new(0, 1, 0);
    let sides = [Pos::new(-1, 0, 0), Pos::new(1, 0, 0), Pos::new(0, 0, -1), Pos::new(0, 0, 1)];
    let mut moss = BTreeSet::new();

    for dx in -radius..=radius {
      for dz in -radius..=radius {
        if !footprint.contains(dx, dz, rng) { continue; }
        let column = pos + Pos::new(dx, 0, dz);
        let Some(y) = world.surfaces(column).iter().copied().map(i32::from)
          .min_by_key(|y| (y - (pos.y - 1)).abs()) else { continue };
        if !(2..255).contains(&y) || (y - (pos.y - 1)).abs() > radius { continue; }

        let surface = column.with_y(y);
        if !self.replace.contains(world.get(surface)) || world.get(surface + up) != block![air] {
          continue;
        }
        moss.insert(surface);
        for offset in std::iter::once(Pos::new(0, 0, 0)).chain(sides) {
          let edge = surface - up + offset;
          if self.replace.contains(world.get(edge))
            && std::iter::once(up).chain(sides).any(|face| world.get(edge + face) == block![air])
          {
            moss.insert(edge);
          }
        }
      }
    }

    for &ground in &moss {
      world.set(ground, block![rgen:mossy_block]);
    }
    for ground in moss {
      let top = ground + up;
      if world.get(top) == block![air] && rng.range(0..2) == 0 {
        world.set(top, block![rgen:mossy_carpet]);
      }
    }
    Ok(())
  }
}

/// A surface deposit of packed mud with occasional loose stone blocks.
pub struct DriedMudSplotch {
  pub replace: BlockFilter,
  pub radius: RangeInclusive<u8>,
  pub avg_per_chunk: f64,
}

impl Placer for DriedMudSplotch {
  fn radius(&self) -> u8 { *self.radius.end() }
  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let up = Pos::new(0, 1, 0);
    if !self.replace.contains(world.get(pos - up)) || world.get(pos) != block![air] {
      return Err(rgen_world::UndoError);
    }

    let radius = rng.range(i32::from(*self.radius.start())..=i32::from(*self.radius.end()));
    let footprint = crate::chunk_placer::Footprint::new(rng, radius);
    let mut patch = Vec::new();
    for dx in -radius..=radius {
      for dz in -radius..=radius {
        if !footprint.contains(dx, dz, rng) { continue; }
        let column = pos + Pos::new(dx, 0, dz);
        let Some(y) = world.surfaces(column).iter().copied().map(i32::from)
          .min_by_key(|y| (y - (pos.y - 1)).abs()) else { continue };
        if !(1..255).contains(&y) || (y - (pos.y - 1)).abs() > 3 { continue; }
        let ground = column.with_y(y);
        if self.replace.contains(world.get(ground)) && world.get(ground + up) == block![air] {
          patch.push(ground);
        }
      }
    }

    for &ground in &patch {
      world.set(ground, block![rgen:packed_mud]);
    }
    if !patch.is_empty() && rng.range(0..10) == 0 {
      let count = rng.range(1..=2).min(patch.len() as i32);
      for _ in 0..count {
        let index = rng.range(0..patch.len() as i32) as usize;
        let ground = patch.swap_remove(index);
        world.set(ground + up, block![stone]);
      }
    }
    Ok(())
  }
}
