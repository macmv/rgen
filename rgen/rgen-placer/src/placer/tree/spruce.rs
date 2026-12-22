use rgen_base::{BlockFilter, BlockState, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng};

#[derive(Default)]
pub enum SpruceStyle {
  #[default]
  Rgen,
  Standard,
}

pub struct SpruceTree {
  pub place_above:     BlockFilter,
  pub avg_per_chunk:   f64,
  pub trunk:           BlockState,
  pub leaves:          BlockState,
  pub style:           SpruceStyle,
  pub scatter_needles: bool,
}

impl Default for SpruceTree {
  fn default() -> Self {
    Self {
      place_above:     [block![grass], block![dirt]].into(),
      avg_per_chunk:   1.0,
      trunk:           block![log[variant = "spruce", axis = "y"]],
      leaves:          block![leaves[variant = "spruce", check_decay = false, decayable = true]],
      style:           SpruceStyle::Rgen,
      scatter_needles: false,
    }
  }
}

impl Placer for SpruceTree {
  fn radius(&self) -> u8 { 3 }

  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    let log = self.trunk;
    let leaves = self.leaves;
    let layers = match self.style {
      SpruceStyle::Rgen => rgen_layers(rng, log, leaves),
      SpruceStyle::Standard => standard_layers(rng, log, leaves),
    };

    if pos.y < 1
      || pos.y + layers.len() as i32 > 256
      || !self.place_above.contains(world.get(pos + Pos::new(0, -1, 0)))
    {
      return Err(UndoError);
    }

    for x in -1..=1 {
      for z in -1..=1 {
        if world.get(pos + Pos::new(x, 0, z)) == log {
          return Err(UndoError);
        }
      }
    }

    let mut canopy = [[None; 7]; 7];
    for (y, layer) in layers.iter().enumerate() {
      let center = pos + Pos::new(0, y as i32, 0);
      if world.get(center) != block![air] {
        return Err(UndoError);
      }
      for x in -layer.radius..=layer.radius {
        for z in -layer.radius..=layer.radius {
          if (x == 0 && z == 0)
            || (layer.radius > 0 && x.abs() == layer.radius && z.abs() == layer.radius)
          {
            continue;
          }
          let leaf_pos = center + Pos::new(x, 0, z);
          if world.get(leaf_pos) == block![air] {
            world.set(leaf_pos, leaves);
            if self.scatter_needles {
              canopy[(x + 3) as usize][(z + 3) as usize].get_or_insert(y as i32);
            }
          }
        }
      }
      if let Some(state) = layer.center {
        world.set(center, state);
      }
    }

    if self.scatter_needles {
      super::seasonal::scatter_needles(
        world,
        rng,
        pos,
        &self.place_above,
        canopy,
        block![rgen:spruce_leaf_litter],
      );
    }
    Ok(())
  }
}

#[derive(Clone, Copy)]
struct Layer {
  radius: i32,
  center: Option<BlockState>,
}

impl Layer {
  fn new(radius: i32, center: BlockState) -> Self { Self { radius, center: Some(center) } }
}

fn rgen_layers(rng: &mut Rng, log: BlockState, leaves: BlockState) -> Vec<Layer> {
  let bare = if rng.range(0..4) == 0 { 1 } else { 2 };
  let mut layers = vec![Layer::new(0, log); bare];

  if rng.range(0..100) < 18 {
    for radius in [3, 2, 1, 2, 1] {
      layers.push(Layer::new(radius, log));
    }
  } else {
    let rings = match rng.range(0..100) {
      0..=14 => 1,
      15..=49 => 2,
      _ => 3,
    };
    if rings == 1 || rng.range(0..100) < 15 {
      layers.push(Layer::new(1, log));
    }
    for _ in 0..rings {
      layers.extend([Layer::new(2, log), Layer::new(1, log)]);
    }
  }

  let leaf = Layer::new(0, leaves);
  let plus = Layer::new(1, leaves);
  match rng.range(0..4) {
    0 => {
      // Rook replaces the last body log.
      layers.last_mut().unwrap().center = Some(leaves);
      layers.extend([leaf, plus]);
    }
    1 => layers.extend([leaf, plus]),
    2 => layers.extend([Layer::new(0, log), Layer { radius: 1, center: None }, leaf]),
    _ => layers.extend([Layer::new(0, log), plus, leaf]),
  }
  layers
}

fn standard_layers(rng: &mut Rng, log: BlockState, leaves: BlockState) -> Vec<Layer> {
  let height = rng.range(6..=9) as usize;
  let bare = rng.range(1..=2) as usize;
  let max_radius = rng.range(2..=3);
  let mut radius = rng.range(0..=1);
  let mut radius_limit = 1;
  let mut reset_radius = 0;
  let mut layers = vec![Layer::new(0, log); height + 1];

  // Vanilla spruce widens its crown downward in a series of tiers.
  for y in (bare..=height).rev() {
    layers[y] = Layer::new(radius, leaves);
    if radius >= radius_limit {
      radius = reset_radius;
      reset_radius = 1;
      radius_limit = (radius_limit + 1).min(max_radius);
    } else {
      radius += 1;
    }
  }
  let trunk_height = height - rng.range(0..=2) as usize;
  for layer in &mut layers[..trunk_height] {
    layer.center = Some(log);
  }
  layers
}
