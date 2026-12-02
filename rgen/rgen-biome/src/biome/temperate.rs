use rgen_base::{BlockFilter, biome, block};
use rgen_placer::{chunk_placer, icing_placer, placer};

use crate::builder::{BiomeBuilder, PlacerStage};

macro_rules! temperate_surfaces {
  ($($name:ident => $color:literal),* $(,)?) => {
    $(pub fn $name(g: &mut BiomeBuilder) {
      g.id = biome![plains];
      g.color = $color;
      g.set_top_block(block![grass]);
      g.set_underwater_block(block![dirt]);
      g.add_layer(block![dirt], 2, 5);
    })*
  };
}

temperate_surfaces! {
  seasonal_woodland => "#b5a6d3",
  craglands => "#9684bd",
  bogland => "#8575b2",
  rocky_highlands => "#a4cce6",
  wind_swept_beach => "#a0e9cd",
  rocky_shore => "#e9a2ba",
  bog => "#a4a4e2",
  charred_woodland => "#a98150",
  prairie => "#ffe597",
  shrub_steppe => "#d9c473",
  open_conifer_woodland => "#eccc76",
  gallery_woodland => "#b6e6a1",
  rocky_steppe => "#c5a1e9",
  gravel_strand => "#e8daa3",
  reed_marsh => "#a1e3e8",
}

pub fn conifer_woodland(g: &mut BiomeBuilder) {
  build_conifer_woodland(g, 1.0, false);
}

pub fn conifer_woodland_hills(g: &mut BiomeBuilder) {
  build_conifer_woodland(g, 0.5, false);
}

pub fn conifer_woodland_mountains(g: &mut BiomeBuilder) {
  build_conifer_woodland(g, 0.15, true);
  g.place_chunk(chunk_placer::RockSurface {
    avg_per_chunk: 0.8,
    size: 13,
    mix_in: vec![block![stone], block![stone[variant = "andesite"]], block![cobblestone]],
  });
  g.place_chunk(chunk_placer::MixedSplotch {
    replace: [block![grass], block![dirt], block![dirt[variant = "podzol"]]].into(),
    below_replace: block![dirt].into(),
    place: vec![block![cobblestone], block![mossy_cobblestone], block![stone]],
    avg_per_chunk: 0.2,
    radius: 2..=4,
    depth: 1..=1,
  });
}

fn build_conifer_woodland(g: &mut BiomeBuilder, tree_density: f64, mountains: bool) {
  g.id = biome![redwood_taiga];
  g.color = "#d58be1";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);

  let podzol = block![dirt[variant = "podzol"]];
  let soils: BlockFilter = [block![grass], block![dirt], podzol].into();
  for (material, avg_per_chunk) in [(podzol, 1.5), (block![gravel], 0.8)] {
    // Narrow, rotated lobes break up the square outlines of tiny patches.
    g.place_chunk(
      chunk_placer::MixedSplotch {
        replace: block![grass].into(),
        below_replace: soils.clone(),
        place: vec![material],
        avg_per_chunk,
        radius: 2..=3,
        depth: 1..=1,
      }
      .elongated(0.38),
    );
  }

  g.place(
    "Fir trees",
    PlacerStage::Tree,
    placer::SpruceTree {
      place_above: soils.clone(),
      trunk: block![rgen:log[variant = "fir", axis = "y"]],
      leaves: block![rgen:leaves[variant = "fir", check_decay = false, decayable = true]],
      avg_per_chunk: 6.5 * tree_density,
      ..Default::default()
    },
  );
  g.place(
    "Spruce trees",
    PlacerStage::Tree,
    placer::SpruceTree {
      place_above: soils.clone(),
      avg_per_chunk: 2.5 * tree_density,
      ..Default::default()
    },
  );
  g.place(
    "Small and medium cedar trees",
    PlacerStage::Tree,
    placer::CedarTree {
      ground_mix: soils.clone(),
      growable_mix: soils.clone(),
      root_podzol: false,
      large_chance: 0,
      medium_chance: 50,
      small_chance: 50,
      avg_per_chunk: 1.0 * tree_density,
      ..Default::default()
    },
  );
  g.place(
    "Basic fir bushes",
    PlacerStage::Tree,
    placer::BasicDryBush {
      place_above: soils.clone(),
      ground: soils.clone(),
      trunk: block![rgen:log[variant = "fir", axis = "y"]],
      leaves: block![rgen:leaves[variant = "fir", check_decay = false, decayable = false]],
      avg_per_chunk: 0.3,
      ..Default::default()
    },
  );
  g.place(
    "Fir stumps and fallen logs",
    PlacerStage::Tree,
    placer::LogAndStump {
      log: block![rgen:log[variant = "fir"]],
      moss_log: block![rgen:covered_fir_log[axis = "y"]],
      ground: podzol,
      avg_per_chunk: if mountains { 2.4 } else { 0.8 },
      chance_of_moss: 7,
      is_shrooms: false,
      ..Default::default()
    },
  );

  if !mountains {
    g.place_icing(icing_placer::Clumps {
      place_above: soils.clone(),
      place: block![rgen:bilberry_bush[age = 3, upper = false]],
      radius: 1..=2,
      attempts: 7,
      avg_per_chunk: 0.8,
    });
  }
  g.place_icing(icing_placer::GrassClumps {
    place_above: soils.clone(),
    place_short: block![tallgrass[type = "tall_grass"]],
    place_tall_lower: block![double_plant[variant = "double_grass", half = "lower"]],
    place_tall_upper: block![double_plant[half = "upper"]],
    radius: 2..=5,
    attempts: 40,
    avg_per_chunk: 2.0,
  });
  g.place_icing(icing_placer::GrassClumps {
    place_above: soils,
    place_short: block![tallgrass[type = "fern"]],
    place_tall_lower: block![double_plant[variant = "double_fern", half = "lower"]],
    place_tall_upper: block![double_plant[half = "upper"]],
    radius: 2..=4,
    attempts: 30,
    avg_per_chunk: if mountains { 0.75 } else { 1.5 },
  });
}

pub fn conifer_woodland_river(g: &mut BiomeBuilder) {
  conifer_woodland(g);
  for (place, rate) in [
    (block![stone], 1.0), (block![stone[variant = "andesite"]], 1.0),
    (block![mossy_cobblestone], 0.8), (block![gravel], 1.0),
    (block![sand], 0.6), (block![grass], 0.8),
  ] {
    g.place_chunk(chunk_placer::ShorelineSplotch {
      replace: [block![grass], block![dirt], block![gravel], block![sand], block![stone], block![stone[variant = "andesite"]], block![mossy_cobblestone]].into(),
      place, radius: 1..=3, attempts: 1, avg_per_chunk: rate,
    });
  }
  for material in [block![cobblestone], block![gravel], block![stone], block![stone[variant = "andesite"]]] {
    g.place_chunk(chunk_placer::WaterbedPatches {
      replace: [block![gravel], block![sand], block![dirt], block![stone]].into(),
      place: material, radius: 1..=3, depth: 1..=1, attempts: 12, avg_per_chunk: 0.65,
    });
  }
}
