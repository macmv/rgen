use rgen_base::{biome, block};

use crate::builder::BiomeBuilder;

// Initial surfaces for the climate table. Biome-specific decoration can be added here.
pub fn monsoon_forest(g: &mut BiomeBuilder) {
  g.id = biome![jungle];
  g.color = "#d4a5bb";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn monsoon_parkland(g: &mut BiomeBuilder) {
  g.id = biome![jungle_edge];
  g.color = "#c18eaa";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn mixed_bamboo_woodland(g: &mut BiomeBuilder) {
  g.id = biome![jungle_edge];
  g.color = "#91ba76";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn elephant_grassland(g: &mut BiomeBuilder) {
  g.id = biome![plains];
  g.color = "#d0c981";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn grassy_highlands(g: &mut BiomeBuilder) {
  g.id = biome![extreme_hills];
  g.color = "#bbe59e";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn montane_forest(g: &mut BiomeBuilder) {
  g.id = biome![jungle_hills];
  g.color = "#a2d2e7";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn monsoon_coast(g: &mut BiomeBuilder) {
  g.id = biome![beaches];
  g.color = "#a6a9e6";
  g.set_top_block(block![sand]);
  g.set_underwater_block(block![sand]);
  g.add_layer(block![sand], 2, 4);
}

pub fn floodplain(g: &mut BiomeBuilder) {
  g.id = biome![swampland];
  g.color = "#d9a5e7";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}
