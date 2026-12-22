//! What `generate_base` works out once for each column of a chunk.
//!
//! The height is only needed while the base terrain is built. The biomes are
//! kept with the chunk, because `decorate`, `ice` and the game's biome array
//! want them too, and `decorate` and `ice` run under the world's lock.

use std::{array::from_fn, sync::Arc};

use rgen_base::{Biome, ChunkCache, ChunkPos, Pos};

use crate::{
  GeographicType, HeightParts, WorldBiomes, feature,
  lookup::{BiomeKey, ContinentalnessCategory},
};

/// The surface biome of one column.
#[derive(Clone, Copy)]
pub(crate) struct ColumnBiome {
  pub key:    BiomeKey,
  /// Whether the game may swap in the mountain biome for snow.
  pub inland: bool,
}

/// Indexed by `x`, then `z`.
pub(crate) struct ChunkBiomes(pub [[ColumnBiome; 16]; 16]);

/// Indexed by `x`, then `z`.
pub(crate) type ChunkHeights = [[HeightParts; 16]; 16];

impl WorldBiomes {
  pub(crate) fn base_columns(&self, chunk_pos: ChunkPos) -> (ChunkHeights, ChunkBiomes) {
    profile_function!();

    let columns: [[(HeightParts, ColumnBiome); 16]; 16] = from_fn(|x| {
      from_fn(|z| {
        let pos = chunk_pos.min_block_pos() + Pos::new(x as i32, 0, z as i32);
        // The flat terrain height comes with the geography, so don't ask for
        // them separately.
        let (height, geographic) = if feature::flat_terrain() {
          let (height, geographic) = self.watershed_column(pos);
          (height, self.geographic_type_from(pos, || geographic))
        } else {
          (self.height_parts(pos), self.geographic_type(pos))
        };
        (height, self.column_biome(pos, self.biome_key(pos, geographic)))
      })
    });

    (
      from_fn(|x| from_fn(|z| columns[x][z].0)),
      ChunkBiomes(from_fn(|x| from_fn(|z| columns[x][z].1))),
    )
  }

  pub(crate) fn column_biome(&self, pos: Pos, key: BiomeKey) -> ColumnBiome {
    let inland = matches!(key.geographic, GeographicType::Standard | GeographicType::Hills)
      && matches!(
        self.continentalness_category(pos),
        ContinentalnessCategory::NearInland
          | ContinentalnessCategory::MidInland
          | ContinentalnessCategory::FarInland
      );
    ColumnBiome { key, inland }
  }

  /// The biomes that `generate_base` left in `cache`, or new ones if it didn't
  /// leave any.
  pub(crate) fn chunk_biomes(
    &self,
    cache: Option<&ChunkCache>,
    chunk_pos: ChunkPos,
  ) -> Arc<ChunkBiomes> {
    if let Some(biomes) = cache.and_then(|cache| cache.clone().downcast().ok()) {
      return biomes;
    }

    Arc::new(ChunkBiomes(from_fn(|x| {
      from_fn(|z| {
        let pos = chunk_pos.min_block_pos() + Pos::new(x as i32, 0, z as i32);
        self.column_biome(pos, self.biome_key(pos, self.geographic_type(pos)))
      })
    })))
  }

  /// `surface_biome_ids` for every column of a chunk, indexed by `x`, then `z`.
  /// Pass the chunk's cache, if the chunk has been built, to skip the noise.
  pub fn chunk_surface_biome_ids(
    &self,
    cache: Option<&ChunkCache>,
    chunk_pos: ChunkPos,
  ) -> [[(Biome, Option<Biome>); 16]; 16] {
    let biomes = self.chunk_biomes(cache, chunk_pos);
    from_fn(|x| from_fn(|z| self.column_biome_ids(biomes.0[x][z])))
  }
}
