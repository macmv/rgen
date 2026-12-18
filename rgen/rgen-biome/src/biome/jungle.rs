//! Tropical jungle biomes.

use rgen_base::{biome, block};
use rgen_placer::placer::JungleTreeV3;

use crate::builder::{BiomeBuilder, PlacerStage};

fn build_jungle_base(g: &mut BiomeBuilder) {
  g.id = biome![jungle];
  g.color = "#347749";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![grass]);
  g.add_underwater_layer(block![dirt], 3, 5);
  g.place(
    "Jungle Tree V3",
    PlacerStage::Tree,
    JungleTreeV3 {
      ground: [
        block![grass], block![dirt], block![stone], block![sand],
        block![sandstone], block![gravel], block![clay],
      ].into(),
    },
  );
}

// Give each geography its own biome entry so it can be tuned separately.
macro_rules! tropical_biomes {
  ($($name:ident),+ $(,)?) => {
    $(pub fn $name(g: &mut BiomeBuilder) {
      build_jungle_base(g);
    })+
  };
}

tropical_biomes!(
  rainforest,
  river_jungle,
  jungle_thicket,
  bamboo_forest,
  cloud_forest,
  tropical_beach,
  flooded_rainforest,
  mangrove_swamp,
  deep_jungle_ocean,
  deep_jungle_mushroom_island,
);
