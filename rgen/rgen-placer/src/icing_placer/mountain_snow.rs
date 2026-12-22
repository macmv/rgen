use rgen_base::{BlockFilter, ChunkPos, ChunkRelPos};

use crate::{
  BiomeCachedChunk, IcingPlacer, Random, Rng,
  chunk_placer::util::{chunk_rng, count},
};

pub struct ScatteredMountainSnow {
  pub solid_ground:  BlockFilter,
  pub avg_per_chunk: f64,
}

impl IcingPlacer for ScatteredMountainSnow {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    let mut rng = chunk_rng(rng, chunk_pos);
    for _ in 0..count(&mut rng, self.avg_per_chunk) {
      let x = rng.range(1..=14);
      let z = rng.range(1..=14);
      let column = ChunkRelPos::new(x as u8, 0, z as u8);
      let Some(height) = chunk.chunk.surfaces(column).iter().copied().max() else { continue };
      let y = i32::from(height);
      let ground = column.with_y(y);
      if y > 253 || !chunk.is_active(ground) || !self.solid_ground.contains(chunk.get(ground)) {
        continue;
      }
      let has_side = [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().any(|(dx, dz)| {
        let neighbor = ChunkRelPos::new((x + dx) as u8, y + 1, (z + dz) as u8);
        self.solid_ground.contains(chunk.get(neighbor))
      });
      if has_side && (y + 1..=255).all(|above| chunk.get(column.with_y(above)) == block![air]) {
        chunk.set(column.with_y(y + 1), block![snow]);
        chunk.set(column.with_y(y + 2), block![snow_layer[layers = 1]]);
      }
    }
  }
}
