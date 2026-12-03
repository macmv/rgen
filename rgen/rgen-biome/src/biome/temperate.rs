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
  rocky_highlands => "#a4cce6",
  wind_swept_beach => "#a0e9cd",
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
  build_conifer_woodland(g, 0.7, false);
}

pub fn conifer_woodland_hills(g: &mut BiomeBuilder) {
  build_conifer_woodland(g, 0.35, false);
}

pub fn conifer_woodland_mountains(g: &mut BiomeBuilder) {
  build_conifer_woodland(g, 0.105, true);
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
    placer::FirTree { place_above: soils.clone(), avg_per_chunk: 6.5 * tree_density },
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
  woodland_riverbed(g, [block![cobblestone], block![gravel], block![stone], block![stone[variant = "andesite"]]]);
}

fn woodland_riverbed<const N: usize>(g: &mut BiomeBuilder, materials: [rgen_base::BlockState; N]) {
  for material in materials {
    g.place_chunk(chunk_placer::WaterbedPatches {
      replace: [block![gravel], block![sand], block![dirt], block![stone]].into(),
      place: material, radius: 1..=3, depth: 1..=1, attempts: 12, avg_per_chunk: 0.65,
    });
  }
}

pub fn bogland_river(g: &mut BiomeBuilder) {
  woodland_riverbed(g, [block![cobblestone], block![gravel], block![dirt], block![clay], block![rgen:peat]]);
  bogland(g);
}

pub fn bogland(g: &mut BiomeBuilder) {
  build_bogland(g, false);
}

pub fn bog(g: &mut BiomeBuilder) {
  woodland_riverbed(g, [block![cobblestone], block![gravel], block![dirt], block![clay], block![rgen:peat]]);
  build_bogland(g, true);
}

fn build_bogland(g: &mut BiomeBuilder, is_bog: bool) {
  g.id = biome![taiga];
  g.color = if is_bog { "#a4a4e2" } else { "#8575b2" };

  let grass = block![rgen:grass_covered_peat];
  let moss = block![rgen:moss_covered_peat];
  let moss_block = block![rgen:mossy_block];
  let peat = block![rgen:peat];
  let gravel = block![gravel];
  let clay = block![clay];
  let dirt = block![dirt];
  let soils: BlockFilter = [grass, moss, moss_block, peat, dirt].into();
  let surface: BlockFilter = [grass, moss, moss_block, peat, dirt, gravel, clay].into();

  let top = if is_bog { peat } else { grass };
  g.set_top_block(top);
  g.add_layer(peat, 1, 2);
  g.add_layer(gravel, 3, 5);
  g.set_underwater_block(gravel);

  g.place_chunk(chunk_placer::Splotch {
    replace: top.into(),
    below_replace: soils.clone(),
    place: moss,
    avg_per_chunk: 2.0,
    radius: 2..=3,
    depth: 1..=1,
  });
  if is_bog {
    g.place_chunk(chunk_placer::Splotch {
      replace: peat.into(),
      below_replace: soils.clone(),
      place: grass,
      avg_per_chunk: 2.0,
      radius: 2..=3,
      depth: 1..=1,
    });
  }
  g.place_chunk(chunk_placer::Splotch {
    replace: moss.into(),
    below_replace: soils.clone(),
    place: moss_block,
    avg_per_chunk: 1.5,
    radius: 1..=2,
    depth: 1..=1,
  });
  g.place_chunk(chunk_placer::Splotch {
    replace: soils.clone(),
    below_replace: surface.clone(),
    place: gravel,
    avg_per_chunk: 1.2,
    radius: 2..=4,
    depth: 2..=4,
  });
  g.place_chunk(chunk_placer::MixedSplotch {
    replace: surface.clone(),
    below_replace: surface.clone(),
    place: vec![block![mossy_cobblestone], block![stone], gravel],
    avg_per_chunk: 0.15,
    radius: 2..=4,
    depth: 1..=1,
  });
  g.place_chunk(chunk_placer::Splotch {
    replace: [grass, moss, moss_block].into(),
    below_replace: soils.clone(),
    place: peat,
    avg_per_chunk: 0.5,
    radius: 2..=4,
    depth: 1..=1,
  });
  g.place_chunk(chunk_placer::BogPools { ground: surface.clone(), avg_per_chunk: if is_bog { 2.0 } else { 5.0 } });
  for place in [clay, dirt, gravel, peat] {
    g.place_chunk(chunk_placer::ShorelineSplotch {
      replace: surface.clone(),
      place,
      radius: 1..=3,
      attempts: 1,
      avg_per_chunk: 0.8,
    });
  }

  g.place("Bogland spruce", PlacerStage::Tree, placer::SpruceTree {
    place_above: soils.clone(),
    avg_per_chunk: if is_bog { 0.5 } else { 0.675 },
    ..Default::default()
  });
  g.place("Bogland birch", PlacerStage::Tree, placer::BasicTree {
    place_above: soils.clone(),
    trunk: block![log[variant = "birch", axis = "y"]],
    leaves: block![leaves[variant = "birch", check_decay = false, decayable = true]],
    avg_per_chunk: if is_bog { 0.15 } else { 0.45 },
    ..Default::default()
  });
  if !is_bog {
    g.place("Bogland fir", PlacerStage::Tree, placer::FirTree {
      place_above: soils.clone(),
      avg_per_chunk: 0.225,
    });
  }
  g.place("Bogland dead trees", PlacerStage::Tree, placer::DeadSnag {
    ground: soils.clone(),
    avg_per_chunk: if is_bog { 0.35 } else { 0.15 },
  });

  g.place("Tall fir stumps", PlacerStage::Tree, placer::TallStump {
    place_above: soils.clone(),
    log: block![rgen:log[variant = "fir", axis = "y"]],
    covered_log: block![rgen:covered_fir_log[axis = "y"]],
    avg_per_chunk: 3.0,
  });

  for (name, log, covered) in [
    ("Fallen dead logs", block![rgen:log2[variant = "dead"]], None),
    if is_bog {
      ("Fallen birch logs", block![log[variant = "birch"]], None)
    } else {
      ("Fallen fir logs", block![rgen:log[variant = "fir"]], Some(block![rgen:covered_fir_log]))
    },
    ("Fallen spruce logs", block![log[variant = "spruce"]], None),
  ] {
    g.place(name, PlacerStage::Tree, placer::FallenLog {
      log,
      covered,
      ground: surface.clone(),
      avg_per_chunk: 0.25,
    });
  }

  let plant_soils: BlockFilter = [grass, moss, moss_block, peat, dirt].into();
  if is_bog {
    for (name, trunk, leaves, avg_per_chunk) in [
      ("Bog oak bushes", block![log[variant = "oak", axis = "y"]],
        block![leaves[variant = "oak", check_decay = false, decayable = false]], 1.0),
      ("Bog birch bushes", block![log[variant = "birch", axis = "y"]],
        block![leaves[variant = "birch", check_decay = false, decayable = false]], 1.5),
    ] {
      g.place(name, PlacerStage::Tree, placer::BasicDryBush {
        place_above: soils.clone(),
        ground: soils.clone(),
        trunk,
        leaves,
        avg_per_chunk,
        ..Default::default()
      });
    }
    g.place("Bog tall fir bushes", PlacerStage::Tree, placer::TallBush {
      ground: soils.clone(),
      plantable: soils.clone(),
      plants: [block![tallgrass], block![double_plant], block![rgen:heather], block![rgen:cotton_grass]].into(),
      log: block![rgen:log[variant = "fir", axis = "y"]],
      leaves: block![rgen:leaves[variant = "fir", check_decay = false, decayable = false]],
      allow_water_under_leaves: false,
      avg_per_chunk: 3.0,
    });
    g.place_icing(icing_placer::Clumps {
      place_above: moss.into(),
      place: block![rgen:mossy_carpet],
      radius: 1..=2,
      attempts: 8,
      avg_per_chunk: 1.0,
    });
  }
  g.place_icing(icing_placer::MixedGrassClumps {
    grass: icing_placer::GrassClumps {
      place_above: plant_soils.clone(),
      radius: 4..=5,
      attempts: 40,
      avg_per_chunk: 2.0,
      ..icing_placer::GrassClumps::new()
    },
    flower: block![rgen:heather],
  });
  g.place_icing(icing_placer::Clumps {
    place_above: plant_soils.clone(),
    place: block![rgen:cotton_grass],
    radius: 2..=4,
    attempts: 20,
    avg_per_chunk: 0.5,
  });
  g.place_icing(icing_placer::Clumps {
    place_above: plant_soils,
    place: block![rgen:sweet_berry_bush[age = 3, upper = false]],
    radius: 1..=2,
    attempts: 7,
    avg_per_chunk: 0.7,
  });
  g.place_icing(icing_placer::Reeds {
    avg_per_chunk: if is_bog { 0.25 } else { 0.05 },
    ..Default::default()
  });
}

pub fn rocky_shore(g: &mut BiomeBuilder) {
  let stone = block![stone];
  let gravel = block![gravel];
  let andesite = block![stone[variant = "andesite"]];
  let cobble = block![cobblestone];
  let mossy_cobble = block![mossy_cobblestone];
  let grass = block![grass];
  let rocks = [stone, gravel, andesite, cobble, mossy_cobble];
  let ground: BlockFilter = [stone, gravel, andesite, cobble, mossy_cobble, grass, block![dirt]].into();

  g.id = biome![stone_beach];
  g.color = "#e9a2ba";
  g.set_top_block(stone);
  g.set_underwater_block(stone);
  for material in [gravel, andesite, cobble, mossy_cobble] {
    g.place_chunk(chunk_placer::Splotch {
      replace: stone.into(),
      below_replace: ground.clone(),
      place: material,
      radius: 2..=4,
      depth: 1..=1,
      avg_per_chunk: 0.7,
    });
  }
  g.place_chunk(chunk_placer::MixedSplotch {
    replace: stone.into(),
    below_replace: ground.clone(),
    place: vec![grass],
    radius: 2..=4,
    depth: 1..=1,
    avg_per_chunk: 1.0,
  }.elongated(0.5));
  g.place_chunk(chunk_placer::RockFormation {
    ground: ground.clone(),
    materials: rocks.to_vec(),
    avg_per_chunk: 5.0,
  });
  g.place_chunk(chunk_placer::ShorePools { ground: ground.clone(), avg_per_chunk: 4.0 });

  for (name, species) in [
    ("Rocky Shore fir driftwood", placer::DriftwoodSpecies::Fir),
    ("Rocky Shore oak driftwood", placer::DriftwoodSpecies::Oak),
  ] {
    g.place(name, PlacerStage::Tree, placer::BetterDriftwood {
      species,
      allow_polypores: true,
      allow_cover: true,
      ground: ground.clone(),
      avg_per_chunk: 0.5,
    });
  }
  g.place("Rocky Shore loose oak bushes", PlacerStage::Tree, placer::LeafClumps {
    place_above: ground.clone(),
    leaves: block![leaves[variant = "oak", check_decay = false, decayable = false]],
    avg_per_chunk: 2.0,
  });
  g.place("Rocky Shore fir trees", PlacerStage::Tree, placer::FirTree {
    place_above: ground.clone(),
    avg_per_chunk: 0.2,
  });
  g.place("Rocky Shore tall fir bushes", PlacerStage::Tree, placer::TallBush {
    ground: ground.clone(),
    plantable: ground,
    plants: [block![tallgrass], block![double_plant]].into(),
    log: block![rgen:log[variant = "fir", axis = "y"]],
    leaves: block![rgen:leaves[variant = "fir", check_decay = false, decayable = false]],
    allow_water_under_leaves: false,
    avg_per_chunk: 1.0,
  });
  g.place_icing(chunk_placer::ShoreGrass);
}
