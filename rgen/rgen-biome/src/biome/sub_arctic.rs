use rgen_base::{BlockFilter, biome, block};
use rgen_placer::{chunk_placer, icing_placer, placer};

use crate::builder::{BiomeBuilder, PlacerStage};

pub fn boreal_forest(g: &mut BiomeBuilder) {
  g.id = biome![taiga_cold];
  g.color = "#b49de0";
  build_boreal_forest(g, 1.0, 0.25, 0.0);
}

pub fn open_boreal_woodland(g: &mut BiomeBuilder) {
  g.id = biome![taiga];
  g.color = "#fff0ca";
  build_boreal_forest(g, 0.25, 0.035, 4.0);
  g.place_icing(icing_placer::DoubleClumps {
    place_above:   forest_soils(),
    lower:         block![double_plant[variant = "double_grass", half = "lower"]],
    upper:         block![double_plant[half = "upper"]],
    radius:        2..=4,
    attempts:      12,
    avg_per_chunk: 0.8,
  });
}

fn build_boreal_forest(
  g: &mut BiomeBuilder,
  tree_density: f64,
  podzol_rate: f64,
  tall_grass_rate: f64,
) {
  forest_surface(g);

  let grass = block![grass];
  let podzol = block![dirt[variant = "podzol"]];
  let soils = forest_soils();
  for (material, avg_per_chunk) in [(block![gravel], 0.25), (podzol, podzol_rate)] {
    g.place_chunk(
      chunk_placer::MixedSplotch {
        replace: grass.into(),
        below_replace: soils.clone(),
        place: vec![material],
        avg_per_chunk,
        radius: 2..=3,
        depth: 1..=1,
      }
      .elongated(0.4),
    );
  }

  add_conifers(g, &soils, 5.4 * tree_density, 0.6 * tree_density, true);
  for (name, species, avg_per_chunk) in [
    ("Boreal spruce fallen logs and stumps", placer::DriftwoodSpecies::Spruce, 0.45),
    ("Boreal fir fallen logs and stumps", placer::DriftwoodSpecies::Fir, 0.05),
  ] {
    g.place(
      name,
      PlacerStage::Tree,
      placer::BetterDriftwood {
        species,
        allow_polypores: false,
        allow_cover: false,
        allow_stump: true,
        ground: soils.clone(),
        avg_per_chunk,
      },
    );
  }
  add_bushes(g, &soils, [0.27, 0.03, 0.0], [0.0; 3]);
  add_understory(g, 0.6, 1.2, tall_grass_rate);
  g.place_icing(icing_placer::DoubleClumps {
    place_above:   [grass, block![dirt]].into(),
    lower:         block![double_plant[variant = "double_fern", half = "lower"]],
    upper:         block![double_plant[half = "upper"]],
    radius:        2..=3,
    attempts:      12,
    avg_per_chunk: 0.35,
  });
}

pub fn boreal_forest_hills(g: &mut BiomeBuilder) {
  boreal_forest(g);
  for size in 7..=9 {
    g.place_chunk(chunk_placer::RockSurface { avg_per_chunk: 0.2, size, mix_in: rock_mix() });
  }
}

pub fn subalpine_forest(g: &mut BiomeBuilder) {
  g.id = biome![taiga_cold_hills];
  g.color = "#e7cba1";
  forest_surface(g);

  let soils = forest_soils();
  let rock_ground =
    soils.clone() | BlockFilter::from([block![gravel], block![stone], block![cobblestone]]);
  let mut boulder_mix = rock_mix();
  boulder_mix.extend([block![stone], block![stone], block![mossy_cobblestone]]);
  g.place_chunk(chunk_placer::RockSurface {
    avg_per_chunk: 0.8,
    size:          11,
    mix_in:        rock_mix(),
  });
  g.place_chunk(chunk_placer::LargeBoulder {
    ground:        rock_ground.clone(),
    materials:     boulder_mix.clone(),
    avg_per_chunk: 0.5,
  });
  g.place(
    "Subalpine boulders",
    PlacerStage::Tree,
    placer::MossBoulder {
      place_above: rock_ground.clone(),
      structure_mix: boulder_mix,
      avg_per_chunk: 3.0,
      ..Default::default()
    },
  );
  add_conifers(g, &soils, 1.6, 0.4, false);
  add_bushes(g, &soils, [1.5, 0.4, 0.1], [0.75, 0.2, 0.05]);
  g.place_icing(icing_placer::ScatteredMountainSnow {
    solid_ground:  rock_ground | BlockFilter::from([block![mossy_cobblestone], block![snow]]),
    avg_per_chunk: 7.0,
  });
  add_understory(g, 0.35, 0.8, 0.8);
}

pub fn northern_shore(g: &mut BiomeBuilder) {
  g.id = biome![cold_beach];
  g.color = "#a3e6e0";

  let gravel = block![gravel];
  let stone = block![stone];
  let sand = block![sand];
  let ground: BlockFilter = [gravel, stone, sand].into();
  g.set_top_block(gravel);
  g.set_underwater_block(gravel);
  g.add_layer(gravel, 3, 3);
  g.add_underwater_layer(gravel, 3, 3);
  g.place_chunk(chunk_placer::GravelShoreSubsurface);
  g.place_chunk(chunk_placer::ShorePools {
    ground:        ground.clone(),
    fill:          block![ice],
    avg_per_chunk: 0.6,
  });
  g.place_chunk(
    chunk_placer::MixedSplotch {
      replace:       gravel.into(),
      below_replace: ground.clone(),
      place:         vec![sand],
      avg_per_chunk: 0.05,
      radius:        2..=3,
      depth:         1..=1,
    }
    .elongated(0.45),
  );
  g.place(
    "Northern shore boulders",
    PlacerStage::Tree,
    placer::MossBoulder {
      place_above: [gravel, stone].into(),
      structure_mix: rock_mix(),
      avg_per_chunk: 0.15,
      ..Default::default()
    },
  );
  g.place(
    "Northern shore fir driftwood",
    PlacerStage::Tree,
    placer::BetterDriftwood {
      species: placer::DriftwoodSpecies::Fir,
      ground,
      allow_cover: false,
      allow_polypores: false,
      allow_stump: false,
      avg_per_chunk: 0.15,
    },
  );
  g.place_icing(icing_placer::Clumps {
    place_above:   [gravel, sand].into(),
    place:         block![rgen:dune_grass[variant = "a"]],
    radius:        1..=3,
    attempts:      10,
    avg_per_chunk: 0.35,
  });
}

fn forest_surface(g: &mut BiomeBuilder) {
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

fn forest_soils() -> BlockFilter {
  [block![grass], block![dirt], block![dirt[variant = "podzol"]]].into()
}

fn rock_mix() -> Vec<rgen_base::BlockState> {
  vec![block![stone], block![stone[variant = "andesite"]], block![cobblestone]]
}

fn add_conifers(
  g: &mut BiomeBuilder,
  soils: &BlockFilter,
  spruce: f64,
  fir: f64,
  scatter_needles: bool,
) {
  g.place(
    "Spruce trees",
    PlacerStage::Tree,
    placer::SpruceTree {
      place_above: soils.clone(),
      avg_per_chunk: spruce,
      scatter_needles,
      ..Default::default()
    },
  );
  g.place(
    "Fir trees",
    PlacerStage::Tree,
    placer::FirTree { place_above: soils.clone(), avg_per_chunk: fir, scatter_needles },
  );
}

fn add_bushes(g: &mut BiomeBuilder, soils: &BlockFilter, tall: [f64; 3], basic: [f64; 3]) {
  let species = [
    (
      "Tall spruce bushes",
      "Basic spruce bushes",
      block![log[variant = "spruce", axis = "y"]],
      block![leaves[variant = "spruce", check_decay = false, decayable = false]],
    ),
    (
      "Tall fir bushes",
      "Basic fir bushes",
      block![rgen:log[variant = "fir", axis = "y"]],
      block![rgen:leaves[variant = "fir", check_decay = false, decayable = false]],
    ),
    (
      "Tall birch bushes",
      "Basic birch bushes",
      block![log[variant = "birch", axis = "y"]],
      block![leaves[variant = "birch", check_decay = false, decayable = false]],
    ),
  ];
  for (index, (tall_name, basic_name, log, leaves)) in species.into_iter().enumerate() {
    if tall[index] > 0.0 {
      g.place(
        tall_name,
        PlacerStage::Tree,
        placer::TallBush {
          ground: soils.clone(),
          plantable: soils.clone(),
          plants: [block![tallgrass], block![double_plant]].into(),
          log,
          leaves,
          allow_water_under_leaves: false,
          avg_per_chunk: tall[index],
        },
      );
    }
    if basic[index] > 0.0 {
      g.place(
        basic_name,
        PlacerStage::Tree,
        placer::BasicDryBush {
          place_above: soils.clone(),
          ground: soils.clone(),
          trunk: log,
          leaves,
          avg_per_chunk: basic[index],
          ..Default::default()
        },
      );
    }
  }
}

fn add_understory(g: &mut BiomeBuilder, berries: f64, ferns: f64, grass: f64) {
  for (place, avg_per_chunk, radius, attempts) in [
    (block![rgen:sweet_berry_bush[age = 3, upper = false]], berries, 1..=2, 8),
    (block![tallgrass[type = "fern"]], ferns, 2..=4, 20),
    (block![tallgrass[type = "tall_grass"]], grass, 2..=4, 20),
  ] {
    if avg_per_chunk > 0.0 {
      g.place_icing(icing_placer::Clumps {
        place_above: [block![grass], block![dirt]].into(),
        place,
        radius,
        attempts,
        avg_per_chunk,
      });
    }
  }
}

pub fn northern_birch_woodland(g: &mut BiomeBuilder) {
  g.id = biome![taiga_cold];
  g.color = "#e4dfa8";
  forest_surface(g);

  let grass = block![grass];
  let dirt = block![dirt];
  let moss = block![rgen:mossy_block];
  let coarse_dirt = block![dirt[variant = "coarse_dirt"]];
  let soils: BlockFilter = [grass, dirt, moss, coarse_dirt].into();
  for (place, avg_per_chunk) in [(moss, 1.2), (block![gravel], 0.16), (coarse_dirt, 0.16)] {
    g.place_chunk(chunk_placer::Splotch {
      replace: grass.into(),
      below_replace: dirt.into(),
      place,
      radius: 2..=4,
      depth: 1..=1,
      avg_per_chunk,
    });
  }
  for (name, stunted, avg_per_chunk) in
    [("Twisted birch", false, 4.0), ("Stunted birch", true, 1.5)]
  {
    g.place(
      name,
      PlacerStage::Tree,
      placer::NorthernBirch { place_above: soils.clone(), avg_per_chunk, stunted },
    );
  }
  g.place(
    "Northern birch trees",
    PlacerStage::Tree,
    placer::BasicBirch { polypores: false, place_above: soils.clone(), avg_per_chunk: 3.0 },
  );
  for (place, avg_per_chunk, radius, attempts) in [
    (block![tallgrass[type = "fern"]], 3.5, 2..=4, 24),
    (block![tallgrass[type = "tall_grass"]], 0.8, 1..=2, 8),
    (block![rgen:bilberry_bush[age = 3, upper = false]], 0.12, 1..=2, 8),
    (block![rgen:sweet_berry_bush[age = 3, upper = false]], 0.12, 1..=2, 8),
    (block![rgen:flower[type = "forgetmenot"]], 0.035, 1..=2, 8),
  ] {
    g.place_icing(icing_placer::Clumps {
      place_above: soils.clone(),
      place,
      radius,
      attempts,
      avg_per_chunk,
    });
  }
  g.place_icing(icing_placer::DoubleClumps {
    place_above:   soils,
    lower:         block![double_plant[variant = "double_fern", half = "lower"]],
    upper:         block![double_plant[half = "upper"]],
    radius:        2..=4,
    attempts:      18,
    avg_per_chunk: 2.5,
  });
}

pub fn northern_birch_woodland_river(g: &mut BiomeBuilder) {
  northern_birch_woodland(g);
  let rock =
    [block![gravel], block![stone], block![stone[variant = "andesite"]], block![cobblestone]];
  let replace: BlockFilter =
    [block![grass], block![dirt], block![gravel], block![sand], block![stone]].into();
  g.place_chunk(chunk_placer::ShorelineSplotch {
    replace:       replace.clone(),
    place:         rock.to_vec(),
    radius:        2..=4,
    attempts:      3,
    avg_per_chunk: 5.0,
  });
  for place in rock {
    g.place_chunk(chunk_placer::WaterbedPatches {
      replace: replace.clone(),
      place,
      radius: 1..=3,
      depth: 1..=1,
      attempts: 12,
      avg_per_chunk: 1.2,
    });
  }
}

pub fn muskeg(g: &mut BiomeBuilder) {
  g.id = biome![taiga];
  g.color = "#e9a1d9";
  let peat = block![rgen:peat];
  let grass_peat = block![rgen:grass_covered_peat];
  let mud = block![rgen:mud];
  let dirt = block![dirt];
  let gravel = block![gravel];
  let soils: BlockFilter = [peat, grass_peat, mud, dirt].into();

  g.set_top_block(peat);
  g.add_layer(peat, 2, 4);
  g.set_underwater_block(mud);
  for (place, avg_per_chunk) in [(grass_peat, 2.2), (mud, 1.1)] {
    g.place_chunk(chunk_placer::Splotch {
      replace: peat.into(),
      below_replace: peat.into(),
      place,
      avg_per_chunk,
      radius: 4..=7,
      depth: 1..=1,
    });
  }
  for place in [dirt, gravel] {
    g.place_chunk(chunk_placer::WaterbedPatches {
      replace: mud.into(),
      place,
      radius: 1..=2,
      depth: 1..=1,
      attempts: 5,
      avg_per_chunk: 0.8,
    });
  }
  g.place_chunk(chunk_placer::BogPools {
    ground:        soils.clone(),
    lining:        Some(mud),
    avg_per_chunk: 3.0,
  });

  g.place(
    "Muskeg spruce",
    PlacerStage::Tree,
    placer::SpruceTree { place_above: soils.clone(), avg_per_chunk: 1.95, ..Default::default() },
  );
  g.place(
    "Muskeg twisted birch",
    PlacerStage::Tree,
    placer::NorthernBirch {
      place_above:   soils.clone(),
      avg_per_chunk: 0.45,
      stunted:       false,
    },
  );
  g.place(
    "Muskeg dead snags",
    PlacerStage::Tree,
    placer::DeadSnag { ground: soils.clone(), avg_per_chunk: 0.60 },
  );

  let dead_log = block![rgen:log2[variant = "dead", axis = "y"]];
  g.place(
    "Muskeg dead stumps",
    PlacerStage::Tree,
    placer::TallStump {
      place_above:   soils.clone(),
      log:           dead_log,
      covered_log:   dead_log,
      avg_per_chunk: 0.5,
    },
  );
  g.place(
    "Muskeg fallen dead logs",
    PlacerStage::Tree,
    placer::FallenLog {
      ground:        soils.clone(),
      log:           dead_log,
      covered:       None,
      avg_per_chunk: 0.45,
    },
  );

  // Forge's plains plants can grow on peat and dirt. Bare mud supports
  // water-rooted reeds.
  let plant_soils: BlockFilter = [peat, grass_peat, dirt].into();
  for (place, patch_rate, scatter_rate) in [
    (block![rgen:cotton_grass], 1.8, 1.2),
    (block![tallgrass[type = "tall_grass"]], 1.5, 1.2),
    (block![tallgrass[type = "fern"]], 1.5, 0.8),
    (block![rgen:sweet_berry_bush[age = 3, upper = false]], 0.55, 0.45),
  ] {
    g.place_icing(icing_placer::Clumps {
      place_above: plant_soils.clone(),
      place,
      radius: 2..=4,
      attempts: 16,
      avg_per_chunk: patch_rate,
    });
    g.place_icing(icing_placer::Scatter {
      place_above: plant_soils.clone(),
      place,
      attempts: 9,
      avg_per_chunk: scatter_rate,
    });
  }
  for lower in [
    block![double_plant[variant = "double_grass", half = "lower"]],
    block![double_plant[variant = "double_fern", half = "lower"]],
  ] {
    g.place_icing(icing_placer::DoubleClumps {
      place_above: plant_soils.clone(),
      lower,
      upper: block![double_plant[half = "upper"]],
      radius: 2..=4,
      attempts: 12,
      avg_per_chunk: 1.0,
    });
  }
  let lower = block![rgen:elderberry_bush[age = 3, upper = false]];
  let upper = block![rgen:elderberry_bush[age = 3, upper = true]];
  g.place_icing(icing_placer::DoubleClumps {
    place_above: plant_soils.clone(),
    lower,
    upper,
    radius: 2..=3,
    attempts: 10,
    avg_per_chunk: 0.5,
  });
  g.place_icing(icing_placer::DoubleScatter {
    place_above:   plant_soils.clone(),
    place_lower:   lower,
    place_upper:   upper,
    attempts:      9,
    avg_per_chunk: 0.4,
  });
  g.place_icing(icing_placer::Clumps {
    place_above:   soils,
    place:         block![rgen:mossy_carpet],
    radius:        2..=3,
    attempts:      12,
    avg_per_chunk: 0.12,
  });
  for (radius, attempts, avg_per_chunk) in [(2..=5, 64, 2.0), (0..=0, 1, 9.0)] {
    g.place_icing(icing_placer::Reeds { radius, attempts, avg_per_chunk, ..Default::default() });
  }
}

pub fn northern_highlands(g: &mut BiomeBuilder) {
  g.id = biome![extreme_hills];
  g.color = "#e8a6a1";

  let stone = block![stone];
  let materials = [block![cobblestone], block![stone[variant = "andesite"]], block![gravel]];
  let deposits: BlockFilter = materials.into();
  let ground = deposits.clone() | BlockFilter::from(stone);
  g.set_top_block(stone);
  g.set_underwater_block(stone);

  for place in materials {
    for (radius, avg_per_chunk) in [(5..=9, 0.55), (0..=0, 4.0)] {
      g.place_chunk(chunk_placer::Splotch {
        replace: stone.into(),
        below_replace: ground.clone(),
        place,
        radius,
        depth: 1..=5,
        avg_per_chunk,
      });
    }
  }
  g.place_chunk(chunk_placer::MixedSplotch {
    replace:       deposits,
    below_replace: ground.clone(),
    place:         materials.to_vec(),
    radius:        2..=4,
    depth:         1..=5,
    avg_per_chunk: 2.3,
  });

  let mut boulder_mix = rock_mix();
  boulder_mix.push(block![mossy_cobblestone]);
  g.place_chunk(chunk_placer::LargeBoulder {
    ground:        ground.clone(),
    materials:     boulder_mix.clone(),
    avg_per_chunk: 1.0,
  });
  g.place(
    "Highlands mossy boulders",
    PlacerStage::Tree,
    placer::MossBoulder {
      place_above: ground.clone(),
      structure_mix: boulder_mix,
      avg_per_chunk: 2.0,
      ..Default::default()
    },
  );
  for (name, stunted, avg_per_chunk) in
    [("Highlands twisted birch", false, 0.4), ("Highlands stunted birch", true, 0.8)]
  {
    g.place(
      name,
      PlacerStage::Tree,
      placer::NorthernBirch { place_above: ground.clone(), stunted, avg_per_chunk },
    );
  }
  g.place_icing(icing_placer::Clumps {
    place_above:   ground,
    place:         block![snow_layer[layers = 1]],
    radius:        1..=2,
    attempts:      10,
    avg_per_chunk: 0.2,
  });
}
