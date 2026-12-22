use rgen_base::{BlockFilter, BlockState, ChunkPos, ChunkRelPos};

use super::util::{chunk_rng, count};
use crate::{BiomeCachedChunk, ChunkPlacer, IcingPlacer, Random, Rng};

const ARMS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
const CORNERS: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];

fn rotate((x, z): (i32, i32), turns: i32) -> (i32, i32) {
  match turns {
    0 => (x, z),
    1 => (-z, x),
    2 => (-x, -z),
    _ => (z, -x),
  }
}

pub struct RockFormation {
  pub ground:        BlockFilter,
  pub materials:     Vec<BlockState>,
  pub avg_per_chunk: f64,
}

impl ChunkPlacer for RockFormation {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    if self.materials.is_empty() {
      return;
    }
    let mut rng = chunk_rng(rng, chunk_pos);
    for _ in 0..count(&mut rng, self.avg_per_chunk) {
      let x = rng.range(2..=13);
      let z = rng.range(2..=13);
      let turns = rng.range(0..4);
      let mut footprint = Vec::with_capacity(18);
      for center in 0..=1 {
        footprint.push((center, 0));
        for (dx, dz) in ARMS {
          if rng.range(0..10) != 0 {
            footprint.push((center + dx, dz));
          }
        }
        for (dx, dz) in CORNERS {
          if rng.range(0..10) == 0 {
            footprint.push((center + dx, dz));
          }
        }
      }
      footprint.sort_unstable();
      footprint.dedup();
      for offset in footprint {
        let (dx, dz) = rotate(offset, turns);
        let column = ChunkRelPos::new((x + dx) as u8, 0, (z + dz) as u8);
        let Some(&height) = chunk.chunk.surfaces(column).first() else { continue };
        let y = i32::from(height);
        let ground = column.with_y(y);
        let lower = column.with_y(y + 1);
        if y >= 255
          || !chunk.is_active(ground)
          || !self.ground.contains(chunk.get(ground))
          || chunk.get(lower) != block![air]
        {
          continue;
        }
        chunk.set(lower, *rng.choose(&self.materials));
        let upper = column.with_y(y + 2);
        if y < 254 && (offset == (0, 0) || rng.range(0..10) == 0) && chunk.get(upper) == block![air]
        {
          chunk.set(upper, *rng.choose(&self.materials));
        }
      }
    }
  }
}

pub struct ShorePools {
  pub ground:        BlockFilter,
  pub fill:          BlockState,
  pub avg_per_chunk: f64,
}

impl ChunkPlacer for ShorePools {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    let mut rng = chunk_rng(rng, chunk_pos);
    let shapes: [&[(i32, i32)]; 4] =
      [&[(0, 0)], &[(0, 0), (1, 0)], &[(0, 0), (0, 1), (1, 1)], &[(-1, 0), (0, 0), (1, 0)]];
    for _ in 0..count(&mut rng, self.avg_per_chunk) {
      let x = rng.range(2..=13);
      let z = rng.range(2..=13);
      let column = ChunkRelPos::new(x as u8, 0, z as u8);
      let Some(&height) = chunk.chunk.surfaces(column).first() else { continue };
      let y = i32::from(height);
      if !(1..255).contains(&y) {
        continue;
      }
      let turns = rng.range(0..4);
      let cells: Vec<_> = rng.choose(&shapes).iter().map(|&p| rotate(p, turns)).collect();
      let at = |dx, dz, dy| ChunkRelPos::new((x + dx) as u8, y + dy, (z + dz) as u8);
      if !cells.iter().all(|&(dx, dz)| {
        let cell = at(dx, dz, 0);
        chunk.is_active(cell)
          && self.ground.contains(chunk.get(cell))
          && self.ground.contains(chunk.get(at(dx, dz, -1)))
          && chunk.get(at(dx, dz, 1)) == block![air]
          && ARMS.iter().all(|&(sx, sz)| {
            let side = chunk.get(at(dx + sx, dz + sz, 0));
            self.ground.contains(side) || side == self.fill
          })
      }) {
        continue;
      }
      for (dx, dz) in cells {
        chunk.set(at(dx, dz, 0), self.fill);
      }
    }
  }
}

/// Mix stone into the gravel immediately beneath a gravel shore.
pub struct GravelShoreSubsurface;

impl ChunkPlacer for GravelShoreSubsurface {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    let mut rng = chunk_rng(rng, chunk_pos);
    for x in 0..16 {
      for z in 0..16 {
        let column = ChunkRelPos::new(x, 0, z);
        let Some(&height) = chunk.chunk.surfaces(column).first() else { continue };
        let y = i32::from(height);
        let surface = column.with_y(y);
        if !chunk.is_active(surface) || chunk.get(surface) != block![gravel] {
          continue;
        }
        for depth in 1..=3.min(y - 1) {
          let at = column.with_y(y - depth);
          if chunk.get(at) != block![gravel] {
            break;
          }
          if rng.range(0..2) == 0 {
            chunk.set(at, block![stone]);
          }
        }
      }
    }
  }
}

/// Decorate the actual grass patches after shore features have been placed.
pub struct ShoreGrass;

impl IcingPlacer for ShoreGrass {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    let mut rng = chunk_rng(rng, chunk_pos);
    for x in 0..16 {
      for z in 0..16 {
        let column = ChunkRelPos::new(x, 0, z);
        let Some(&height) = chunk.chunk.surfaces(column).first() else { continue };
        let y = i32::from(height);
        let ground = column.with_y(y);
        let plant = column.with_y(y + 1);
        if y >= 255
          || !chunk.is_active(ground)
          || chunk.get(ground) != block![grass]
          || chunk.get(plant) != block![air]
        {
          continue;
        }
        match rng.range(0..5) {
          0 | 1 => chunk.set(plant, block![tallgrass[type = "tall_grass"]]),
          2 if y < 254 && chunk.get(column.with_y(y + 2)) == block![air] => {
            chunk.set(plant, block![double_plant[variant = "double_grass", half = "lower"]]);
            chunk.set(column.with_y(y + 2), block![double_plant[half = "upper"]]);
          }
          _ => {}
        }
      }
    }
  }
}
