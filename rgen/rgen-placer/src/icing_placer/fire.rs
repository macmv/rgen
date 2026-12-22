use rgen_base::{BlockFilter, ChunkPos, ChunkRelPos};

use crate::{
  BiomeCachedChunk, IcingPlacer, Random, Rng,
  chunk_placer::util::{chunk_rng, count},
};

/// Places a single fire after trees and other features have been generated.
pub struct Fire {
  pub place_above:   BlockFilter,
  pub hazards:       BlockFilter,
  pub avg_per_chunk: f64,
}

impl IcingPlacer for Fire {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    const CLEARANCE: i32 = 5;
    let mut rng = chunk_rng(rng, chunk_pos);
    for _ in 0..count(&mut rng, self.avg_per_chunk) {
      for _ in 0..8 {
        // Stay far enough from the chunk edge to inspect the entire clearance
        // area.
        let x = rng.range(CLEARANCE..16 - CLEARANCE);
        let z = rng.range(CLEARANCE..16 - CLEARANCE);
        let column = ChunkRelPos::new(x as u8, 0, z as u8);
        let Some(&surface) = chunk.chunk.surfaces(column).first() else { continue };
        let ground = column.with_y(i32::from(surface));
        let fire = ground.with_y(ground.y() + 1);
        if fire.y() > 255
          || !chunk.is_surface_active(ground)
          || !self.place_above.contains(chunk.get(ground))
          || chunk.get(fire) != block![air]
        {
          continue;
        }

        let min_y = (fire.y() - CLEARANCE).max(0);
        let max_y = (fire.y() + CLEARANCE).min(255);
        let danger = (x - CLEARANCE..=x + CLEARANCE).any(|nx| {
          (z - CLEARANCE..=z + CLEARANCE).any(|nz| {
            (min_y..=max_y)
              .any(|y| self.hazards.contains(chunk.get(ChunkRelPos::new(nx as u8, y, nz as u8))))
          })
        });
        if !danger {
          chunk.set(fire, block![fire]);
          break;
        }
      }
    }
  }
}
