use rgen_base::{BlockFilter, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng};

pub struct FirTree {
  pub place_above:     BlockFilter,
  pub avg_per_chunk:   f64,
  pub scatter_needles: bool,
}

const CARDINALS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

impl Placer for FirTree {
  fn radius(&self) -> u8 { 3 }

  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    if pos.y < 1 || !self.place_above.contains(world.get(pos + Pos::new(0, -1, 0))) {
      return Err(UndoError);
    }

    let log = block![rgen:log[variant = "fir", axis = "y"]];
    let leaves = block![rgen:leaves[variant = "fir", check_decay = false, decayable = true]];
    let layers = fir_layers(rng);
    if pos.y + layers.len() as i32 > 256 {
      return Err(UndoError);
    }

    for x in -1..=1 {
      for z in -1..=1 {
        if world.get(pos + Pos::new(x, 0, z)) == log {
          return Err(UndoError);
        }
      }
    }
    for y in 0..layers.len() as i32 {
      if world.get(pos + Pos::new(0, y, 0)) != block![air] {
        return Err(UndoError);
      }
    }

    let mut canopy = [[None; 7]; 7];
    for (y, layer) in layers.into_iter().enumerate() {
      let center = pos + Pos::new(0, y as i32, 0);
      world.set(center, if layer.log_core { log } else { leaves });
      for (x, z) in layer.arms {
        let at = center + Pos::new(x, 0, z);
        if world.get(at) == block![air] {
          world.set(at, leaves);
          if self.scatter_needles {
            canopy[(x + 3) as usize][(z + 3) as usize].get_or_insert(y as i32);
          }
        }
      }
    }
    if self.scatter_needles {
      super::seasonal::scatter_needles(
        world,
        rng,
        pos,
        &self.place_above,
        canopy,
        block![rgen:fir_leaf_litter],
      );
    }
    Ok(())
  }
}

#[derive(Clone)]
struct Layer {
  log_core: bool,
  arms:     Vec<(i32, i32)>,
}

impl Layer {
  fn square(radius: i32, cut_corners: bool) -> Self {
    let mut arms = Vec::new();
    for x in -radius..=radius {
      for z in -radius..=radius {
        if (x != 0 || z != 0) && !(cut_corners && x.abs() == radius && z.abs() == radius) {
          arms.push((x, z));
        }
      }
    }
    Self { log_core: true, arms }
  }

  fn plus(rng: &mut Rng, log_core: bool, arm_chance: i32) -> Self {
    let arms = CARDINALS.into_iter().filter(|_| rng.range(0..100) < arm_chance).collect();
    Self { log_core, arms }
  }

  fn extend_tips(&mut self, distance: i32) {
    self.arms.extend(CARDINALS.map(|(x, z)| (x * distance, z * distance)));
  }
}

fn fir_layers(rng: &mut Rng) -> Vec<Layer> {
  let trunk = Layer { log_core: true, arms: Vec::new() };
  let bare_height = if rng.range(0..4) == 0 { 1 } else { 2 };
  let bare_gaps = rng.range(0..100) < 15;
  let mut layers = vec![trunk.clone(); bare_height];

  if rng.range(0..100) < 30 {
    let mut base = Layer::square(2, false);
    for offset in -1..=1 {
      base.arms.extend([(offset, -3), (offset, 3), (-3, offset), (3, offset)]);
    }
    layers.push(base);
  }
  let rings = match rng.range(0..100) {
    0..=14 => 2,
    15..=54 => 3,
    55..=89 => 4,
    _ => 5,
  };
  for _ in 0..rings {
    layers.push(Layer::square(2, true));
    layers.push(if bare_gaps { trunk.clone() } else { Layer::plus(rng, true, 15) });
  }

  let leaf = Layer { log_core: false, arms: Vec::new() };
  let mut crown_base = Layer::square(1, false);
  let extra_tip_chance = if rng.range(0..2) == 0 {
    layers.push(crown_base);
    layers.push(Layer::plus(rng, false, 70));
    15
  } else {
    crown_base.extend_tips(2);
    layers.push(crown_base);
    layers.push(Layer::plus(rng, false, 100));
    layers.push(Layer::plus(rng, false, 20));
    10
  };
  layers.push(leaf.clone());
  if rng.range(0..100) < extra_tip_chance {
    layers.push(leaf);
  }
  layers
}
