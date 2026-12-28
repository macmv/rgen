use rgen_base::{biome, block};
use rgen_placer::icing_placer;

use crate::builder::BiomeBuilder;

// Initial surfaces for the climate table. Biome-specific decoration can be added here.
pub fn dark_oak_forest(g: &mut BiomeBuilder) {
  g.id = biome![roofed_forest];
  g.color = "#9dc3e5";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn wet_cedar_woodland(g: &mut BiomeBuilder) {
  g.id = biome![redwood_taiga];
  g.color = "#8ab4d4";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn mossy_woodland(g: &mut BiomeBuilder) {
  g.id = biome![forest];
  g.color = "#7a9d76";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn fungal_growth(g: &mut BiomeBuilder) {
  g.id = biome![mushroom_island];
  g.color = "#b39bbf";
  g.set_top_block(block![mycelium]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);

  g.place_icing(
    icing_placer::Clumps {
      place_above: block![mycelium].into(),
      place: block![rgen:mushroom_carpet_brown],
      radius: 4..=10,
      attempts: 60,
      avg_per_chunk: 3.0,
    }
    .with_random_metadata(),
  );
}

pub fn montane_mountain(g: &mut BiomeBuilder) {
  g.id = biome![extreme_hills];
  g.color = "#a0e7ac";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn wet_cedar_mountain(g: &mut BiomeBuilder) {
  g.id = biome![redwood_taiga];
  g.color = "#c1a4e6";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn driftwood_coast(g: &mut BiomeBuilder) {
  g.id = biome![beaches];
  g.color = "#e8a3ae";
  g.set_top_block(block![sand]);
  g.set_underwater_block(block![sand]);
  g.add_layer(block![sand], 2, 4);
}

pub fn swamp(g: &mut BiomeBuilder) {
  g.id = biome![swampland];
  g.color = "#e7a4c0";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

pub fn cedar_swamp(g: &mut BiomeBuilder) {
  g.id = biome![swampland];
  g.color = "#a3c1e8";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}
