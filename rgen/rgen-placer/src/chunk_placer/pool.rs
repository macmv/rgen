use std::collections::BTreeSet;

use rgen_base::{BlockFilter, BlockState, ChunkPos, ChunkRelPos};

use super::util::{chunk_rng, count};
use crate::{BiomeCachedChunk, ChunkPlacer, Random, Rng};

macro_rules! bool {
  (w) => {
    0
  };
  (b) => {
    1
  };
  (.) => {
    2
  };
}
macro_rules! bools {
  ($($x:tt)*) => {
    [$( bool!($x) ),*]
  };
}

/// A small pond with a stone and moss border.
///
/// Pools never cross a chunk border.
pub struct Pool {
  pub border_types:  BlockFilter,
  pub avg_per_chunk: f64,
  pub moss:          BlockState,
  pub moss_carpet:   BlockState,
  pub temp_filer:    BlockState,
  pub stone:         BlockState,
  pub clay:          BlockState,
}

impl Default for Pool {
  fn default() -> Self {
    Pool {
      border_types:  [block![stone], block![dirt], block![rgen:mossy_cobblestone_rgen]].into(),
      avg_per_chunk: 12.0,
      moss:          block![rgen:mossy_block],
      moss_carpet:   block![rgen:mossy_carpet],
      temp_filer:    block![concrete[12]],
      stone:         block![stone],
      clay:          block![clay],
    }
  }
}

impl ChunkPlacer for Pool {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    let mut rng = chunk_rng(rng, chunk_pos);

    for _ in 0..count(&mut rng, self.avg_per_chunk) {
      // Keep the whole 4x4 pool inside this chunk.
      let column = ChunkRelPos::new(rng.range(0..=12) as u8, 0, rng.range(0..=12) as u8);

      for i in 0..chunk.chunk.surfaces(column).len() {
        // The level of the ground.
        let y = chunk.chunk.surfaces(column)[i] as i32;
        if !chunk.is_active(column.with_y(y)) {
          continue;
        }

        self.place_one(chunk, &mut rng, column.with_y(y));
      }
    }
  }
}

impl Pool {
  fn place_one(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, level_pos: ChunkRelPos) {
    // w = Water
    // b = Border
    // . = Neither
    let pool_types = [
      [bools!(. b . .), bools!(b w b .), bools!(. b w b), bools!(. . b .)],
      [bools!(. . b .), bools!(. b w b), bools!(b w w b), bools!(. b b .)],
      [bools!(. b . .), bools!(b w b .), bools!(b w w b), bools!(. b b .)],
      [bools!(. b . .), bools!(b w b .), bools!(b w b .), bools!(. b . .)],
      [bools!(. b b .), bools!(b w w b), bools!(b w w b), bools!(. b b .)],
      [bools!(. b . .), bools!(b w b .), bools!(. b . .), bools!(. . . .)],
      [bools!(. b b .), bools!(b w w b), bools!(. b b .), bools!(. b . .)],
    ];

    if level_pos.y() + 21 >= 255 || level_pos.y() < 1 {
      return;
    }

    let at = |x: usize, y: i32, z: usize| {
      ChunkRelPos::new(level_pos.x() + x as u8, level_pos.y() + y, level_pos.z() + z as u8)
    };

    // Check to see is on surface
    let pool_map = rng.choose(&pool_types);
    for (x, row) in pool_map.iter().enumerate() {
      for (z, cell) in row.iter().enumerate() {
        if *cell == 0 {
          // water
          if chunk.get(at(x, 1, z)) != BlockState::AIR {
            return;
          }
          if !self.border_types.contains(chunk.get(at(x, -1, z))) {
            return;
          }
        } else if *cell == 1 {
          // land
          if !self.border_types.contains(chunk.get(at(x, 0, z))) {
            return;
          }
          if !self.border_types.contains(chunk.get(at(x, -1, z))) {
            return;
          }
          if chunk.get(at(x, 1, z)) != BlockState::AIR && rng.range(0..=8) == 0 {
            return;
          }
        }
      }
    }

    // Build pool
    for (x, row) in pool_map.iter().enumerate() {
      for (z, cell) in row.iter().enumerate() {
        if *cell == 0 {
          // water
          chunk.set(at(x, 0, z), block![water]);
          if rng.range(0..=1) == 0 {
            chunk.set(at(x, -1, z), self.clay);
          }
        } else if *cell == 1 {
          // border
          if rng.range(0..=5) == 0 {
            chunk.set(at(x, 0, z), self.moss);
            if rng.range(0..=2) == 0 && chunk.get(at(x, 1, z)) == BlockState::AIR {
              chunk.set(at(x, 1, z), self.moss_carpet);
            }
          } else {
            chunk.set(at(x, 0, z), self.stone);
          }
          if rng.range(0..=8) == 0 && chunk.get(at(x, 1, z)) == BlockState::AIR {
            chunk.set(at(x, 1, z), self.moss_carpet);
          }
        }
      }
    }
  }
}

/// One-block-deep pools containing one to three water blocks.
pub struct BogPools {
  pub lining:        Option<BlockState>,
  pub ground:        BlockFilter,
  pub avg_per_chunk: f64,
}

impl ChunkPlacer for BogPools {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    let mut rng = chunk_rng(rng, chunk_pos);
    for _ in 0..count(&mut rng, self.avg_per_chunk) {
      let x = rng.range(2..=13);
      let z = rng.range(2..=13);
      let column = ChunkRelPos::new(x as u8, 0, z as u8);
      let Some(&height) = chunk.chunk.surfaces(column).first() else { continue };
      let y = i32::from(height);
      if !(2..255).contains(&y) {
        continue;
      }
      let mut directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];
      rng.shuffle(&mut directions);
      let size = rng.range(1..=3) as usize;
      let footprint = [(0, 0), directions[0], directions[1]];
      let at = |dx, dz, dy| ChunkRelPos::new((x + dx) as u8, y + dy, (z + dz) as u8);

      // Validate the entire footprint and its same-height banks before writing
      // water.
      if !footprint[..size].iter().all(|&(dx, dz)| {
        let surface = at(dx, dz, 0);
        let bed = at(dx, dz, -1);
        chunk.is_active(surface)
          && chunk.is_active(bed)
          && self.ground.contains(chunk.get(surface))
          && self.ground.contains(chunk.get(bed))
          && self.ground.contains(chunk.get(at(dx, dz, -2)))
          && self.ground.contains(chunk.get(at(dx, dz, -2)))
          && chunk.get(at(dx, dz, 1)) == block![air]
          && directions
            .iter()
            .all(|&(sx, sz)| self.ground.contains(chunk.get(at(dx + sx, dz + sz, 0))))
      }) {
        continue;
      }

      for (i, &(dx, dz)) in footprint[..size].iter().enumerate() {
        if let Some(lining) = self.lining {
          chunk.set(at(dx, dz, -1), lining);
          for (sx, sz) in directions {
            let bank = at(dx + sx, dz + sz, 0);
            if !footprint[..size].contains(&(dx + sx, dz + sz)) && chunk.is_active(bank) {
              chunk.set(bank, lining);
            }
          }
          chunk.set(at(dx, dz, 0), block![water]);
          continue;
        }
        // Multi-block pools always show both bed materials.
        let clay = if size == 1 { rng.range(0..2) == 0 } else { i == 0 };
        chunk.set(at(dx, dz, -1), if clay { block![clay] } else { block![gravel] });
        chunk.set(at(dx, dz, 0), block![water]);
      }
    }
  }
}

/// A shallow pool with a tapered, irregular shoreline and a mud bed.
pub struct MudPools {
  pub ground: BlockFilter,
  pub avg_per_chunk: f64,
}

impl ChunkPlacer for MudPools {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    let mut rng = chunk_rng(rng, chunk_pos);
    for _ in 0..count(&mut rng, self.avg_per_chunk) {
      let x = rng.range(4..=12);
      let z = rng.range(4..=12);
      let length = rng.range(5..=6);
      let transpose = rng.range(0..2) == 0;
      let reflect = if rng.range(0..2) == 0 { 1 } else { -1 };

      // A continuous centerline joins the uneven banks. Taper both ends and
      // keep one broad middle row so the pool cannot become a rectangular strip.
      let mut water = BTreeSet::new();
      for row in 0..length {
        let (left, right) = if row == 0 || row == length - 1 {
          *rng.choose(&[(0, 0), (-1, 0), (0, 1)])
        } else if row == length / 2 {
          (-1, 2)
        } else {
          (rng.range(-1..=0), rng.range(1..=2))
        };
        for side in left..=right {
          let along = row - length / 2;
          let cross = side * reflect;
          water.insert(if transpose { (cross, along) } else { (along, cross) });
        }
      }
      let mut banks = BTreeSet::new();
      for &(dx, dz) in &water {
        for (sx, sz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
          let bank = (dx + sx, dz + sz);
          if !water.contains(&bank) { banks.insert(bank); }
        }
      }

      let Some(&height) = chunk.chunk.surfaces(ChunkRelPos::new(x as u8, 0, z as u8)).first() else { continue };
      let y = i32::from(height);
      if !(2..255).contains(&y) { continue; }

      let at = |dx, dz, dy| ChunkRelPos::new((x + dx) as u8, y + dy, (z + dz) as u8);
      if !water.iter().chain(&banks).all(|&(dx, dz)| {
        let surface = at(dx, dz, 0);
        chunk.is_surface_active(surface)
          && self.ground.contains(chunk.get(surface))
          && self.ground.contains(chunk.get(at(dx, dz, -1)))
          && chunk.get(at(dx, dz, 1)) == block![air]
      }) { continue; }

      for (dx, dz) in banks {
        chunk.set(at(dx, dz, 0), block![rgen:mud]);
      }
      for (dx, dz) in water {
        chunk.set(at(dx, dz, -1), block![rgen:mud]);
        chunk.set(at(dx, dz, 0), block![water]);
      }
    }
  }
}
