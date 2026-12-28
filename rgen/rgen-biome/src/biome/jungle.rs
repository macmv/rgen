//! Tropical jungle biomes.

use rgen_base::{Biome, BlockState, biome, block};
use rgen_placer::{chunk_placer, icing_placer, placer};

use crate::builder::{BiomeBuilder, PlacerStage};

const VERY_COMMON: f64 = 2.0;
const COMMON: f64 = 1.0;
const SEMI_COMMON: f64 = 0.65;
const UNCOMMON: f64 = 0.35;
const RARE: f64 = 0.10;

fn build_jungle_base(
  g: &mut BiomeBuilder,
  id: Biome,
  tree_rate: f64,
  epiphytes: Vec<(BlockState, i32)>,
) {
  g.id = id;
  g.color = "#347749";
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![grass]);
  g.add_underwater_layer(block![dirt], 3, 5);
  if tree_rate > 0.0 {
    add_jungle_trees(g, tree_rate, epiphytes, false, false, false);
  }
}

fn add_jungle_trees(
  g: &mut BiomeBuilder,
  avg_per_chunk: f64,
  epiphytes: Vec<(BlockState, i32)>,
  lean_toward_water: bool,
  thicket: bool,
  extra_vines: bool,
) {
  g.place(
    if thicket { "Thicket jungle tree" } else { "Jungle Tree V3" },
    PlacerStage::Tree,
    placer::JungleTreeV3 {
      ground: [
        block![grass],
        block![dirt],
        block![stone],
        block![sand],
        block![sandstone],
        block![gravel],
        block![clay],
        block![rgen:mud],
      ]
      .into(),
      avg_per_chunk,
      epiphytes,
      lean_toward_water,
      thicket,
      extra_vines,
    },
  );
}

fn plant_patches(g: &mut BiomeBuilder, plants: &[(BlockState, f64)], riverbank: bool) {
  for &(place, avg_per_chunk) in plants {
    let patch = icing_placer::Clumps {
      place_above: [block![grass], block![dirt], block![rgen:covered_jungle_log]].into(),
      place,
      radius: 2..=4,
      attempts: 14,
      avg_per_chunk,
    };
    if riverbank {
      g.place_icing(patch.near_water());
    } else {
      g.place_icing(patch);
    }
  }
}

fn creeping_jungle_bushes(g: &mut BiomeBuilder, avg_per_chunk: f64) {
  g.place(
    "Creeping jungle leaves",
    PlacerStage::Tree,
    placer::CreepingLeaves {
      over_water: false,
      arm_length: 3,
      place_above: [block![grass], block![dirt], block![gravel], block![rgen:mud]].into(),
      leaves: block![leaves[variant = "jungle", check_decay = false, decayable = false]],
      avg_per_chunk,
    },
  );
}

pub fn rainforest(g: &mut BiomeBuilder) {
  build_jungle_base(
    g,
    biome![jungle],
    5.6,
    vec![
      (block![rgen:bromeliads], 9),
      (block![rgen:orchidaceae], 9),
      (block![rgen:pink_orchid], 3),
    ],
  );
  let trunk = block![log[variant = "jungle", axis = "y"]];
  let leaves = block![leaves[variant = "jungle", check_decay = false, decayable = false]];
  g.place(
    "Rainforest basic jungle trees",
    PlacerStage::Tree,
    placer::BasicJungleTree {
      canopy_vines:  false,
      water_only:    false,
      extra_vines:   false,
      place_above:   block![grass].into(),
      avg_per_chunk: 1.0,
    },
  );
  g.place(
    "Rainforest basic jungle bushes",
    PlacerStage::Tree,
    placer::BasicDryBush { trunk, leaves, avg_per_chunk: 1.8, ..Default::default() },
  );
  creeping_jungle_bushes(g, 2.0);
  plant_patches(
    g,
    &[
      (block![rgen:bromeliads], COMMON),
      (block![rgen:orchidaceae], COMMON),
      (block![rgen:jungle_bush], COMMON),
      (block![rgen:ficus_elastica], COMMON),
      (block![rgen:pink_orchid], UNCOMMON),
      (block![rgen:heliconia], UNCOMMON),
      (block![rgen:passion_flower], UNCOMMON),
      (block![rgen:torch_ginger], RARE),
      (block![tallgrass[type = "fern"]], COMMON),
    ],
    false,
  );
  g.place_icing(icing_placer::GrassClumps {
    place_above: [block![grass], block![dirt], block![rgen:covered_jungle_log]].into(),
    radius: 2..=5,
    attempts: 28,
    avg_per_chunk: 2.2,
    ..icing_placer::GrassClumps::new()
  });
}

pub fn jungle_thicket(g: &mut BiomeBuilder) {
  build_jungle_base(g, biome![jungle], 0.0, vec![]);
  add_jungle_trees(g, 3.0, vec![], false, true, false);
  let log = block![log[variant = "jungle", axis = "y"]];
  let leaves = block![leaves[variant = "jungle", check_decay = false, decayable = false]];
  let ground = rgen_base::BlockFilter::from([block![grass], block![dirt]]);
  g.place(
    "Jungle Thicket basic jungle trees",
    PlacerStage::Tree,
    placer::BasicJungleTree {
      canopy_vines:  false,
      water_only:    false,
      extra_vines:   false,
      place_above:   ground.clone(),
      avg_per_chunk: 2.0,
    },
  );
  g.place(
    "Jungle Thicket basic jungle bushes",
    PlacerStage::Tree,
    placer::BasicDryBush {
      place_above: ground.clone(),
      ground: ground.clone(),
      trunk: log,
      leaves,
      avg_per_chunk: 3.0,
      ..Default::default()
    },
  );
  g.place(
    "Jungle Thicket tall jungle bushes",
    PlacerStage::Tree,
    placer::TallBush {
      plantable: ground.clone(),
      ground,
      plants: [block![tallgrass], block![double_plant]].into(),
      log,
      leaves,
      allow_water_under_leaves: false,
      avg_per_chunk: 3.0,
    },
  );
  g.place(
    "Jungle Thicket squat jungle bushes",
    PlacerStage::Tree,
    placer::SquatJungleBush {
      place_above:   [block![grass], block![dirt]].into(),
      avg_per_chunk: 1.5,
    },
  );
  creeping_jungle_bushes(g, 3.0);
  plant_patches(
    g,
    &[
      (block![rgen:jungle_bush], SEMI_COMMON),
      (block![rgen:ficus_elastica], VERY_COMMON),
      (block![rgen:heliconia], VERY_COMMON / 3.0),
      (block![rgen:pink_heart], VERY_COMMON / 3.0),
      (block![rgen:torch_ginger], SEMI_COMMON / 3.0),
      (block![rgen:bird_of_paradise], SEMI_COMMON / 3.0),
      (block![rgen:passion_flower], SEMI_COMMON / 3.0),
      (block![rgen:yellow_jungle_rose], RARE / 3.0),
      (block![tallgrass[type = "tall_grass"]], 3.0),
      (block![tallgrass[type = "fern"]], 3.0),
    ],
    false,
  );
  g.place_icing(icing_placer::DoubleClumps {
    place_above:   [block![grass], block![dirt], block![rgen:covered_jungle_log]].into(),
    lower:         block![double_plant[variant = "double_fern", half = "lower"]],
    upper:         block![double_plant[half = "upper"]],
    radius:        4..=7,
    attempts:      28,
    avg_per_chunk: 1.6,
  });
}

pub fn bamboo_forest(g: &mut BiomeBuilder) {
  build_jungle_base(g, biome![jungle_edge], 0.8, vec![]);
  let grass = block![grass];
  let dirt = block![dirt];
  let podzol = block![dirt[variant = "podzol"]];
  add_bamboo_podzol(g, true);
  let bush_ground = rgen_base::BlockFilter::from([grass, dirt, podzol]);
  g.place(
    "Bamboo Forest basic jungle bushes",
    PlacerStage::Tree,
    placer::BasicDryBush {
      place_above: bush_ground.clone(),
      ground: bush_ground.clone(),
      trunk: block![log[variant = "jungle", axis = "y"]],
      leaves: block![leaves[variant = "jungle", check_decay = false, decayable = false]],
      avg_per_chunk: 0.8,
      ..Default::default()
    },
  );
  g.place(
    "Bamboo Forest squat jungle bushes",
    PlacerStage::Tree,
    placer::SquatJungleBush { place_above: bush_ground, avg_per_chunk: 0.8 },
  );
  g.place_icing(icing_placer::BambooClump {
    bamboo:        icing_placer::Bamboo { pint_size: false, ..Default::default() },
    place_above:   [grass, dirt, podzol].into(),
    radius:        4..=8,
    attempts:      21,
    avg_per_chunk: 4.5,
  });
  g.place_icing(icing_placer::Scatter {
    place_above: [grass, dirt, podzol].into(),
    place: block![tallgrass[type = "tall_grass"]],
    avg_per_chunk: 2.0,
    ..Default::default()
  });
  plant_patches(
    g,
    &[
      (block![rgen:jungle_bush], UNCOMMON),
      (block![rgen:pink_orchid], UNCOMMON),
      (block![rgen:yellow_jungle_rose], UNCOMMON),
      (block![rgen:orchidaceae], RARE),
      (block![rgen:ficus_elastica], RARE),
    ],
    false,
  );
}

pub(super) fn add_bamboo_podzol(g: &mut BiomeBuilder, scatter: bool) {
  let patches = [(0..=0, 5.0), (3..=6, 0.8)];
  for (radius, avg_per_chunk) in patches.into_iter().skip(usize::from(!scatter)) {
    g.place_chunk(chunk_placer::Splotch {
      replace: block![grass].into(),
      below_replace: block![dirt].into(),
      place: block![dirt[variant = "podzol"]],
      radius,
      depth: 1..=1,
      avg_per_chunk,
    });
  }
}

pub fn river_jungle(g: &mut BiomeBuilder) {
  build_jungle_base(g, biome![jungle], 0.0, vec![]);
  add_jungle_trees(g, 3.0, vec![], true, false, false);
  let gravel = block![gravel];
  let dirt = block![dirt];
  let mud = block![rgen:mud];
  let sand = block![sand];
  let banks = rgen_base::BlockFilter::from([block![grass], dirt, gravel, mud, sand]);
  g.set_underwater_block(gravel);
  for place in [dirt, mud] {
    g.place_chunk(chunk_placer::WaterbedPatches {
      replace: [block![grass], gravel, dirt, mud].into(),
      place,
      radius: 5..=9,
      depth: 1..=2,
      attempts: 2,
      avg_per_chunk: 1.1,
    });
  }
  for (place, radius, avg_per_chunk) in [
    (vec![gravel], 1..=3, 0.4),
    (vec![mud], 1..=3, 0.4),
    (vec![mud], 5..=9, 0.65),
    (vec![sand], 2..=5, 0.55),
  ] {
    g.place_chunk(chunk_placer::ShorelineSplotch {
      replace: banks.clone(),
      place,
      radius,
      attempts: 1,
      avg_per_chunk,
    });
  }
  for (place, avg_per_chunk) in [(sand, 0.65), (mud, 0.8)] {
    g.place_chunk(chunk_placer::Splotch {
      replace: [block![grass], dirt].into(),
      below_replace: banks.clone(),
      place,
      radius: 5..=9,
      depth: 1..=2,
      avg_per_chunk,
    });
  }
  g.place_chunk(chunk_placer::LargeBoulder {
    ground:        banks.clone(),
    materials:     vec![block![stone], block![cobblestone], block![stone[variant = "andesite"]]],
    avg_per_chunk: 0.12,
  });
  g.place(
    "River Jungle mossy boulders",
    PlacerStage::Tree,
    placer::MossBoulder {
      place_above: banks.clone(),
      structure_mix: vec![block![stone], block![cobblestone], block![mossy_cobblestone]],
      avg_per_chunk: 0.2,
      ..Default::default()
    },
  );
  g.place("River Jungle palms", PlacerStage::Tree, placer::PalmTree::default());
  g.place(
    "River Jungle driftwood",
    PlacerStage::Tree,
    placer::BetterDriftwood {
      species:         placer::DriftwoodSpecies::Jungle,
      allow_polypores: false,
      allow_cover:     true,
      allow_stump:     false,
      ground:          banks.clone(),
      avg_per_chunk:   0.45,
    },
  );
  let log = block![log[variant = "jungle", axis = "y"]];
  g.place(
    "River Jungle dead stumps",
    PlacerStage::Tree,
    placer::TallStump { place_above: banks, log, covered_log: log, avg_per_chunk: 0.35 },
  );
  g.place_icing(icing_placer::Reeds { avg_per_chunk: 0.4, ..Default::default() });
  for lower in [
    block![double_plant[variant = "double_grass", half = "lower"]],
    block![double_plant[variant = "double_fern", half = "lower"]],
  ] {
    g.place_icing(icing_placer::DoubleClumps {
      place_above: [block![grass], dirt].into(),
      lower,
      upper: block![double_plant[half = "upper"]],
      radius: 2..=4,
      attempts: 16,
      avg_per_chunk: 1.1,
    });
  }
  creeping_jungle_bushes(g, 2.0);
  plant_patches(
    g,
    &[
      (block![rgen:jungle_bush], COMMON),
      (block![rgen:heliconia], COMMON),
      (block![rgen:ficus_elastica], COMMON),
      (block![rgen:torch_ginger], 1.4),
      (block![rgen:pink_heart], UNCOMMON),
      (block![rgen:passion_flower], UNCOMMON),
      (block![rgen:bromeliads], RARE),
      (block![rgen:orchidaceae], RARE),
    ],
    true,
  );
}

pub fn cloud_forest(g: &mut BiomeBuilder) {
  build_jungle_base(g, biome![jungle_hills], 0.0, vec![]);
  let grass = block![grass];
  let dirt = block![dirt];
  let rock = [block![stone], block![stone[variant = "andesite"]], block![cobblestone]];
  for size in 12..=14 {
    g.place_chunk(chunk_placer::RockSurface {
      avg_per_chunk: 0.8 / 3.0,
      size,
      mix_in: rock.to_vec(),
    });
  }
  g.place(
    "Terraced jungle trees",
    PlacerStage::Tree,
    placer::TerraceJungleTree::new(
      [grass, dirt].into(),
      2.0,
      vec![
        (block![rgen:orchidaceae], 18),
        (block![rgen:bromeliads], 9),
        (block![rgen:pink_orchid], 9),
      ],
    ),
  );
  g.place(
    "Cloud Forest small boulders",
    PlacerStage::Tree,
    placer::MossBoulder {
      place_above: [grass, dirt, block![gravel], rock[0], rock[1], rock[2]].into(),
      small_weight: 1,
      medium_weight: 0,
      medium_plus_weight: 0,
      avg_per_chunk: 2.0,
      ..Default::default()
    },
  );
  g.place(
    "Cloud Forest basic jungle trees",
    PlacerStage::Tree,
    placer::BasicJungleTree {
      canopy_vines:  false,
      water_only:    false,
      extra_vines:   false,
      place_above:   [grass, dirt].into(),
      avg_per_chunk: 0.08,
    },
  );
  plant_patches(
    g,
    &[
      (block![rgen:orchidaceae], COMMON / 3.0),
      (block![rgen:bromeliads], UNCOMMON / 3.0),
      (block![rgen:pink_orchid], UNCOMMON / 3.0),
      (block![rgen:jungle_bush], UNCOMMON),
      (block![rgen:passion_flower], RARE / 3.0),
      (block![tallgrass[type = "fern"]], VERY_COMMON),
    ],
    false,
  );
  g.place_icing(
    icing_placer::Spread {
      replace:       [grass, dirt].into(),
      place:         block![rgen:mossy_carpet],
      radius:        2..=4,
      avg_per_chunk: COMMON,
    }
    .with_moss_ground(),
  );
}

pub fn flooded_rainforest(g: &mut BiomeBuilder) {
  build_jungle_base(g, biome![jungle], 0.0, vec![]);
  add_jungle_trees(
    g,
    4.0,
    vec![
      (block![rgen:bromeliads], 12),
      (block![rgen:orchidaceae], 12),
      (block![rgen:pink_orchid], 2),
    ],
    false,
    false,
    true,
  );
  add_jungle_trees(g, 0.6, vec![], false, true, true);

  let grass = block![grass];
  let dirt = block![dirt];
  let mud = block![rgen:mud];
  let gravel = block![gravel];
  let sand = block![sand];
  let ground = rgen_base::BlockFilter::from([grass, dirt, mud, gravel, sand]);
  g.set_underwater_block(mud);
  for place in [gravel, sand] {
    g.place_chunk(chunk_placer::WaterbedPatches {
      replace: [mud, gravel, sand, dirt].into(),
      place,
      radius: 4..=7,
      depth: 1..=2,
      attempts: 2,
      avg_per_chunk: 0.9,
    });
  }
  for (place, radius, avg_per_chunk) in [(sand, 3..=6, 0.65), (mud, 5..=9, 1.15)] {
    g.place_chunk(chunk_placer::Splotch {
      replace: [grass, dirt].into(),
      below_replace: ground.clone(),
      place,
      radius,
      depth: 1..=2,
      avg_per_chunk,
    });
  }
  g.place(
    "Flooded Rainforest shallow-water jungle trees",
    PlacerStage::Tree,
    placer::BasicJungleTree {
      canopy_vines:  false,
      place_above:   ground.clone(),
      avg_per_chunk: 3.0,
      water_only:    true,
      extra_vines:   true,
    },
  );
  g.place(
    "Flooded Rainforest palms",
    PlacerStage::Tree,
    placer::PalmTree { avg_per_chunk: 0.3, extra_vines: true, ..Default::default() },
  );
  g.place("Flooded Rainforest tall jungle bushes", PlacerStage::Tree, placer::TallBush {
    plantable: ground.clone(),
    ground: ground.clone(),
    plants: [block![tallgrass], block![double_plant]].into(),
    log: block![log[variant = "jungle", axis = "y"]],
    leaves: block![leaves[variant = "jungle", check_decay = false, decayable = false]],
    allow_water_under_leaves: true,
    avg_per_chunk: 1.0,
  });
  g.place(
    "Flooded Rainforest basic jungle bushes",
    PlacerStage::Tree,
    placer::BasicDryBush {
      place_above: ground.clone(),
      ground: ground.clone(),
      trunk: block![log[variant = "jungle", axis = "y"]],
      leaves: block![leaves[variant = "jungle", check_decay = false, decayable = false]],
      avg_per_chunk: 2.0,
      ..Default::default()
    },
  );
  g.place(
    "Flooded Rainforest creeping jungle leaves",
    PlacerStage::Tree,
    placer::CreepingLeaves {
      over_water:    true,
      arm_length:    3,
      place_above:   ground.clone(),
      leaves:        block![leaves[variant = "jungle", check_decay = false, decayable = false]],
      avg_per_chunk: 3.0,
    },
  );
  g.place(
    "Flooded Rainforest squat jungle bushes",
    PlacerStage::Tree,
    placer::SquatJungleBush { place_above: ground, avg_per_chunk: 2.0 },
  );
  g.place_icing(icing_placer::Clumps {
    place_above:   block![water[level = 0]].into(),
    place:         block![waterlily],
    radius:        0..=0,
    attempts:      1,
    avg_per_chunk: 3.5,
  });
  g.place_icing(icing_placer::BambooClump {
    place_above: [grass, dirt].into(),
    radius: 1..=3,
    attempts: 8,
    avg_per_chunk: 0.18,
    ..Default::default()
  });
  g.place_icing(icing_placer::Scatter {
    place_above:   [grass, dirt].into(),
    place:         block![tallgrass[type = "tall_grass"]],
    attempts:      27,
    avg_per_chunk: 3.0,
  });
  plant_patches(
    g,
    &[
      (block![rgen:jungle_bush], COMMON),
      (block![rgen:heliconia], UNCOMMON),
      (block![rgen:pink_heart], UNCOMMON),
      (block![rgen:pink_orchid], RARE),
      (block![rgen:torch_ginger], RARE),
      (block![rgen:ficus_elastica], RARE),
      (block![tallgrass[type = "tall_grass"]], 1.6),
      (block![tallgrass[type = "fern"]], 1.4),
    ],
    false,
  );
}

pub fn tropical_beach(g: &mut BiomeBuilder) {
  g.id = biome![jungle_edge];
  g.color = "#347749";
  g.set_top_block(block![sand]);
  g.set_underwater_block(block![sand]);
  // Depth sampling truncates below the upper bound. The transition block
  // contributes one block to the sandstone layer.
  g.layers[0].min_depth = 2;
  g.layers[0].max_depth = 4;
  g.underwater_layers[0].min_depth = 2;
  g.underwater_layers[0].max_depth = 4;
  g.add_layer(block![sandstone], 1, 3);
  g.add_underwater_layer(block![sandstone], 1, 3);
  g.place(
    "Tropical Beach palms",
    PlacerStage::Tree,
    placer::PalmTree { avg_per_chunk: 0.8, ..Default::default() },
  );
  g.place_icing(icing_placer::Scatter {
    place_above: block![sand].into(),
    place: block![rgen:ipomoea],
    avg_per_chunk: 0.15,
    ..Default::default()
  });
  for (name, species, avg_per_chunk, allow_cover) in [
    ("Tropical Beach fallen jungle logs", placer::DriftwoodSpecies::Jungle, 0.35, false),
    ("Tropical Beach palm driftwood", placer::DriftwoodSpecies::Palm, 0.55, true),
  ] {
    g.place(
      name,
      PlacerStage::Tree,
      placer::BetterDriftwood {
        species,
        allow_polypores: false,
        allow_cover,
        allow_stump: false,
        ground: block![sand].into(),
        avg_per_chunk,
      },
    );
  }
}

pub fn mangrove_swamp(g: &mut BiomeBuilder) {
  let mud = block![rgen:mud];
  g.id = biome![swampland];
  g.color = "#347749";
  g.set_top_block(mud);
  g.add_layer(mud, 3, 5);
  g.set_underwater_block(mud);
  g.add_underwater_layer(mud, 3, 5);
  g.place_chunk(chunk_placer::Splotch {
    replace: mud.into(),
    below_replace: mud.into(),
    place: block![sand],
    radius: 2..=4,
    depth: 1..=1,
    avg_per_chunk: 0.2,
  });
  add_mangrove_trees(g, 2.0, 0.125);
  g.place_icing(icing_placer::Reeds {
    radius: 1..=3,
    attempts: 27,
    avg_per_chunk: 0.4,
    ..Default::default()
  });
  g.place_icing(icing_placer::Clumps {
    place_above: block![water[level = 0]].into(),
    place: block![waterlily],
    radius: 0..=0,
    attempts: 1,
    avg_per_chunk: 0.45,
  });
}

pub(super) fn add_mangrove_trees(g: &mut BiomeBuilder, avg_per_chunk: f64, vine_chance: f64) {
  let mut tree = placer::MangroveTree { avg_per_chunk, vine_chance, ..Default::default() };
  tree.view = crate::feature::MANGROVE_VIEW;
  g.place("Mangrove trees", PlacerStage::Tree, tree);
}

pub fn deep_jungle_ocean(g: &mut BiomeBuilder) {
  build_jungle_base(g, biome![jungle], 1.0, vec![]);
}

pub fn deep_jungle_mushroom_island(g: &mut BiomeBuilder) {
  build_jungle_base(g, biome![jungle], 1.0, vec![]);
}
