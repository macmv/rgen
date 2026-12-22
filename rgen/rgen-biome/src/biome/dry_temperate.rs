use std::ops::RangeInclusive;

use icing_placer::DriedGrassColor::Green;
use rgen_base::{BlockFilter, BlockState, biome, block};
use rgen_placer::{chunk_placer, icing_placer, placer};

use super::temperate::{woodland_banks, woodland_riverbed};
use crate::builder::{BiomeBuilder, PlacerStage};

fn soil() -> BlockFilter {
  [block![grass], block![dirt], block![dirt[variant = "coarse_dirt"]]].into()
}

fn grass_over_dirt(g: &mut BiomeBuilder, color: &'static str) {
  g.color = color;
  g.set_top_block(block![grass]);
  g.set_underwater_block(block![dirt]);
  g.add_layer(block![dirt], 2, 5);
}

fn patch(
  g: &mut BiomeBuilder,
  replace: BlockFilter,
  place: BlockState,
  radius: RangeInclusive<u8>,
  rate: f64,
) {
  g.place_chunk(chunk_placer::Splotch {
    below_replace: replace.clone(),
    replace,
    place,
    radius,
    depth: 1..=1,
    avg_per_chunk: rate,
  });
}

fn clumps(
  g: &mut BiomeBuilder,
  ground: BlockFilter,
  place: BlockState,
  radius: RangeInclusive<u8>,
  rate: f64,
) {
  g.place_icing(icing_placer::Clumps {
    place_above: ground,
    place,
    radius,
    attempts: 25,
    avg_per_chunk: rate,
  });
}

fn tall_grass(g: &mut BiomeBuilder, rate: f64) {
  clumps(g, soil(), block![tallgrass[type = "tall_grass"]], 3..=5, rate);
}

fn mixed_grass(g: &mut BiomeBuilder, ferns: bool, rate: f64) {
  let (short, lower) = if ferns {
    (
      block![tallgrass[type = "fern"]],
      block![double_plant[variant = "double_fern", half = "lower"]],
    )
  } else {
    (
      block![tallgrass[type = "tall_grass"]],
      block![double_plant[variant = "double_grass", half = "lower"]],
    )
  };
  g.place_icing(icing_placer::GrassClumps {
    place_above:      soil(),
    place_short:      short,
    place_tall_lower: lower,
    place_tall_upper: block![double_plant[half = "upper"]],
    radius:           3..=5,
    attempts:         40,
    avg_per_chunk:    rate,
  });
}

fn dried_grass(g: &mut BiomeBuilder, colors: &[icing_placer::DriedGrassColor], rate: f64) {
  g.place_icing(
    icing_placer::DriedGrassClumps {
      place_above:   soil(),
      radius:        2..=4,
      attempts:      25,
      avg_per_chunk: rate,
    }
    .short_only(colors),
  );
}

fn oak(rate: f64) -> placer::BasicTree {
  placer::BasicTree {
    place_above: soil(),
    trunk: block![log[variant = "oak", axis = "y"]],
    leaves: block![leaves[variant = "oak", check_decay = false, decayable = true]],
    avg_per_chunk: rate,
    ..Default::default()
  }
}

fn birch(rate: f64) -> placer::BasicTree {
  placer::BasicTree {
    trunk: block![log[variant = "birch", axis = "y"]],
    leaves: block![leaves[variant = "birch", check_decay = false, decayable = true]],
    ..oak(rate)
  }
}

fn tall_bush(
  g: &mut BiomeBuilder,
  name: &'static str,
  log: BlockState,
  leaves: BlockState,
  ground: BlockFilter,
  rate: f64,
  allow_water_under_leaves: bool,
) {
  g.place(
    name,
    PlacerStage::Tree,
    placer::TallBush {
      ground,
      plantable: soil(),
      plants: [
        block![tallgrass],
        block![double_plant],
        block![rgen:dried_grass],
        block![rgen:salt_marsh_grass],
      ]
      .into(),
      log,
      leaves,
      allow_water_under_leaves,
      avg_per_chunk: rate,
    },
  );
}

fn boulders(g: &mut BiomeBuilder, ground: BlockFilter, rate: f64) {
  g.place(
    "Boulders",
    PlacerStage::Tree,
    placer::MossBoulder { place_above: ground, avg_per_chunk: rate, ..Default::default() },
  );
}

pub fn charred_woodland(g: &mut BiomeBuilder) {
  let scorched = block![rgen:scorched_dirt];
  let coarse = block![dirt[variant = "coarse_dirt"]];
  let grass = block![grass];
  let gravel = block![gravel];
  g.id = biome![plains];
  g.color = "#a98150";
  g.set_top_block(scorched);
  g.add_layer(coarse, 2, 5);
  g.set_underwater_block(coarse);

  patch(g, scorched.into(), grass, 1..=3, 0.25);
  patch(g, scorched.into(), gravel, 1..=3, 0.3);
  g.place(
    "Charred Woodland burned trees",
    PlacerStage::Tree,
    placer::BurnedSeasonalTree {
      place_above:   [scorched, coarse, grass].into(),
      avg_per_chunk: 5.0,
    },
  );
  g.place_icing(icing_placer::Fire {
    place_above:   scorched.into(),
    hazards:       block![rgen:log2[variant = "burned_tree"]].into(),
    avg_per_chunk: 0.08,
  });
  clumps(g, [scorched, coarse, grass].into(), block![rgen:fireweed], 2..=5, 6.0);
}

pub fn prairie(g: &mut BiomeBuilder) {
  g.id = biome![plains];
  grass_over_dirt(g, "#ffe597");
  tall_grass(g, 2.4);
  dried_grass(g, &[Green], 1.4);
  g.place_icing(icing_placer::DoubleClumps {
    place_above:   soil(),
    lower:         block![double_plant[half = "lower", variant = "sunflower"]],
    upper:         block![double_plant[half = "upper", variant = "sunflower"]],
    radius:        6..=9,
    attempts:      85,
    avg_per_chunk: 0.05,
  });
  g.place_icing(icing_placer::Scatter {
    place_above:   soil(),
    place:         block![yellow_flower[type = "dandelion"]],
    attempts:      9,
    avg_per_chunk: 0.3,
  });
  g.place("Prairie oak groves", PlacerStage::Tree, placer::OakGrove(oak(0.01)));
}

pub fn shrub_steppe(g: &mut BiomeBuilder) {
  g.id = biome![extreme_hills];
  grass_over_dirt(g, "#d9c473");
  g.place(
    "Steppe small cedar",
    PlacerStage::Tree,
    placer::CedarTree {
      growable_mix: soil(),
      ground_mix: soil(),
      large_chance: 0,
      medium_chance: 0,
      small_chance: 100,
      avg_per_chunk: 0.1,
      ..Default::default()
    },
  );
  g.place("Steppe oak", PlacerStage::Tree, oak(0.05));
  dried_grass(g, &[Green], 1.6);
  tall_grass(g, 1.3);
  g.place(
    "Steppe oak leaf bushes",
    PlacerStage::Tree,
    placer::LeafClumps {
      place_above:   soil(),
      leaves:        block![leaves[variant = "oak", check_decay = false, decayable = false]],
      avg_per_chunk: 0.15,
    },
  );
  tall_bush(
    g,
    "Steppe tall cedar bushes",
    block![rgen:log[variant = "cedar", axis = "y"]],
    block![rgen:leaves[variant = "cedar", check_decay = false, decayable = false]],
    soil(),
    0.1,
    false,
  );
}

pub fn open_conifer_woodland(g: &mut BiomeBuilder) {
  g.id = biome![taiga];
  grass_over_dirt(g, "#eccc76");
  g.place(
    "Open woodland cedar",
    PlacerStage::Tree,
    placer::CedarTree {
      ground_mix: soil(),
      growable_mix: soil(),
      roots: false,
      root_podzol: false,
      avg_per_chunk: 0.9,
      ..Default::default()
    },
  );
  g.place(
    "Open woodland spruce",
    PlacerStage::Tree,
    placer::SpruceTree { place_above: soil(), avg_per_chunk: 0.375, ..Default::default() },
  );
  g.place(
    "Open woodland fir",
    PlacerStage::Tree,
    placer::FirTree { place_above: soil(), avg_per_chunk: 0.225, scatter_needles: false },
  );
  g.place(
    "Burned seasonal trunks",
    PlacerStage::Tree,
    placer::BurnedSeasonalTree { place_above: soil(), avg_per_chunk: 0.04 },
  );
  for (name, log, cover, cover_chance) in [
    (
      "Open woodland fir deadwood",
      block![rgen:log[variant = "fir", axis = "y"]],
      block![rgen:covered_fir_log[axis = "y"]],
      7,
    ),
    (
      "Open woodland oak deadwood",
      block![log[variant = "oak", axis = "y"]],
      block![rgen:covered_oak_log[axis = "y"]],
      7,
    ),
    (
      "Open woodland cedar deadwood",
      block![rgen:log[variant = "cedar", axis = "y"]],
      block![rgen:log[variant = "cedar", axis = "y"]],
      10,
    ),
  ] {
    g.place(
      name,
      PlacerStage::Tree,
      placer::LogAndStump {
        log,
        moss_log: cover,
        chance_of_moss: cover_chance,
        is_shrooms: false,
        avg_per_chunk: 0.4 / 3.0,
        ..Default::default()
      },
    );
  }
  for (name, log, leaves, rate) in [
    (
      "Open woodland tall cedar bush",
      block![rgen:log[variant = "cedar", axis = "y"]],
      block![rgen:leaves[variant = "cedar", check_decay = false, decayable = false]],
      0.3,
    ),
    (
      "Open woodland tall spruce bush",
      block![log[variant = "spruce", axis = "y"]],
      block![leaves[variant = "spruce", check_decay = false, decayable = false]],
      0.125,
    ),
    (
      "Open woodland tall fir bush",
      block![rgen:log[variant = "fir", axis = "y"]],
      block![rgen:leaves[variant = "fir", check_decay = false, decayable = false]],
      0.075,
    ),
  ] {
    tall_bush(g, name, log, leaves, soil(), rate, false);
  }
  for flower in [
    block![yellow_flower],
    block![red_flower[type = "poppy"]],
    block![red_flower[type = "oxeye_daisy"]],
  ] {
    g.place_icing(icing_placer::Scatter {
      place_above:   soil(),
      place:         flower,
      attempts:      25,
      avg_per_chunk: 0.25,
    });
  }
  tall_grass(g, 1.6);
  dried_grass(g, &[Green], 1.2);
}

pub fn gallery_woodland(g: &mut BiomeBuilder) {
  g.id = biome![forest];
  grass_over_dirt(g, "#b6e6a1");
  woodland_banks(g);
  woodland_riverbed(
    g,
    [block![cobblestone], block![gravel], block![stone], block![stone[variant = "andesite"]]],
  );
  g.place_chunk(chunk_placer::ShorelineSplotch {
    replace:       [block![grass], block![dirt], block![gravel], block![sand]].into(),
    place:         vec![block![rgen:mud]],
    radius:        1..=3,
    attempts:      1,
    avg_per_chunk: 0.8,
  });
  patch(g, soil(), block![rgen:mud], 1..=2, 0.15);
  g.place_icing(icing_placer::Reeds { avg_per_chunk: 3.0, ..Default::default() });
  mixed_grass(g, false, 2.0);
  mixed_grass(g, true, 2.0);
  g.place("Gallery oak", PlacerStage::Tree, oak(0.8));
  g.place("Gallery birch with polypore", PlacerStage::Tree, placer::TreeWithPolypore(birch(0.3)));
  for (name, tall_name, log, covered) in [
    (
      "Gallery oak deadwood",
      "Gallery tall oak stump",
      block![log[variant = "oak", axis = "y"]],
      block![rgen:covered_oak_log[axis = "y"]],
    ),
    (
      "Gallery birch deadwood",
      "Gallery tall birch stump",
      block![log[variant = "birch", axis = "y"]],
      block![rgen:covered_birch_log[axis = "y"]],
    ),
  ] {
    g.place(
      name,
      PlacerStage::Tree,
      placer::LogAndStump {
        log,
        moss_log: covered,
        avg_per_chunk: 0.25,
        chance_of_moss: 7,
        ..Default::default()
      },
    );
    g.place(
      tall_name,
      PlacerStage::Tree,
      placer::TallStump { place_above: soil(), log, covered_log: covered, avg_per_chunk: 0.15 },
    );
  }
  boulders(g, soil(), 0.2);
}

pub fn rocky_steppe(g: &mut BiomeBuilder) {
  g.id = biome![extreme_hills];
  grass_over_dirt(g, "#c5a1e9");
  let stone = block![stone];
  let andesite = block![stone[variant = "andesite"]];
  let cobble = block![cobblestone];
  let ground: BlockFilter = [
    stone,
    andesite,
    cobble,
    block![gravel],
    block![grass],
    block![dirt],
    block![dirt[variant = "coarse_dirt"]],
  ]
  .into();
  for place in [stone, block![gravel], block![dirt[variant = "coarse_dirt"]]] {
    patch(g, soil(), place, 2..=4, 0.8);
  }
  g.place_chunk(chunk_placer::RockSurface {
    avg_per_chunk: 0.2,
    size:          12,
    mix_in:        vec![stone, andesite, cobble],
  });
  boulders(g, ground.clone(), 0.15);
  g.place_chunk(chunk_placer::LargeBoulder {
    ground:        ground.clone(),
    materials:     vec![stone, andesite, cobble],
    avg_per_chunk: 0.07,
  });
  g.place(
    "Rocky Steppe cedar",
    PlacerStage::Tree,
    placer::CedarTree {
      ground_mix: ground.clone(),
      growable_mix: soil(),
      avg_per_chunk: 0.2,
      ..Default::default()
    },
  );
  g.place(
    "Rocky Steppe spruce",
    PlacerStage::Tree,
    placer::SpruceTree { place_above: ground.clone(), avg_per_chunk: 0.2, ..Default::default() },
  );
  for (name, log) in [
    ("Rocky Steppe fallen cedar", block![rgen:log[variant = "cedar"]]),
    ("Rocky Steppe fallen spruce", block![log[variant = "spruce"]]),
  ] {
    g.place(
      name,
      PlacerStage::Tree,
      placer::LongLog { log, ground: ground.clone(), avg_per_chunk: 0.035 },
    );
  }
  mixed_grass(g, false, 1.4);
}

pub fn gravel_strand(g: &mut BiomeBuilder) {
  g.id = biome![stone_beach];
  g.color = "#e8daa3";
  let gravel = block![gravel];
  let sand = block![sand];
  let ground: BlockFilter = [gravel, sand].into();
  g.set_top_block(gravel);
  g.add_layer(gravel, 3, 5);
  g.set_underwater_block(gravel);
  patch(g, gravel.into(), sand, 1..=3, 0.2);
  for (name, species) in [
    ("Strand spruce driftwood", placer::DriftwoodSpecies::Spruce),
    ("Strand fir driftwood", placer::DriftwoodSpecies::Fir),
    ("Strand oak driftwood", placer::DriftwoodSpecies::Oak),
  ] {
    g.place(
      name,
      PlacerStage::Tree,
      placer::BetterDriftwood {
        species,
        ground: ground.clone(),
        allow_cover: false,
        allow_polypores: false,
        allow_stump: false,
        avg_per_chunk: 0.2 / 3.0,
      },
    );
  }
  boulders(g, ground, 0.03);
  clumps(g, sand.into(), block![rgen:dune_grass[variant = "a"]], 2..=4, 1.0);
  g.place_icing(icing_placer::Scatter {
    place_above:   [gravel, sand].into(),
    place:         block![rgen:salt_marsh_grass],
    attempts:      24,
    avg_per_chunk: 1.0,
  });
}

pub fn reed_marsh(g: &mut BiomeBuilder) {
  g.id = biome![swampland];
  grass_over_dirt(g, "#a1e3e8");
  let mud = block![rgen:mud];
  let clay = block![clay];
  let gravel = block![gravel];
  let dirt = block![dirt];
  g.set_underwater_block(dirt);
  g.add_underwater_layer(gravel, 1, 3);
  for (place, rate) in [(mud, 2.0), (clay, 1.0)] {
    patch(g, soil(), place, 2..=5, rate);
  }
  for (place, rate) in [(dirt, 1.5), (clay, 1.0), (gravel, 0.7), (mud, 0.5)] {
    g.place_chunk(chunk_placer::WaterbedPatches {
      replace: [dirt, clay, gravel, mud].into(),
      place,
      radius: 2..=4,
      depth: 1..=1,
      attempts: 12,
      avg_per_chunk: rate,
    });
  }
  g.place("Marsh oak", PlacerStage::Tree, oak(0.05));
  g.place("Marsh birch", PlacerStage::Tree, birch(0.05));
  let ground: BlockFilter = [block![grass], dirt, mud, clay, gravel].into();
  g.place(
    "Marsh willow",
    PlacerStage::Tree,
    placer::WillowTree {
      ground:        ground.clone(),
      plantable:     soil(),
      plants:        [block![tallgrass], block![double_plant], block![rgen:salt_marsh_grass]]
        .into(),
      log:           block![log[variant = "birch", axis = "y"]],
      leaves:        block![leaves[variant = "birch", check_decay = false, decayable = false]],
      avg_per_chunk: 0.3,
    },
  );
  tall_bush(
    g,
    "Marsh tall oak bush",
    block![log[variant = "oak", axis = "y"]],
    block![leaves[variant = "oak", check_decay = false, decayable = false]],
    ground.clone(),
    0.6,
    true,
  );
  tall_bush(
    g,
    "Marsh tall fir bush",
    block![rgen:log[variant = "fir", axis = "y"]],
    block![rgen:leaves[variant = "fir", check_decay = false, decayable = false]],
    ground,
    0.3,
    true,
  );
  g.place_icing(icing_placer::Reeds { avg_per_chunk: 7.0, ..Default::default() });
  clumps(g, [block![grass], dirt, gravel].into(), block![rgen:salt_marsh_grass], 2..=5, 4.0);
  g.place_icing(icing_placer::Scatter {
    place_above:   soil(),
    place:         block![tallgrass[type = "fern"]],
    attempts:      12,
    avg_per_chunk: 0.2,
  });
  mixed_grass(g, false, 2.5);
  dried_grass(g, &[Green], 0.25);
}
