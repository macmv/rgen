use rgen_base::{BlockFilter, BlockState, Pos};
use rgen_world::{PartialWorld, UndoError};

use crate::{Placer, Random, Result, Rng};

// Each frond faces positive Z before rotation. Spaces and start markers are
// empty.
const FRONDS: &[&[&str]] = &[
  &[" 2 1", "22*110", " 2 10000", "    0 0"],
  &["   s", "  s s", "   2", "   22", "  22", "  1*2", " 11", "0&1", " 00", "00"],
  &["   s", "  s s", "  22", "   22", "  22", "   *2", "  11", "  011", " 00", "  00"],
  &["   s", "  s s", "   2", "  22", "   22", "   *", "  11", "   11", "  00", "   0"],
];

// The red marker aligns the independently sized tables on the trunk center.
const UPPER_CROWN: &[&[&str]] = &[
  &[
    "BWBWBWBRBWBWBW",
    "WBWBWBWBWBWBWB",
    "BWBWBWBWBWBWBW",
    "WBOBWBWBWBWBWB",
    "OOOWBWBWBWBWBW",
    "WOWBWBWBWBWBWB",
    "BWBWBWBWBWBWGW",
    "WBWBWBWBWBWBGG",
  ],
  &[
    "WPPBWBWBWBWBW",
    "PPBWBWBWBWBWC",
    "WPWBWBWBWBWCC",
    "BWBWBWBWBWBCB",
    "WBWBWBWBWBWBW",
    "BWBWBWCCBWBWB",
    "WBWBPPCBWBWBW",
    "BWBWBRBWBWBWB",
    "WBWBOGGBWBWBW",
    "OWBWBWGGBWBWB",
    "OOOBWBWBWBWBW",
    "BWBWBWBWBGBWB",
    "WBWBWBWBGGGGW",
    "BWBWBWBWGWGWB",
  ],
  &[
    "WPPBWBWBWBCB",
    "PPPWPWBWCWCC",
    "WBPPWBWBCCCC",
    "BPBPPWBCCWCW",
    "WBWBPPWBCBWB",
    "BWOOBRBWBWBW",
    "WBWOOBWBWBWB",
    "BWOOBWBGBGBW",
    "WBOOOBGGGBWB",
    "BWBOBWBWGGGW",
    "WBWBWBWBGBWB",
  ],
];

fn rotate_leaf(origin: Pos, x: i32, y: i32, z: i32, rotation: i32) -> Pos {
  let (x, z) = match rotation.rem_euclid(4) {
    0 => (x, z),
    1 => (-z, x),
    2 => (-x, -z),
    _ => (z, -x),
  };
  origin + Pos::new(x, y, z)
}

pub struct PalmTree {
  pub place_above:   BlockFilter,
  pub trunk:         BlockState,
  pub leaves:        BlockState,
  pub avg_per_chunk: f64,
  pub extra_vines:   bool,
}

impl Default for PalmTree {
  fn default() -> Self {
    PalmTree {
      avg_per_chunk: 2.0,
      extra_vines:   false,
      place_above:   block![sand].into(),
      trunk:         block![rgen:log[variant = "palm", axis = "y"]],
      leaves:        block![rgen:leaves[variant = "palm", check_decay = false, decayable = false]],
    }
  }
}

impl Placer for PalmTree {
  fn radius(&self) -> u8 { 14 }

  fn avg_per_chunk(&self) -> f64 { self.avg_per_chunk }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, mut pos: Pos) -> Result {
    let height = rng.range(8..=13);

    if pos.y + height + 2 >= 255 || pos.y <= 1 {
      return Err(UndoError);
    }

    let below_pos = pos + Pos::new(0, -1, 0);
    if !self.place_above.contains(world.get(below_pos)) || world.get(pos) != block![air] {
      return Err(UndoError);
    }

    let origin = pos;
    let mut trunk = Vec::new();
    let mut crown = Vec::new();
    let sway_x: f64 = rng.range(-1.0..=1.0);
    let sway_z: f64 = rng.range(-1.0..=1.0);
    let mut x = 0.0_f64;
    let mut z = 0.0_f64;
    for y in 0..height {
      if y < height - 2 {
        x += sway_x * (1.0 - y as f64 / height as f64);
        z += sway_z * (1.0 - y as f64 / height as f64);
      }

      trunk.push(pos);
      let next_x = origin.x + x.round() as i32;
      let next_z = origin.z + z.round() as i32;
      while pos.x != next_x {
        pos.x += (next_x - pos.x).signum();
        trunk.push(pos);
      }
      while pos.z != next_z {
        pos.z += (next_z - pos.z).signum();
        trunk.push(pos);
      }
      pos.y += 1;
    }

    // Layer 0 is the lower of the two straight trunk blocks at the crown.
    let crown_base = pos - Pos::new(0, 2, 0);
    let across = if sway_x.abs() > sway_z.abs() { Pos::new(0, 0, 1) } else { Pos::new(1, 0, 0) };
    crown.extend([crown_base + across, crown_base - across]);
    for x in -1..=1 {
      for z in -1..=1 {
        if x != 0 || z != 0 {
          crown.push(crown_base + Pos::new(x, 1, z));
        }
        crown.push(crown_base + Pos::new(x, 2, z));
      }
    }
    crown.push(crown_base + Pos::new(0, 3, 0));

    let fan_rotation = rng.range(0..4);
    for (kind, rows) in FRONDS.iter().enumerate() {
      let rotation = fan_rotation + kind as i32;
      let (center_x, center_z) = if kind == 0 { (2, -1) } else { (3, 1) };
      if kind == 0 {
        for (layer, center) in [(2, 2), (1, 4)] {
          for (x, z) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            crown.push(rotate_leaf(crown_base, x, layer, center + z, rotation));
          }
        }
      }
      for (row, cells) in rows.iter().enumerate() {
        for (col, cell) in cells.bytes().enumerate() {
          let layers: &[i32] = match cell {
            b'0' => &[0],
            b'1' => &[1],
            b'2' => &[2],
            b'*' => &[1, 2],
            b'&' => &[0, 1],
            _ => continue,
          };
          for &y in layers {
            crown.push(rotate_leaf(
              crown_base,
              col as i32 - center_x,
              y,
              row as i32 - center_z,
              rotation,
            ));
          }
        }
      }
    }

    let upper_rotation = rng.range(0..4);
    for (layer, rows) in UPPER_CROWN.iter().enumerate() {
      let (center_x, center_z) = [(7, 0), (5, 7), (5, 5)][layer];
      for (row, cells) in rows.iter().enumerate() {
        for (col, cell) in cells.bytes().enumerate() {
          if matches!(cell, b'P' | b'C' | b'O' | b'G' | b'R') {
            crown.push(rotate_leaf(
              crown_base,
              col as i32 - center_x,
              layer as i32 + 2,
              row as i32 - center_z,
              upper_rotation,
            ));
          }
        }
      }
    }

    if trunk.iter().chain(&crown).any(|&p| world.get(p) != block![air]) {
      return Err(UndoError);
    }
    for &p in &crown {
      world.set(p, self.leaves);
    }
    for &p in &trunk {
      world.set(p, self.trunk);
    }

    if self.extra_vines {
      super::basic::hang_jungle_vines(world, rng, &crown, self.leaves);
      for (offset, attachment) in [
        (Pos::new(1, 0, 0), "west"),
        (Pos::new(-1, 0, 0), "east"),
        (Pos::new(0, 0, 1), "north"),
        (Pos::new(0, 0, -1), "south"),
      ] {
        let start = origin.y + rng.range(1..=3);
        let end = start + rng.range(3..=7);
        let mut vine =
          block![vine[east = false, west = false, north = false, south = false, up = false]];
        vine.set_prop(attachment, true);
        for &support in &trunk {
          let target = support + offset;
          if (start..=end).contains(&support.y) && world.get(target) == block![air] {
            world.set(target, vine);
          }
        }
      }
    }
    Ok(())
  }
}

pub struct SandPatchPalmTree(pub PalmTree);

impl Placer for SandPatchPalmTree {
  fn radius(&self) -> u8 { self.0.radius() }
  fn avg_per_chunk(&self) -> f64 { self.0.avg_per_chunk() }

  fn place(&self, world: &mut PartialWorld, rng: &mut Rng, pos: Pos) -> Result {
    if !self.0.place_above.contains(world.get(pos + Pos::new(0, -1, 0))) {
      return Err(UndoError);
    }
    self.0.place(world, rng, pos)?;
    for dx in -2_i32..=2 {
      for dz in -2_i32..=2 {
        if dx.abs() + dz.abs() > 2 && rng.range(0..3) != 0 { continue; }
        let soil = pos + Pos::new(dx, -1, dz);
        if self.0.place_above.contains(world.get(soil))
          && ((dx == 0 && dz == 0) || world.get(soil + Pos::new(0, 1, 0)) == block![air]) {
          world.set(soil, block![sand]);
        }
      }
    }
    Ok(())
  }
}
