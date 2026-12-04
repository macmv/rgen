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
      let mut columns = Vec::new();
      for dx in -radius_x..=radius_x {
        for dz in -radius_z..=radius_z {
          let edge = (f64::from(dx) / f64::from(radius_x)).powi(2)
            + (f64::from(dz) / f64::from(radius_z)).powi(2);
          let roughness = rng.range(0.85..1.15);
          if edge > roughness {
            continue;
          }
          let base = ChunkRelPos::new((x + dx) as u8, y, (z + dz) as u8);
          let top = (0..height).rev().find(|&dy| {
            let rise = f64::from(dy) / f64::from(height - 1);
            edge + rise * rise <= roughness || (dx == 0 && dz == 0)
          }).unwrap_or(0);
          let Some(&surface) = chunk.chunk.surfaces(base).first() else { continue };
          let surface = i32::from(surface);
          columns.push((dx, dz, base, surface, top));
        }
      }

      // Follow hillsides down by at most three blocks. Steeper drops count as
      // unsupported, so most of the original footprint must still meet land.
      let supported = |base: ChunkRelPos, surface: i32| {
        surface >= y - 3
          && chunk.is_surface_active(base)
          && self.ground.contains(chunk.get(base.with_y(surface)))
      };
      let contact = columns.iter().filter(|&&(_, _, base, surface, _)| supported(base, surface)).count();
      if contact * 3 < columns.len() * 2 {
        continue;
      }

      let mut rock = Vec::new();
      let mut obstructed = false;
      for &(dx, dz, base, surface, top) in &columns {
        if !chunk.is_surface_active(base) {
          continue;
        }
        let top = y + top;
        let bottom = if supported(base, surface) {
          // Bury the base on the uphill side. Extend it down to the ground
          // on the downhill side without moving the rounded crown.
          if surface >= top {
            continue;
          }
          surface
        } else {
          // Keep only a thin, rounded lip next to rock that continues into
          // the hillside. The rest of the cliff-facing footprint is trimmed.
          if top < y + 2 || !columns.iter().any(|&(nx, nz, neighbor, ground, cap)| {
            (nx - dx).abs() + (nz - dz).abs() == 1
              && supported(neighbor, ground)
              && y + cap >= top
          }) {
            continue;
          }
          y + 2
        };

        for block_y in bottom..=top {
          let at = base.with_y(block_y);
          let current = chunk.get(at);
          if current == block![air] || (block_y == surface && self.ground.contains(current)) {
            rock.push(at);
          } else {
            obstructed = true;
            break;
          }
        }
        if obstructed {
          break;
        }
      }
      if obstructed {
        continue;
      }
      for pos in rock {
        chunk.set(pos, *rng.choose(&self.materials));
      }
    }
  }
}
