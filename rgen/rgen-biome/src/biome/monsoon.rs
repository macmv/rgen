use rgen_base::{biome, block};
use rgen_placer::{chunk_placer, icing_placer, placer};

use crate::builder::{BiomeBuilder, PlacerStage};

pub fn monsoon_forest(g: &mut BiomeBuilder) {
  build_monsoon_forest(g, 2.0, 2.0, 0.5, 0.05, false);
}

pub fn monsoon_forest_river(g: &mut BiomeBuilder) {
  build_monsoon_forest(g, 3.0, 1.0, 0.25, 0.025, true);
  g.set_underwater_block(block![rgen:mud]);
  g.add_underwater_layer(block![rgen:mud], 1, 2);
  g.place_icing(icing_placer::Clumps {
    place_above: block![water[level = 0]].into(),
    place: block![waterlily],
    radius: 0..=0,
    attempts: 1,
    avg_per_chunk: 1.5,
  });
}

pub fn monsoon_forest_hills(g: &mut BiomeBuilder) {
  let rock = [block![stone], block![stone[variant = "andesite"]], block![cobblestone]];
  for size in 5..=7 {
    g.place_chunk(chunk_placer::RockSurface {
      avg_per_chunk: 0.8 / 3.0,
      size,
      mix_in: rock.to_vec(),
    });
  }
  build_monsoon_forest(g, 0.0, 2.0, 0.5, 0.05, false);
  g.place("Monsoon hills boulders", PlacerStage::Tree, placer::MossBoulder {
    place_above: [block![grass], block![dirt], block![rgen:mud], rock[0], rock[1], rock[2]].into(),
    small_weight: 1,
    medium_weight: 0,
    medium_plus_weight: 0,
    avg_per_chunk: 0.8,
    ..Default::default()
  });
}

fn build_monsoon_forest(
  g: &mut BiomeBuilder, mangroves: f64, oaks: f64, thicket: f64, palms: f64, river: bool,
) {
  let grass = block![grass];
  let dirt = block![dirt];
  let mud = block![rgen:mud];
  let soil = [grass, dirt, mud];
  g.id = biome![jungle];
  g.color = "#d4a5bb";
  g.set_top_block(grass);
  g.set_underwater_block(dirt);
  g.add_layer(dirt, 2, 5);

  for (place, radius, rate) in [(mud, 3..=7, 2.5), (dirt, 3..=7, 2.0), (block![clay], 1..=3, 0.12)] {
    g.place_chunk(chunk_placer::MixedSplotch {
      replace: [grass, dirt].into(),
      below_replace: soil.into(),
      place: vec![place],
      radius,
      depth: 1..=2,
      avg_per_chunk: rate,
    });
  }
  if !river {
    g.place_chunk(chunk_placer::MudPools { ground: soil.into(), avg_per_chunk: 1.0 });
  }

  if mangroves > 0.0 {
    super::jungle::add_mangrove_trees(g, mangroves, if river { 0.25 } else { 0.125 });
  }
  g.place("Swamp oak", PlacerStage::Tree, placer::SwampOak {
    ground: soil.into(),
    avg_per_chunk: oaks,
    vine_density: if river { 4 } else { 2 },
  });
  g.place("Monsoon thicket trees", PlacerStage::Tree, placer::JungleTreeV3 {
    ground: soil.into(),
    avg_per_chunk: thicket,
    epiphytes: vec![],
    lean_toward_water: false,
    thicket: true,
    extra_vines: river,
  });
  g.place("Monsoon palms with sand", PlacerStage::Tree, placer::SandPatchPalmTree(placer::PalmTree {
    place_above: soil.into(),
    avg_per_chunk: palms,
    extra_vines: river,
    ..Default::default()
  }));
  g.place("Monsoon mixed squat bushes", PlacerStage::Tree, placer::MixedSquatBush {
    place_above: soil.into(),
    avg_per_chunk: 2.0,
  });

  g.place("Monsoon moss patches", PlacerStage::Sand, placer::MossSplotch {
    replace: soil.into(),
    radius: 2..=4,
    avg_per_chunk: 1.5,
  });

  add_monsoon_ground_plants(g, 2.0);
}

fn add_monsoon_grass_patches(g: &mut BiomeBuilder, grass_rate: f64) {
  let grass = block![grass];
  let dirt = block![dirt];
  g.place_icing(icing_placer::Clumps {
    place_above: [grass, dirt].into(),
    place: block![tallgrass[type = "tall_grass"]],
    radius: 2..=5,
    attempts: 15,
    avg_per_chunk: grass_rate,
  });
  g.place_icing(icing_placer::DoubleClumps {
    place_above: [grass, dirt].into(),
    lower: block![double_plant[2]],
    upper: block![double_plant[10]],
    radius: 2..=4,
    attempts: 8,
    avg_per_chunk: 1.0,
  });
}

fn add_monsoon_ground_plants(g: &mut BiomeBuilder, grass_rate: f64) {
  let grass = block![grass];
  let dirt = block![dirt];
  add_monsoon_grass_patches(g, grass_rate);
  for flower in [block![rgen:ficus_elastica], block![rgen:torch_ginger], block![rgen:heliconia], block![rgen:orchidaceae]] {
    g.place_icing(icing_placer::Clumps {
      place_above: [grass, dirt].into(),
      place: flower,
      radius: 0..=0,
      attempts: 1,
      avg_per_chunk: 0.15,
    });
  }
}

pub fn monsoon_parkland(g: &mut BiomeBuilder) {
  let grass = block![grass];
  let dirt = block![dirt];
  let soil = [grass, dirt];
  g.id = biome![jungle];
  g.color = "#c18eaa";
  g.set_top_block(grass);
  g.set_underwater_block(dirt);
  g.add_layer(dirt, 2, 5);

  g.place("Parkland oak trees", PlacerStage::Tree, placer::BasicTree {
    place_above: soil.into(),
    trunk: block![log[variant = "oak", axis = "y"]],
    leaves: block![leaves[variant = "oak", check_decay = false, decayable = true]],
    avg_per_chunk: 0.3,
    ..Default::default()
  });
  g.place("Parkland basic jungle trees", PlacerStage::Tree, placer::BasicJungleTree {
    place_above: soil.into(),
    avg_per_chunk: 0.05,
    water_only: false,
    extra_vines: false,
    canopy_vines: false,
  });
  g.place("Parkland jungle thicket trees", PlacerStage::Tree, placer::JungleTreeV3 {
    ground: soil.into(),
    avg_per_chunk: 0.1,
    epiphytes: vec![],
    lean_toward_water: false,
    thicket: true,
    extra_vines: false,
  });
  g.place("Parkland small mangroves", PlacerStage::Tree, placer::MangroveTree {
    avg_per_chunk: 0.3,
    allow_tall: false,
    view: crate::feature::MANGROVE_VIEW,
    ..Default::default()
  });
  g.place("Parkland squat oaks", PlacerStage::Tree, placer::SquatOakBush {
    place_above: soil.into(),
    avg_per_chunk: 0.5,
  });
  g.place("Parkland dried mud patches", PlacerStage::Sand, placer::DriedMudSplotch {
    replace: soil.into(),
    radius: 5..=8,
    avg_per_chunk: 0.2,
  });
  add_monsoon_ground_plants(g, 6.0);
}

pub fn mixed_bamboo_woodland(g: &mut BiomeBuilder) {
  build_mixed_bamboo_woodland(g, false);
}

pub fn mixed_bamboo_woodland_river(g: &mut BiomeBuilder) {
  build_mixed_bamboo_woodland(g, true);
  g.set_underwater_block(block![rgen:mud]);
  g.add_underwater_layer(block![rgen:mud], 1, 2);
  for (material, radius, rate) in [
    (block![rgen:mud], 3..=6, 0.9),
    (block![sand], 2..=4, 0.45),
  ] {
    g.place_chunk(chunk_placer::ShorelineSplotch {
      replace: [block![grass], block![dirt], block![rgen:mud]].into(),
      place: vec![material],
      radius,
      attempts: 1,
      avg_per_chunk: rate,
    });
  }
}

fn build_mixed_bamboo_woodland(g: &mut BiomeBuilder, river: bool) {
  let grass = block![grass];
  let dirt = block![dirt];
  let podzol = block![dirt[variant = "podzol"]];
  let ground = [grass, dirt, podzol];
  g.id = biome![jungle_edge];
  g.color = "#91ba76";
  g.set_top_block(grass);
  g.set_underwater_block(dirt);
  g.add_layer(dirt, 2, 5);
  super::jungle::add_bamboo_podzol(g, river);
  g.place("Mixed Bamboo Woodland thicket trees", PlacerStage::Tree, placer::JungleTreeV3 {
    ground: ground.into(),
    avg_per_chunk: 0.08,
    epiphytes: vec![],
    lean_toward_water: false,
    thicket: true,
    extra_vines: false,
  });
  g.place("Mixed Bamboo Woodland oaks", PlacerStage::Tree, placer::BasicTree {
    place_above: ground.into(),
    trunk: block![log[variant = "oak", axis = "y"]],
    leaves: block![leaves[variant = "oak", check_decay = false, decayable = true]],
    avg_per_chunk: 0.3,
    ..Default::default()
  });
  g.place("Mixed Bamboo Woodland boulders", PlacerStage::Tree, placer::MossBoulder {
    place_above: ground.into(),
    small_weight: 1,
    medium_weight: 0,
    medium_plus_weight: 0,
    avg_per_chunk: 0.15,
    ..Default::default()
  });
  g.place("Mixed Bamboo Woodland squat jungle bushes", PlacerStage::Tree, placer::SquatJungleBush {
    place_above: ground.into(),
    avg_per_chunk: 1.0,
  });
  g.place("Mixed Bamboo Woodland squat oak bushes", PlacerStage::Tree, placer::SquatOakBush {
    place_above: ground.into(),
    avg_per_chunk: 1.0,
  });
  for (name, leaves) in [
    ("Mixed Bamboo Woodland crawling jungle leaves", block![leaves[variant = "jungle", check_decay = false, decayable = false]]),
    ("Mixed Bamboo Woodland crawling oak leaves", block![leaves[variant = "oak", check_decay = false, decayable = false]]),
  ] {
    g.place(name, PlacerStage::Tree, placer::CreepingLeaves {
      over_water: false,
      arm_length: 3,
      place_above: ground.into(),
      leaves,
      avg_per_chunk: 1.0,
    });
  }
  g.place_icing(icing_placer::BambooClump {
    bamboo: icing_placer::Bamboo { pint_size: false, shorten_by: 6, ..Default::default() },
    place_above: ground.into(),
    radius: 3..=6,
    attempts: 12,
    avg_per_chunk: 3.0,
  });
  for (kind, rate) in [
    (block![tallgrass[type = "tall_grass"]], 4.8),
    (block![tallgrass[type = "fern"]], 1.2),
  ] {
    g.place_icing(icing_placer::Clumps {
      place_above: ground.into(),
      place: kind,
      radius: 2..=4,
      attempts: 12,
      avg_per_chunk: rate,
    });
  }
  g.place_icing(icing_placer::DoubleClumps {
    place_above: ground.into(),
    lower: block![double_plant[2]],
    upper: block![double_plant[10]],
    radius: 2..=4,
    attempts: 8,
    avg_per_chunk: 1.0,
  });
}

pub fn elephant_grassland(g: &mut BiomeBuilder) {
  g.id = biome![jungle_edge];
  g.color = "#d0c981";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
  g.place("Elephant Grassland acacia trees", PlacerStage::Tree, placer::AcaciaTree {
    avg_per_chunk: 0.3,
    ..Default::default()
  });
  g.place_icing(icing_placer::ElephantGrassClumps {
    place_above: [block![grass], block![dirt]].into(),
    radius: 3..=6,
    attempts: 16,
    avg_per_chunk: 4.0,
  });
  add_monsoon_grass_patches(g, 2.0);
}

pub fn grassy_highlands(g: &mut BiomeBuilder) {
  let grass = block![grass];
  let dirt = block![dirt];
  let ground = [grass, dirt];
  g.id = biome![plains];
  g.color = "#bbe59e";
  g.set_top_block(grass);
  g.set_underwater_block(dirt);
  g.add_layer(dirt, 2, 5);
  g.place("Grassy Highlands oaks", PlacerStage::Tree, placer::BasicTree {
    place_above: ground.into(),
    trunk: block![log[variant = "oak", axis = "y"]],
    leaves: block![leaves[variant = "oak", check_decay = false, decayable = true]],
    avg_per_chunk: 0.15,
    ..Default::default()
  });
  g.place("Grassy Highlands basic jungle trees", PlacerStage::Tree, placer::BasicJungleTree {
    place_above: ground.into(),
    avg_per_chunk: 0.1,
    water_only: false,
    extra_vines: false,
    canopy_vines: false,
  });
  g.place("Grassy Highlands boulders", PlacerStage::Tree, placer::MossBoulder {
    place_above: ground.into(),
    small_weight: 1,
    medium_weight: 0,
    medium_plus_weight: 0,
    avg_per_chunk: 0.15,
    ..Default::default()
  });
  g.place_icing(icing_placer::BambooClump {
    place_above: ground.into(),
    radius: 0..=0,
    attempts: 1,
    avg_per_chunk: 0.05,
    ..Default::default()
  });
  add_monsoon_grass_patches(g, 4.0);
}

pub fn montane_forest(g: &mut BiomeBuilder) {
  let grass = block![grass];
  let dirt = block![dirt];
  let stone = block![stone];
  let mossy_cobble = block![mossy_cobblestone];
  let cobble = block![cobblestone];
  let gravel = block![gravel];
  let andesite = block![stone[variant = "andesite"]];
  let soil = [grass, dirt];
  let terrain = [grass, dirt, stone, mossy_cobble, cobble, gravel, andesite];
  let cedar_rate = 0.5;
  let jungle_rate = 1.0;
  let oak_rate = 2.0;
  g.id = biome![jungle_hills];
  g.color = "#a2d2e7";
  g.set_top_block(grass);
  g.set_underwater_block(dirt);
  g.add_layer(dirt, 2, 5);
  g.place_chunk(chunk_placer::MixedSplotch {
    replace: soil.into(),
    below_replace: terrain.into(),
    place: vec![stone, stone, mossy_cobble, mossy_cobble, cobble, cobble, gravel, gravel, andesite],
    radius: 4..=8,
    depth: 2..=5,
    avg_per_chunk: 1.0,
  });
  g.place_chunk(chunk_placer::LargeBoulder {
    ground: terrain.into(),
    materials: vec![stone, cobble, mossy_cobble, andesite],
    avg_per_chunk: 0.15,
  });
  g.place("Montane Forest cedar trees", PlacerStage::Tree, placer::CedarTree {
    ground_mix: terrain.into(),
    growable_mix: soil.into(),
    root_podzol: false,
    avg_per_chunk: cedar_rate,
    ..Default::default()
  });
  g.place("Montane Forest basic jungle trees", PlacerStage::Tree, placer::BasicJungleTree {
    place_above: soil.into(),
    avg_per_chunk: jungle_rate,
    water_only: false,
    extra_vines: false,
    canopy_vines: false,
  });
  g.place("Montane Forest basic oaks", PlacerStage::Tree, placer::BasicTree {
    place_above: soil.into(),
    trunk: block![log[variant = "oak", axis = "y"]],
    leaves: block![leaves[variant = "oak", check_decay = false, decayable = true]],
    avg_per_chunk: oak_rate,
    ..Default::default()
  });
  for (name, log, tree_rate) in [
    ("Montane Forest fallen cedar", block![rgen:log[variant = "cedar"]], cedar_rate),
    ("Montane Forest fallen jungle", block![log[variant = "jungle"]], jungle_rate),
    ("Montane Forest fallen oak", block![log[variant = "oak"]], oak_rate),
  ] {
    g.place(name, PlacerStage::Tree, placer::FallenLog {
      log,
      covered: None,
      ground: terrain.into(),
      avg_per_chunk: tree_rate * 0.25,
    });
  }
  g.place("Montane Forest boulders", PlacerStage::Tree, placer::MossBoulder {
    place_above: terrain.into(),
    avg_per_chunk: 0.6,
    ..Default::default()
  });
  g.place("Montane Forest moss patches", PlacerStage::Sand, placer::MossSplotch {
    replace: terrain.into(),
    radius: 2..=4,
    avg_per_chunk: 1.5,
  });
  g.place_icing(icing_placer::BambooClump {
    bamboo: icing_placer::Bamboo { pint_size: false, shorten_by: 6, ..Default::default() },
    place_above: soil.into(),
    radius: 2..=5,
    attempts: 12,
    avg_per_chunk: 1.0,
  });
}

pub fn monsoon_coast(g: &mut BiomeBuilder) {
  super::jungle::tropical_beach(g);
}

pub fn floodplain(g: &mut BiomeBuilder) {
  let mud = block![rgen:mud];
  let grass = block![grass];
  let dirt = block![dirt];
  let ground = [mud, grass, dirt];
  g.id = biome![swampland];
  g.color = "#d9a5e7";
  g.set_top_block(mud);
  g.add_layer(mud, 1, 2);
  g.add_layer(dirt, 2, 5);
  g.set_underwater_block(mud);
  g.add_underwater_layer(mud, 2, 4);
  g.add_underwater_layer(dirt, 2, 4);
  g.place_chunk(chunk_placer::Splotch {
    replace: mud.into(),
    below_replace: dirt.into(),
    place: grass,
    radius: 5..=9,
    depth: 1..=1,
    avg_per_chunk: 3.0,
  });
  g.place_chunk(chunk_placer::ShorelineSplotch {
    replace: ground.into(),
    place: vec![block![sand]],
    radius: 2..=5,
    attempts: 1,
    avg_per_chunk: 0.65,
  });
  g.place("Floodplain swamp oaks", PlacerStage::Tree, placer::SwampOak {
    ground: ground.into(),
    avg_per_chunk: 0.75,
    vine_density: 2,
  });
  g.place("Floodplain raised jungle trees", PlacerStage::Tree, placer::BasicJungleTree {
    place_above: ground.into(),
    avg_per_chunk: 0.6,
    water_only: false,
    extra_vines: false,
    canopy_vines: true,
  }.above_ground_height(65));
  g.place("Floodplain palms", PlacerStage::Tree, placer::PalmTree {
    avg_per_chunk: 0.36,
    ..Default::default()
  });
  g.place("Floodplain squat jungle bushes", PlacerStage::Tree, placer::SquatJungleBush {
    place_above: ground.into(),
    avg_per_chunk: 0.6,
  });
  g.place("Floodplain squat oak bushes", PlacerStage::Tree, placer::SquatOakBush {
    place_above: ground.into(),
    avg_per_chunk: 0.6,
  });
  let banks = [mud, grass, dirt, block![sand]];
  g.place("Floodplain two-block oak stumps", PlacerStage::Tree, placer::TallStump {
    place_above: banks.into(),
    log: block![log[variant = "oak", axis = "y"]],
    covered_log: block![rgen:covered_oak_log[axis = "y"]],
    avg_per_chunk: 0.4,
  });
  g.place("Floodplain oak driftwood", PlacerStage::Tree, placer::BetterDriftwood {
    species: placer::DriftwoodSpecies::Oak,
    allow_polypores: true,
    allow_cover: true,
    allow_stump: false,
    ground: banks.into(),
    avg_per_chunk: 0.6,
  });
  g.place_icing(icing_placer::Reeds {
    radius: 2..=4,
    avg_per_chunk: 0.65,
    ..Default::default()
  });
  g.place_icing(icing_placer::Clumps {
    place_above: block![water[level = 0]].into(),
    place: block![waterlily],
    radius: 0..=0,
    attempts: 1,
    avg_per_chunk: 2.0,
  });
  g.place_icing(icing_placer::DoubleScatter {
    place_above: [grass, dirt].into(),
    place_lower: block![double_plant[2]],
    place_upper: block![double_plant[10]],
    attempts: 18,
    avg_per_chunk: 9.0,
  });
  g.place_icing(icing_placer::Clumps {
    place_above: [grass, dirt].into(),
    place: block![tallgrass[type = "tall_grass"]],
    radius: 3..=6,
    attempts: 22,
    avg_per_chunk: 18.0,
  });
}
