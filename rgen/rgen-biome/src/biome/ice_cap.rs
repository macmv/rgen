use rgen_base::{biome, block};

use crate::builder::{BiomeBuilder, Layer};

pub fn glacier_error(g: &mut BiomeBuilder) {
  g.id = biome![ice_flats];
  g.color = "#82C5E1";
  let ice_layer = || Layer {
    state: block![packed_ice],
    min_depth: 3,
    max_depth: 3,
  };
  g.layers[0] = ice_layer();
  g.underwater_layers[0] = ice_layer();
  g.add_underwater_layer(block![stone], 1, 1);
}
