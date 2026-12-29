//! Interim surfaces for ecoregions that still need geography-specific biomes.
use rgen_base::{BlockState, biome, block};

use crate::builder::BiomeBuilder;

fn surface(g: &mut BiomeBuilder, color: &'static str, top: BlockState, subsoil: BlockState) {
  g.color = color;
  g.set_top_block(top);
  g.add_layer(subsoil, 2, 4);
}

pub fn lichen_tundra(g: &mut BiomeBuilder) {
  g.id = biome![ice_flats];
  surface(g, "#9ca488", block![rgen:mossy_block], block![dirt]);
}

pub fn dwarf_birch_tundra(g: &mut BiomeBuilder) {
  g.id = biome![ice_flats];
  surface(g, "#96a282", block![grass], block![dirt]);
}

pub fn frost_barrens(g: &mut BiomeBuilder) { super::tundra(g); }

pub fn larch_taiga(g: &mut BiomeBuilder) {
  g.id = biome![taiga_cold];
  surface(g, "#84915c", block![dirt[variant = "podzol"]], block![dirt]);
}

pub fn gravel_desert(g: &mut BiomeBuilder) {
  g.id = biome![desert];
  surface(g, "#a89e8e", block![gravel], block![stone]);
}

pub fn cold_steppe(g: &mut BiomeBuilder) {
  g.id = biome![plains];
  surface(g, "#a4a07a", block![dirt[variant = "coarse_dirt"]], block![gravel]);
}

pub fn cork_oak_parkland(g: &mut BiomeBuilder) {
  g.id = biome![savanna];
  surface(g, "#aaaa69", block![grass], block![dirt]);
}

pub fn cypress_woodland(g: &mut BiomeBuilder) {
  g.id = biome![swampland];
  surface(g, "#678568", block![rgen:grass_covered_peat], block![rgen:peat]);
}

pub fn longleaf_pine_savanna(g: &mut BiomeBuilder) {
  g.id = biome![savanna];
  surface(g, "#a9af72", block![grass], block![sand]);
}

pub fn evergreen_broadleaf_forest(g: &mut BiomeBuilder) {
  g.id = biome![forest];
  surface(g, "#53825c", block![grass], block![dirt]);
}

pub fn heather_moorland(g: &mut BiomeBuilder) {
  g.id = biome![plains];
  surface(g, "#99809b", block![grass], block![dirt]);
}

pub fn fen(g: &mut BiomeBuilder) {
  g.id = biome![swampland];
  surface(g, "#839267", block![rgen:grass_covered_peat], block![rgen:peat]);
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn whole_ecoregion_builders_have_catalogued_ids_and_valid_surfaces() {
    let entries: &[(&str, super::super::BiomeFn)] = &[
      ("lichen_tundra", lichen_tundra),
      ("dwarf_birch_tundra", dwarf_birch_tundra),
      ("frost_barrens", frost_barrens),
      ("larch_taiga", larch_taiga),
      ("gravel_desert", gravel_desert),
      ("cold_steppe", cold_steppe),
      ("cork_oak_parkland", cork_oak_parkland),
      ("cypress_woodland", cypress_woodland),
      ("longleaf_pine_savanna", longleaf_pine_savanna),
      ("evergreen_broadleaf_forest", evergreen_broadleaf_forest),
    ];
    for &(id, build) in entries {
      let biome = BiomeBuilder::build(0, id, 1, build);
      assert_eq!(biome.name, id);
      assert_ne!(biome.display_name, id);
      assert!(!biome.layers.is_empty());
    }
  }
}
