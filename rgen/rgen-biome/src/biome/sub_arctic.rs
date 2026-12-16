use rgen_base::{BlockFilter, biome, block};
use rgen_placer::{chunk_placer, icing_placer, placer};

use crate::builder::{BiomeBuilder, PlacerStage};

pub fn boreal_forest(g: &mut BiomeBuilder) {
  g.id = biome![taiga_cold];
  g.color = "#b49de0";
  forest_surface(g);

  let grass = block![grass];
  let podzol = block![dirt[variant = "podzol"]];
  let soils = forest_soils();
  for material in [block![gravel], podzol] {
    g.place_chunk(chunk_placer::MixedSplotch {
      replace: grass.into(),
      below_replace: soils.clone(),
      place: vec![material],
      avg_per_chunk: 0.25,
      radius: 2..=3,
      depth: 1..=1,
    }.elongated(0.4));
  }

  add_conifers(g, &soils, 5.4, 0.6, true);
  for (name, species, avg_per_chunk) in [
    ("Boreal spruce fallen logs and stumps", placer::DriftwoodSpecies::Spruce, 0.45),
    ("Boreal fir fallen logs and stumps", placer::DriftwoodSpecies::Fir, 0.05),
  ] {
    g.place(name, PlacerStage::Tree, placer::BetterDriftwood {
      species,
      allow_polypores: false,
      allow_cover: false,
      allow_stump: true,
      ground: soils.clone(),
      avg_per_chunk,
    });
  }
  add_bushes(g, &soils, [0.27, 0.03, 0.0], [0.0; 3]);
  add_understory(g, 0.6, 1.2, 0.0);
  g.place_icing(icing_placer::DoubleClumps {
    place_above: [grass, block![dirt]].into(),
    lower: block![double_plant[variant = "double_fern", half = "lower"]],
    upper: block![double_plant[half = "upper"]],
    radius: 2..=3,
    attempts: 12,
    avg_per_chunk: 0.35,
  });
}

pub fn boreal_forest_hills(g: &mut BiomeBuilder) {
  boreal_forest(g);
  for size in 7..=9 {
    g.place_chunk(chunk_placer::RockSurface {
      avg_per_chunk: 0.2,
      size,
      mix_in: rock_mix(),
    });
  }
}

pub fn subalpine_forest(g: &mut BiomeBuilder) {
  g.id = biome![taiga_cold_hills];
  g.color = "#e7cba1";
  forest_surface(g);

  let soils = forest_soils();
  let rock_ground = soils.clone()
    | BlockFilter::from([block![gravel], block![stone], block![cobblestone]]);
  let mut boulder_mix = rock_mix();
  boulder_mix.extend([block![stone], block![stone], block![mossy_cobblestone]]);
  g.place_chunk(chunk_placer::RockSurface {
    avg_per_chunk: 0.8,
    size: 11,
    mix_in: rock_mix(),
  });
  g.place_chunk(chunk_placer::LargeBoulder {
    ground: rock_ground.clone(),
    materials: boulder_mix.clone(),
    avg_per_chunk: 0.5,
  });
  g.place("Subalpine boulders", PlacerStage::Tree, placer::MossBoulder {
    place_above: rock_ground.clone(),
    structure_mix: boulder_mix,
    avg_per_chunk: 3.0,
    ..Default::default()
  });
  add_conifers(g, &soils, 1.6, 0.4, false);
  add_bushes(g, &soils, [1.5, 0.4, 0.1], [0.75, 0.2, 0.05]);
  g.place_icing(icing_placer::ScatteredMountainSnow {
    solid_ground: rock_ground | BlockFilter::from([block![mossy_cobblestone], block![snow]]),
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
    ground: ground.clone(),
    fill: block![ice],
    avg_per_chunk: 0.6,
  });
  g.place_chunk(chunk_placer::MixedSplotch {
    replace: gravel.into(),
    below_replace: ground.clone(),
    place: vec![sand],
    avg_per_chunk: 0.05,
    radius: 2..=3,
    depth: 1..=1,
  }.elongated(0.45));
  g.place("Northern shore boulders", PlacerStage::Tree, placer::MossBoulder {
    place_above: [gravel, stone].into(),
    structure_mix: rock_mix(),
    avg_per_chunk: 0.15,
    ..Default::default()
  });
  g.place("Northern shore fir driftwood", PlacerStage::Tree, placer::BetterDriftwood {
    species: placer::DriftwoodSpecies::Fir,
    ground,
    allow_cover: false,
    allow_polypores: false,
    allow_stump: false,
    avg_per_chunk: 0.15,
  });
  g.place_icing(icing_placer::Clumps {
    place_above: [gravel, sand].into(),
    place: block![rgen:dune_grass[variant = "a"]],
    radius: 1..=3,
    attempts: 10,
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

fn add_conifers(g: &mut BiomeBuilder, soils: &BlockFilter, spruce: f64, fir: f64, scatter_needles: bool) {
  g.place("Spruce trees", PlacerStage::Tree, placer::SpruceTree {
    place_above: soils.clone(),
    avg_per_chunk: spruce,
    scatter_needles,
    ..Default::default()
  });
  g.place("Fir trees", PlacerStage::Tree, placer::FirTree {
    place_above: soils.clone(),
    avg_per_chunk: fir,
    scatter_needles,
  });
}

fn add_bushes(g: &mut BiomeBuilder, soils: &BlockFilter, tall: [f64; 3], basic: [f64; 3]) {
  let species = [
    ("Tall spruce bushes", "Basic spruce bushes", block![log[variant = "spruce", axis = "y"]],
      block![leaves[variant = "spruce", check_decay = false, decayable = false]]),
    ("Tall fir bushes", "Basic fir bushes", block![rgen:log[variant = "fir", axis = "y"]],
      block![rgen:leaves[variant = "fir", check_decay = false, decayable = false]]),
    ("Tall birch bushes", "Basic birch bushes", block![log[variant = "birch", axis = "y"]],
      block![leaves[variant = "birch", check_decay = false, decayable = false]]),
  ];
  for (index, (tall_name, basic_name, log, leaves)) in species.into_iter().enumerate() {
    if tall[index] > 0.0 {
      g.place(tall_name, PlacerStage::Tree, placer::TallBush {
        ground: soils.clone(),
        plantable: soils.clone(),
        plants: [block![tallgrass], block![double_plant]].into(),
        log,
        leaves,
        allow_water_under_leaves: false,
        avg_per_chunk: tall[index],
      });
    }
    if basic[index] > 0.0 {
      g.place(basic_name, PlacerStage::Tree, placer::BasicDryBush {
        place_above: soils.clone(),
        ground: soils.clone(),
        trunk: log,
        leaves,
        avg_per_chunk: basic[index],
        ..Default::default()
      });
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

macro_rules! placeholder_biomes {
  ($($name:ident => $color:literal, $biome:ident),* $(,)?) => {
    $(pub fn $name(g: &mut BiomeBuilder) {
      g.id = biome![$biome];
      g.color = $color;
      forest_surface(g);
    })*
  };
}

placeholder_biomes! {
  northern_birch_woodland => "#e4dfa8", taiga,
  muskeg => "#e9a1d9", redwood_taiga,
  open_boreal_woodland => "#fff0ca", taiga,
  northern_highlands => "#e8a6a1", extreme_hills,
}
