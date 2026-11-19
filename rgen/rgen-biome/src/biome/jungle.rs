//! Tropical jungle biomes.

use rgen_base::{biome, block};
use rgen_placer::placer::JungleTreeV3;

use crate::builder::{BiomeBuilder, PlacerStage};

fn build_deep_jungle(g: &mut BiomeBuilder) {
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
macro_rules! deep_jungle_biomes {
  ($($name:ident),+ $(,)?) => {
    $(pub fn $name(g: &mut BiomeBuilder) {
      build_deep_jungle(g);
    })+
  };
}

deep_jungle_biomes!(
  deep_jungle,
  deep_jungle_river,
  deep_jungle_canyon,
  deep_jungle_hills,
  deep_jungle_mountains,
  deep_jungle_beach,
  deep_jungle_delta,
  deep_jungle_ocean,
  deep_jungle_mushroom_island,
);
