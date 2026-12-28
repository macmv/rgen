use std::collections::HashMap;

use rgen_base::{BlockState, biome, block};

use crate::{biome::*, builder::BiomeBuilder};

type BiomeFnCategory = &'static [(u32, &'static str, BiomeFn)];

pub type BiomeComposition = Vec<BiomeBuilder>;
type ClimateTable = &'static [&'static [ClimateType]];

macro_rules! b {
  ($rarity:expr, $f:expr) => {
    ($rarity, stringify!($f), $f as BiomeFn)
  };
}

pub struct CompositionLookup {
  pub blank:          BiomeComposition,
  pub override_biome: Option<BiomeBuilder>,
  override_variants:  HashMap<GeographicType, BiomeBuilder>,
  concrete_previews:  HashMap<ClimateType, BiomeComposition>,
  pub lookup:         HashMap<(GeographicType, ClimateType), BiomeComposition>,
}

macro_rules! biome_categories {
  (
    fn build() {
      $(
        let ($geographic:expr, $climate:expr) = &[$($biome:expr),* $(,)?];
      )*
    }
  ) => {
    impl CompositionLookup {
      pub fn new(seed: u64) -> CompositionLookup {
        let mut lookup = HashMap::new();
        $(
          if lookup.insert(($geographic, $climate), composition(seed, &[$($biome),*])).is_some() {
            panic!("Duplicate biome for {:?}, {:?}", $geographic, $climate);
          }
        )*
        if let Some((climate, ecoregion)) = crate::feature::ECOREGION_OVERRIDE {
          let ecoregion_index = lookup
            .get(&(GeographicType::Standard, climate))
            .and_then(|mix| mix.iter().position(|biome| biome.name == crate::biome_identity(ecoregion).0))
            .unwrap_or_else(|| panic!("Unknown ecoregion '{}' for {:?}", ecoregion, climate));

          for geographic in [
            GeographicType::Standard,
            GeographicType::River,
            GeographicType::Canyon,
            GeographicType::Hills,
            GeographicType::Mountains,
            GeographicType::Beach,
            GeographicType::Delta,
          ] {
            if let Some(mix) = lookup.get_mut(&(geographic, climate)) {
              if !mix.is_empty() {
                // Geography tables keep corresponding ecoregion rows in order. If a
                // geography combines later ecoregions into fewer variants, use its
                // last available variant for those rows.
                let mut selected = mix.remove(ecoregion_index.min(mix.len() - 1));
                selected.rarity = 1;
                *mix = vec![selected];
              }
            }
          }
        }
        CompositionLookup {
          blank: composition(seed, &[b!(1, blank)]),
          override_biome: crate::feature::NAMED_BIOME_OVERRIDE
            .map(|(name, build)| BiomeBuilder::build(seed, name, 1, build)),
          override_variants: crate::feature::NAMED_BIOME_VARIANTS.iter()
            .filter(|(parent, _, _, _)| crate::feature::NAMED_BIOME_OVERRIDE.is_some_and(|(name, _)| crate::biome_identity(name).0 == crate::biome_identity(parent).0))
            .map(|(_, geo, name, build)| (*geo, BiomeBuilder::build(seed, name, 1, *build)))
            .collect(),
          concrete_previews: concrete_previews(seed),
          lookup,
        }
      }
    }
  };
}

impl CompositionLookup {
  pub fn override_for(&self, geographic: GeographicType) -> Option<&BiomeBuilder> {
    self
      .override_biome
      .as_ref()
      .map(|fallback| self.override_variants.get(&geographic).unwrap_or(fallback))
  }

  pub fn choose(&self, geographic: GeographicType, climate: ClimateType) -> &BiomeComposition {
    self.mix(geographic, climate).unwrap_or(&self.blank)
  }

  pub fn mix(
    &self, geographic: GeographicType, climate: ClimateType,
  ) -> Option<&BiomeComposition> {
    if !matches!(geographic, GeographicType::Ocean | GeographicType::MushroomIsland)
      && (climate != ClimateType::SubArctic || crate::feature::working_climate_mix())
      && let Some(preview) = self.concrete_previews.get(&climate)
    {
      return Some(preview);
    }
    self.lookup.get(&(geographic, climate))
  }
}

fn concrete_previews(seed: u64) -> HashMap<ClimateType, BiomeComposition> {
  let preview = |name, surface: BlockState, color| {
    let mut biome = BiomeBuilder::new(seed, name, 1);
    biome.id = biome![plains];
    biome.color = color;
    biome.set_top_block(surface);
    biome.finish();
    vec![biome]
  };
  HashMap::from([
    (
      ClimateType::WetTemperate,
      preview("wet_temperate_preview", block![concrete[color = "blue"]], "#4263A8"),
    ),
    (
      ClimateType::Monsoon,
      preview("monsoon_preview", block![concrete[color = "green"]], "#4E7336"),
    ),
    (
      ClimateType::SubArctic,
      preview("sub_arctic_preview", block![concrete[color = "gray"]], "#777777"),
    ),
  ])
}

// Climate compositions plus the GeoTest geography visualizer.
biome_categories!(
  fn build() {
    let (GeographicType::Standard, ClimateType::IceCap) = &[b!(1, glacier_error)];
    let (GeographicType::River, ClimateType::IceCap) = &[b!(1, glacier_error)];
    let (GeographicType::Canyon, ClimateType::IceCap) = &[b!(1, glacier_error)];
    let (GeographicType::Hills, ClimateType::IceCap) = &[b!(1, glacier_error)];
    let (GeographicType::Mountains, ClimateType::IceCap) = &[b!(1, glacier_error)];
    let (GeographicType::Beach, ClimateType::IceCap) = &[b!(1, glacier_error)];
    let (GeographicType::Delta, ClimateType::IceCap) = &[b!(1, glacier_error)];
    let (GeographicType::Ocean, ClimateType::IceCap) = &[b!(1, glacier_error)];
    let (GeographicType::MushroomIsland, ClimateType::IceCap) = &[b!(1, glacier_error)];

    let (GeographicType::Standard, ClimateType::Tundra) = &[b!(1, tundra)];
    let (GeographicType::River, ClimateType::Tundra) = &[b!(1, tundra)];
    let (GeographicType::Canyon, ClimateType::Tundra) = &[b!(1, tundra)];
    let (GeographicType::Hills, ClimateType::Tundra) = &[b!(1, tundra)];
    let (GeographicType::Mountains, ClimateType::Tundra) = &[b!(1, tundra)];
    let (GeographicType::Beach, ClimateType::Tundra) = &[b!(1, tundra)];
    let (GeographicType::Delta, ClimateType::Tundra) = &[b!(1, tundra)];

    // Badlands ecoregions: Painted Mesa 50%, Desert Scrub 30%, Dry Woods 20%.
    let (GeographicType::Standard, ClimateType::BadLands) =
      &[b!(50, painted_mesa), b!(30, red_scrubland), b!(20, arid_woodland)];
    let (GeographicType::River, ClimateType::BadLands) =
      &[b!(50, painted_mesa_river), b!(30, red_scrubland_river), b!(20, arid_woodland_river)];
    let (GeographicType::Canyon, ClimateType::BadLands) =
      &[b!(50, painted_mesa), b!(30, red_scrubland), b!(20, arid_woodland)];
    let (GeographicType::Hills, ClimateType::BadLands) =
      &[b!(50, painted_mesa), b!(30, painted_mesa), b!(20, painted_mesa)];
    let (GeographicType::Mountains, ClimateType::BadLands) =
      &[b!(50, painted_mesa), b!(30, painted_mesa), b!(20, painted_mesa)];
    let (GeographicType::Beach, ClimateType::BadLands) =
      &[b!(50, painted_mesa_beach), b!(30, red_rock_shore), b!(20, red_rock_shore)];
    let (GeographicType::Delta, ClimateType::BadLands) =
      &[b!(50, painted_mesa_delta), b!(30, red_reed_marsh), b!(20, red_reed_marsh)];

    // Hot Desert ecoregions: Open Dune 80%, Green Desert 10%, Salt Desert 10%.
    let (GeographicType::Standard, ClimateType::HotDesert) =
      &[b!(80, open_dune), b!(10, open_dune), b!(10, salt_flats)];
    let (GeographicType::River, ClimateType::HotDesert) =
      &[b!(80, open_dune_river), b!(10, lush_desert_river), b!(10, salt_flats_river)];
    let (GeographicType::Canyon, ClimateType::HotDesert) =
      &[b!(80, open_dune), b!(10, open_dune), b!(10, salt_flats)];
    let (GeographicType::Hills, ClimateType::HotDesert) = &[b!(100, desert_mountain)];
    let (GeographicType::Mountains, ClimateType::HotDesert) = &[b!(100, desert_mountain)];
    let (GeographicType::Beach, ClimateType::HotDesert) =
      &[b!(80, open_dune), b!(10, lush_desert_beach), b!(10, salt_flats_beach)];
    let (GeographicType::Delta, ClimateType::HotDesert) =
      &[b!(80, open_dune), b!(10, lush_desert_delta), b!(10, salt_flats_delta)];

    // Warm Temperate ecoregions from the climate page.
    let (GeographicType::Standard, ClimateType::WarmTemperate) =
      &[b!(65, woodland), b!(30, birch_woodland), b!(5, cherry_blossom_grove)];
    let (GeographicType::River, ClimateType::WarmTemperate) =
      &[b!(65, woodland_river), b!(30, birch_woodland_river), b!(5, cherry_blossom_grove_river)];
    let (GeographicType::Canyon, ClimateType::WarmTemperate) =
      &[b!(65, fern_gully), b!(30, fern_gully), b!(5, fern_gully)];
    let (GeographicType::Hills, ClimateType::WarmTemperate) =
      &[b!(65, woodland), b!(30, birch_woodland), b!(5, cherry_blossom_grove)];
    let (GeographicType::Mountains, ClimateType::WarmTemperate) =
      &[b!(65, mountain_oak), b!(30, birch_aspen), b!(5, cherry_blossom_grove_mountains)];
    let (GeographicType::Beach, ClimateType::WarmTemperate) =
      &[b!(65, woodland_beach), b!(30, birch_woodland_beach), b!(5, lavender_beach)];
    let (GeographicType::Delta, ClimateType::WarmTemperate) =
      &[b!(65, riparian_woodland), b!(30, cypress_swamp), b!(5, cypress_swamp)];

    // One solid diagnostic surface color per landform.
    let (GeographicType::MushroomIsland, ClimateType::GeoTest) = &[b!(1, geo_test_mushroom_island)];
    let (GeographicType::Ocean, ClimateType::GeoTest) = &[b!(1, geo_test_ocean)];
    let (GeographicType::Beach, ClimateType::GeoTest) = &[b!(1, geo_test_beach)];
    let (GeographicType::Delta, ClimateType::GeoTest) = &[b!(1, geo_test_delta)];
    let (GeographicType::Canyon, ClimateType::GeoTest) = &[b!(1, geo_test_canyon)];
    let (GeographicType::River, ClimateType::GeoTest) = &[b!(1, geo_test_river)];
    let (GeographicType::Standard, ClimateType::GeoTest) = &[b!(1, geo_test_standard)];
    let (GeographicType::Hills, ClimateType::GeoTest) = &[b!(1, geo_test_hills)];
    let (GeographicType::Mountains, ClimateType::GeoTest) = &[b!(1, geo_test_mountains)];

    let (GeographicType::Standard, ClimateType::Mediterranean) =
      &[b!(20, lebanon_cedar_woodland), b!(45, chaparral_flats), b!(35, open_plains)];
    let (GeographicType::River, ClimateType::Mediterranean) = &[
      b!(20, lebanon_cedar_woodland_river),
      b!(45, chaparral_flats_river),
      b!(35, open_plains_river),
    ];
    let (GeographicType::Canyon, ClimateType::Mediterranean) = &[
      b!(20, lebanon_cedar_woodland),
      b!(45, chaparral_flats),
      b!(35, open_plains),
    ];
    let (GeographicType::Hills, ClimateType::Mediterranean) = &[
      b!(20, lebanon_cedar_woodland_hills),
      b!(45, chaparral_flats_hills),
      b!(35, open_plains),
    ];
    let (GeographicType::Mountains, ClimateType::Mediterranean) = &[
      b!(20, lebanon_cedar_woodland_mountains),
      b!(45, chaparral_flats_mountains),
      b!(35, open_plains_mountains),
    ];
    let (GeographicType::Beach, ClimateType::Mediterranean) =
      &[b!(20, lebanon_cedar_woodland_beach), b!(80, coastal_dunes)];
    let (GeographicType::Delta, ClimateType::Mediterranean) =
      &[b!(20, riparian_woodland), b!(80, salt_marsh)];

    // Savanna ecoregions: Wooded Savanna 30%, Savanna Scrub 25%, Open Savanna 45%.
    let (GeographicType::Standard, ClimateType::Savanna) =
      &[b!(30, wooded_savanna), b!(25, savanna_scrub), b!(45, open_savanna)];
    let (GeographicType::River, ClimateType::Savanna) = &[
      b!(30, riparian_savanna_woodland),
      b!(25, riparian_savanna_woodland),
      b!(45, riparian_savanna_woodland),
    ];
    let (GeographicType::Canyon, ClimateType::Savanna) =
      &[b!(30, wooded_savanna), b!(25, savanna_scrub), b!(45, open_savanna)];
    let (GeographicType::Hills, ClimateType::Savanna) =
      &[b!(30, wooded_savanna), b!(25, rocky_scrubland), b!(45, open_savanna)];
    let (GeographicType::Mountains, ClimateType::Savanna) =
      &[b!(30, rocky_scrubland), b!(25, rocky_scrubland), b!(45, rocky_scrubland)];
    let (GeographicType::Beach, ClimateType::Savanna) =
      &[b!(30, wooded_savanna), b!(25, savanna_dunes), b!(45, savanna_dunes)];
    let (GeographicType::Delta, ClimateType::Savanna) =
      &[b!(30, flooded_savanna), b!(25, flooded_savanna), b!(45, flooded_savanna)];

    // Ecoregion row order: Dark Oak, Cedar Woodland, Mossy Woodland, Fungal Woodland.
    let (GeographicType::Standard, ClimateType::WetTemperate) = &[
      b!(45, dark_oak_forest),
      b!(20, wet_cedar_woodland),
      b!(33, mossy_woodland),
      b!(2, fungal_growth),
    ];
    let (GeographicType::River, ClimateType::WetTemperate) = &[
      b!(45, dark_oak_forest),
      b!(20, wet_cedar_woodland),
      b!(33, mossy_woodland),
      b!(2, fungal_growth),
    ];
    let (GeographicType::Canyon, ClimateType::WetTemperate) = &[
      b!(45, dark_oak_forest),
      b!(20, wet_cedar_woodland),
      b!(33, mossy_woodland),
      b!(2, fungal_growth),
    ];
    let (GeographicType::Hills, ClimateType::WetTemperate) = &[
      b!(45, dark_oak_forest),
      b!(20, wet_cedar_woodland),
      b!(33, mossy_woodland),
      b!(2, fungal_growth),
    ];
    let (GeographicType::Mountains, ClimateType::WetTemperate) = &[
      b!(45, montane_mountain),
      b!(20, wet_cedar_mountain),
      b!(33, montane_mountain),
      b!(2, fungal_growth),
    ];
    let (GeographicType::Beach, ClimateType::WetTemperate) = &[
      b!(45, driftwood_coast),
      b!(20, driftwood_coast),
      b!(33, driftwood_coast),
      b!(2, fungal_growth),
    ];
    let (GeographicType::Delta, ClimateType::WetTemperate) = &[
      b!(45, swamp),
      b!(20, cedar_swamp),
      b!(33, swamp),
      b!(2, fungal_growth),
    ];

    // Ecoregion row order: Monsoon Forest, Monsoon Parkland, Bamboo Woodland, Grassland.
    let (GeographicType::Standard, ClimateType::Monsoon) = &[
      b!(45, monsoon_forest),
      b!(30, monsoon_parkland),
      b!(15, mixed_bamboo_woodland),
      b!(10, elephant_grassland),
    ];
    let (GeographicType::River, ClimateType::Monsoon) = &[
      b!(45, monsoon_forest_river),
      b!(30, monsoon_forest_river),
      b!(15, mixed_bamboo_woodland_river),
      b!(10, monsoon_forest_river),
    ];
    let (GeographicType::Canyon, ClimateType::Monsoon) = &[
      b!(45, monsoon_forest),
      b!(30, monsoon_parkland),
      b!(15, mixed_bamboo_woodland),
      b!(10, elephant_grassland),
    ];
    let (GeographicType::Hills, ClimateType::Monsoon) = &[
      b!(45, monsoon_forest_hills),
      b!(30, monsoon_parkland),
      b!(15, mixed_bamboo_woodland),
      b!(10, elephant_grassland),
    ];
    let (GeographicType::Mountains, ClimateType::Monsoon) = &[
      b!(45, grassy_highlands),
      b!(30, grassy_highlands),
      b!(15, montane_forest),
      b!(10, grassy_highlands),
    ];
    let (GeographicType::Beach, ClimateType::Monsoon) = &[
      b!(45, monsoon_coast),
      b!(30, monsoon_coast),
      b!(15, monsoon_coast),
      b!(10, monsoon_coast),
    ];
    let (GeographicType::Delta, ClimateType::Monsoon) = &[
      b!(45, mangrove_swamp),
      b!(30, floodplain),
      b!(15, mangrove_swamp),
      b!(10, floodplain),
    ];

    // Ecoregion row order: Rainforest, Mangrove Rainforest, Jungle Thicket, Bamboo
    // Forest.
    let (GeographicType::Standard, ClimateType::Tropical) =
      &[b!(30, rainforest), b!(30, rainforest), b!(25, jungle_thicket), b!(15, bamboo_forest)];
    let (GeographicType::River, ClimateType::Tropical) =
      &[b!(30, river_jungle), b!(30, river_jungle), b!(25, river_jungle), b!(15, bamboo_forest)];
    let (GeographicType::Canyon, ClimateType::Tropical) =
      &[b!(30, rainforest), b!(30, rainforest), b!(25, jungle_thicket), b!(15, bamboo_forest)];
    let (GeographicType::Hills, ClimateType::Tropical) =
      &[b!(30, rainforest), b!(30, rainforest), b!(25, jungle_thicket), b!(15, bamboo_forest)];
    let (GeographicType::Mountains, ClimateType::Tropical) =
      &[b!(30, cloud_forest), b!(30, cloud_forest), b!(25, cloud_forest), b!(15, bamboo_forest)];
    let (GeographicType::Beach, ClimateType::Tropical) = &[
      b!(30, tropical_beach),
      b!(30, tropical_beach),
      b!(25, tropical_beach),
      b!(15, tropical_beach),
    ];
    let (GeographicType::Delta, ClimateType::Tropical) = &[
      b!(30, flooded_rainforest),
      b!(30, mangrove_swamp),
      b!(25, flooded_rainforest),
      b!(15, flooded_rainforest),
    ];
    let (GeographicType::Ocean, ClimateType::Tropical) = &[b!(100, deep_jungle_ocean)];
    let (GeographicType::MushroomIsland, ClimateType::Tropical) =
      &[b!(100, deep_jungle_mushroom_island)];
    // CoolTemperate ecoregions, in the order of the design table.
    let (GeographicType::Standard, ClimateType::CoolTemperate) =
      &[b!(45, seasonal_woodland), b!(30, conifer_woodland), b!(20, craglands), b!(5, bogland)];
    let (GeographicType::River, ClimateType::CoolTemperate) = &[
      b!(45, seasonal_woodland),
      b!(30, conifer_woodland_river),
      b!(20, conifer_woodland_river),
      b!(5, bogland_river),
    ];
    let (GeographicType::Canyon, ClimateType::CoolTemperate) = &[
      b!(45, seasonal_woodland),
      b!(30, conifer_woodland),
      b!(20, craglands),
      b!(5, conifer_woodland),
    ];
    let (GeographicType::Hills, ClimateType::CoolTemperate) = &[
      b!(45, seasonal_woodland),
      b!(30, conifer_woodland_hills),
      b!(20, craglands),
      b!(5, conifer_woodland_hills),
    ];
    let (GeographicType::Mountains, ClimateType::CoolTemperate) = &[
      b!(45, conifer_woodland_mountains),
      b!(30, conifer_woodland_mountains),
      b!(20, rocky_highlands),
      b!(5, rocky_highlands),
    ];
    let (GeographicType::Beach, ClimateType::CoolTemperate) = &[
      b!(45, wind_swept_beach),
      b!(30, wind_swept_beach),
      b!(20, rocky_shore),
      b!(5, rocky_shore),
    ];
    let (GeographicType::Delta, ClimateType::CoolTemperate) =
      &[b!(45, bog), b!(30, bog), b!(20, bog), b!(5, bog)];

    // Sub-Arctic ecoregions in design-table order.
    let (GeographicType::Standard, ClimateType::SubArctic) = &[
      b!(55, boreal_forest),
      b!(25, northern_birch_woodland),
      b!(5, muskeg),
      b!(15, open_boreal_woodland),
    ];
    let (GeographicType::River, ClimateType::SubArctic) = &[
      b!(55, boreal_forest),
      b!(25, northern_birch_woodland_river),
      b!(5, muskeg),
      b!(15, boreal_forest),
    ];
    let (GeographicType::Canyon, ClimateType::SubArctic) = &[
      b!(55, boreal_forest),
      b!(25, northern_birch_woodland),
      b!(5, muskeg),
      b!(15, open_boreal_woodland),
    ];
    let (GeographicType::Hills, ClimateType::SubArctic) = &[
      b!(55, boreal_forest_hills),
      b!(25, northern_birch_woodland),
      b!(5, boreal_forest),
      b!(15, open_boreal_woodland),
    ];
    let (GeographicType::Mountains, ClimateType::SubArctic) = &[
      b!(55, subalpine_forest),
      b!(25, subalpine_forest),
      b!(5, northern_highlands),
      b!(15, northern_highlands),
    ];
    let (GeographicType::Beach, ClimateType::SubArctic) = &[
      b!(55, northern_shore),
      b!(25, northern_shore),
      b!(5, northern_shore),
      b!(15, northern_shore),
    ];
    let (GeographicType::Delta, ClimateType::SubArctic) =
      &[b!(55, muskeg), b!(25, muskeg), b!(5, muskeg), b!(15, muskeg)];

    // DryTemperate ecoregions, in the order of the design table.
    let (GeographicType::Standard, ClimateType::DryTemperate) = &[
      b!(5, charred_woodland),
      b!(45, prairie),
      b!(30, shrub_steppe),
      b!(20, open_conifer_woodland),
    ];
    let (GeographicType::River, ClimateType::DryTemperate) = &[
      b!(5, charred_woodland),
      b!(45, gallery_woodland),
      b!(30, gallery_woodland),
      b!(20, gallery_woodland),
    ];
    let (GeographicType::Canyon, ClimateType::DryTemperate) = &[
      b!(5, charred_woodland),
      b!(45, prairie),
      b!(30, shrub_steppe),
      b!(20, open_conifer_woodland),
    ];
    let (GeographicType::Hills, ClimateType::DryTemperate) = &[
      b!(5, charred_woodland),
      b!(45, prairie),
      b!(30, shrub_steppe),
      b!(20, open_conifer_woodland),
    ];
    let (GeographicType::Mountains, ClimateType::DryTemperate) = &[
      b!(5, rocky_steppe),
      b!(45, rocky_steppe),
      b!(30, rocky_steppe),
      b!(20, open_conifer_woodland),
    ];
    let (GeographicType::Beach, ClimateType::DryTemperate) =
      &[b!(5, gravel_strand), b!(45, gravel_strand), b!(30, gravel_strand), b!(20, gravel_strand)];
    let (GeographicType::Delta, ClimateType::DryTemperate) =
      &[b!(5, reed_marsh), b!(45, reed_marsh), b!(30, reed_marsh), b!(20, reed_marsh)];
  }
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GeographicType {
  MushroomIsland,
  Ocean,
  Beach,
  Delta,
  Canyon,
  River,
  Standard,
  Hills,
  Mountains,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClimateType {
  IceCap,
  Tundra,
  SubArctic,
  CoolTemperate,
  DryTemperate,
  WarmTemperate,
  WetTemperate,
  Mediterranean,
  Monsoon,
  Savanna,
  HotDesert,
  BadLands,
  Tropical,
  DebugClimate,
  GeoTest,
}

impl GeographicType {
  /// Parses a snake_case name.
  pub fn from_name(name: &str) -> Option<Self> {
    match name {
      "mushroom_island" => Some(Self::MushroomIsland),
      "ocean" => Some(Self::Ocean),
      "beach" => Some(Self::Beach),
      "delta" => Some(Self::Delta),
      "canyon" => Some(Self::Canyon),
      "river" => Some(Self::River),
      "standard" => Some(Self::Standard),
      "hills" => Some(Self::Hills),
      "mountains" => Some(Self::Mountains),
      _ => None,
    }
  }
}

impl ClimateType {
  /// Parses a snake_case name.
  pub fn from_name(name: &str) -> Option<Self> {
    match name {
      "ice_cap" => Some(Self::IceCap),
      "tundra" => Some(Self::Tundra),
      "sub_arctic" => Some(Self::SubArctic),
      "cool_temperate" => Some(Self::CoolTemperate),
      "dry_temperate" => Some(Self::DryTemperate),
      "warm_temperate" => Some(Self::WarmTemperate),
      "wet_temperate" => Some(Self::WetTemperate),
      "mediterranean" => Some(Self::Mediterranean),
      "monsoon" => Some(Self::Monsoon),
      "savanna" => Some(Self::Savanna),
      "hot_desert" => Some(Self::HotDesert),
      "bad_lands" => Some(Self::BadLands),
      "tropical" => Some(Self::Tropical),
      "debug_climate" => Some(Self::DebugClimate),
      "geo_test" => Some(Self::GeoTest),
      _ => None,
    }
  }
}

use ClimateType::*;

pub(crate) fn climate_from_table(temperature: f64, humidity: f64) -> ClimateType {
  let band = |sample: f64, count: usize| ((sample * count as f64) as usize).min(count - 1);
  let row = CLIMATE_TABLE[band(humidity, CLIMATE_TABLE.len())];
  row[band(temperature, row.len())]
}

/// Near a table junction, combine the contributions of cells sharing a climate.
/// Along a straight boundary, the two sides still meet at the original cutoff.
pub(crate) fn rounded_climate_from_table(temperature: f64, humidity: f64) -> ClimateType {
  let neighborhood = |value: f64, count: usize| {
    let pos = value.clamp(0.0, 1.0) * count as f64;
    let edge = pos.round() as usize;
    let weight = (0.5 + (pos - edge as f64) / 0.8).clamp(0.0, 1.0);
    let weight = weight * weight * (3.0 - 2.0 * weight);
    (edge.saturating_sub(1), edge.min(count - 1), weight)
  };
  let (left, right, x) = neighborhood(temperature, CLIMATE_TABLE[0].len());
  let (top, bottom, y) = neighborhood(humidity, CLIMATE_TABLE.len());
  let cells = [
    (CLIMATE_TABLE[top][left], (1.0 - x) * (1.0 - y)),
    (CLIMATE_TABLE[top][right], x * (1.0 - y)),
    (CLIMATE_TABLE[bottom][left], (1.0 - x) * y),
    (CLIMATE_TABLE[bottom][right], x * y),
  ];
  let mut winner = climate_from_table(temperature, humidity);
  let score = |climate| cells.iter().filter(|(c, _)| *c == climate).map(|(_, w)| w).sum::<f64>();
  let mut best = score(winner);
  for (climate, weight) in cells {
    if weight > 0.0 && climate != winner {
      let total = score(climate);
      if total > best {
        best = total;
        winner = climate;
      }
    }
  }
  winner
}

// Humidity increases down the rows, and temperature increases across the columns.
#[rustfmt::skip]
const CLIMATE_TABLE: ClimateTable = &[
  &[IceCap, Tundra, SubArctic, DryTemperate, Savanna, HotDesert, BadLands, BadLands],
  &[IceCap, Tundra, SubArctic, DryTemperate, Savanna, HotDesert, HotDesert, BadLands],
  &[IceCap, Tundra, SubArctic, DryTemperate, DryTemperate, Savanna, HotDesert, HotDesert],
  &[IceCap, Tundra, SubArctic, CoolTemperate, WarmTemperate, Mediterranean, Savanna, HotDesert],
  &[IceCap, Tundra, SubArctic, CoolTemperate, WarmTemperate, Mediterranean, Mediterranean, Savanna],
  &[IceCap, Tundra, SubArctic, CoolTemperate, WarmTemperate, WarmTemperate, Mediterranean, Mediterranean],
  &[IceCap, Tundra, SubArctic, CoolTemperate, WarmTemperate, WarmTemperate, WarmTemperate, Mediterranean],
  &[Tundra, Tundra, SubArctic, CoolTemperate, WarmTemperate, WarmTemperate, WetTemperate, WetTemperate],
  &[Tundra, SubArctic, SubArctic, CoolTemperate, WarmTemperate, WetTemperate, WetTemperate, Monsoon],
  &[Tundra, SubArctic, CoolTemperate, CoolTemperate, WarmTemperate, WetTemperate, Monsoon, Tropical],
  &[SubArctic, SubArctic, CoolTemperate, WarmTemperate, WetTemperate, Monsoon, Tropical, Tropical],
  &[SubArctic, SubArctic, CoolTemperate, WarmTemperate, WetTemperate, Monsoon, Tropical, Tropical],
];

fn composition(seed: u64, biome: BiomeFnCategory) -> BiomeComposition {
  biome.iter().map(|(rarity, name, f)| BiomeBuilder::build(seed, name, *rarity, *f)).collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn composition() { CompositionLookup::new(0); }

  #[test]
  fn rounding_preserves_cell_centers_and_connects_diagonal_warm_temperate_cells() {
    for (h, row) in CLIMATE_TABLE.iter().enumerate() {
      for (t, climate) in row.iter().enumerate() {
        assert_eq!(rounded_climate_from_table((t as f64 + 0.5) / 8.0, (h as f64 + 0.5) / 12.0), *climate);
      }
    }
    // T4/T5 at H9/H10: two Warm Temperate cells meet diagonally.
    for dt in [-0.04, 0.04] {
      for dh in [-0.04, 0.04] {
        assert_eq!(rounded_climate_from_table((4.0 + dt) / 8.0, (10.0 + dh) / 12.0), WarmTemperate);
      }
    }
  }

  #[test]
  fn dry_cold_to_warm_crossing_follows_temperature_columns() {
    let sequence = std::array::from_fn(|column| {
      climate_from_table((column as f64 + 0.5) / 8.0, 0.0)
    });
    assert_eq!(
      sequence,
      [IceCap, Tundra, SubArctic, DryTemperate, Savanna, HotDesert, BadLands, BadLands]
    );
  }

  #[test]
  fn t5_h7_is_warm_temperate() {
    assert_eq!(climate_from_table(4.5 / 8.0, 7.5 / 12.0), WarmTemperate);
  }

  #[test]
  fn test_mix_covers_the_climate_table() {
    let lookup = CompositionLookup::new(0);
    for (row_index, row) in CLIMATE_TABLE.iter().enumerate() {
      let humidity = (row_index as f64 + 0.5) / CLIMATE_TABLE.len() as f64;
      for (column_index, &climate) in row.iter().enumerate() {
        let temperature = (column_index as f64 + 0.5) / row.len() as f64;
        assert_eq!(climate_from_table(temperature, humidity), climate);
        assert!(lookup.mix(GeographicType::Standard, climate).is_some());
      }
    }
  }

  #[test]
  fn badlands_variants_are_selected_in_full_mix() {
    let lookup = CompositionLookup::new(0);
    assert_eq!(
      lookup.choose(GeographicType::River, ClimateType::BadLands)[0].name,
      "painted_mesa(river)"
    );
    assert_eq!(
      lookup.choose(GeographicType::Standard, ClimateType::BadLands)[0].name,
      "painted_mesa"
    );
    assert!(lookup.override_for(GeographicType::Standard).is_none());
    let delta = &lookup.choose(GeographicType::Delta, ClimateType::BadLands)[0];
    assert_eq!(delta.name, "painted_mesa(delta)");
    assert_eq!(delta.display_name, "Painted Mesa");
    assert_eq!(crate::biome_identity("painted_mesa_delta"), (delta.name, delta.display_name));
    assert_eq!(crate::biome_identity("desert_mountain"), ("desert_mountain", "Desert Mountain"));
    assert_eq!(delta.top_block(), rgen_base::block![rgen:packed_mud]);
    assert_eq!(delta.underwater_layers[0].state, rgen_base::block![sand[variant = "red_sand"]]);
    assert_eq!(
      delta.underwater_layers[1].state,
      rgen_base::block![stained_hardened_clay[color = "orange"]]
    );
    assert_eq!(
      (delta.underwater_layers[1].min_depth, delta.underwater_layers[1].max_depth),
      (2, 3)
    );
    assert!(lookup.override_for(GeographicType::River).is_none());
    assert!(lookup.override_for(GeographicType::Delta).is_none());
  }
}
