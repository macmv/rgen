use rgen_base::{biome, block};

use crate::builder::BiomeBuilder;

pub fn tundra(g: &mut BiomeBuilder) {
  g.id = biome![ice_flats];
  g.color = "#C1D8D0";
  g.set_top_block(block![snow]);
  g.add_layer(block![dirt], 2, 4);
}
