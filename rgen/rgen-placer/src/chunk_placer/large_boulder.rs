use rgen_base::{BlockFilter, BlockState, ChunkPos, ChunkRelPos};

use super::util::{chunk_rng, count};
use crate::{BiomeCachedChunk, ChunkPlacer, Random, Rng};

/// A partly buried boulder with uneven sides and a rounded crown.
pub struct LargeBoulder {
  pub ground: BlockFilter,
  pub materials: Vec<BlockState>,
  pub avg_per_chunk: f64,
}

impl ChunkPlacer for LargeBoulder {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    if self.materials.is_empty() {
      return;
    }
    let mut rng = chunk_rng(rng, chunk_pos);
    for _ in 0..count(&mut rng, self.avg_per_chunk) {
      let x = rng.range(4..=11);
      let z = rng.range(4..=11);
      let column = ChunkRelPos::new(x as u8, 0, z as u8);
      let Some(&height) = chunk.chunk.surfaces(column).first() else { continue };
      let y = i32::from(height);
      let ground = column.with_y(y);
      if !(1..=251).contains(&y)
        || !chunk.is_active(ground)
        || !self.ground.contains(chunk.get(ground))
        || chunk.get(column.with_y(y + 1)) != block![air]
      {
        continue;
      }

      let radius_x = rng.range(2..=4);
      let radius_z = rng.range(2..=4);
      let height = rng.range(3..=5);
      let mut rock = Vec::new();
      for dx in -radius_x..=radius_x {
        for dz in -radius_z..=radius_z {
          let base = ChunkRelPos::new((x + dx) as u8, y, (z + dz) as u8);
          let edge = (f64::from(dx) / f64::from(radius_x)).powi(2)
            + (f64::from(dz) / f64::from(radius_z)).powi(2);
          let roughness = rng.range(0.85..1.15);
          for dy in 0..height {
            let rise = f64::from(dy) / f64::from(height - 1);
            if edge + rise * rise <= roughness || (dx == 0 && dz == 0) {
              rock.push(base.with_y(y + dy));
            }
          }
        }
      }

      if !rock.iter().all(|&pos| {
        chunk.is_active(pos.with_y(y))
          && (chunk.get(pos) == block![air]
            || (pos.y() == y && self.ground.contains(chunk.get(pos))))
      }) {
        continue;
      }
      for pos in rock {
        chunk.set(pos, *rng.choose(&self.materials));
      }
    }
  }
}
