use std::{collections::HashMap, fmt};

use crate::{biome::*, builder::BiomeBuilder, climate_data::DATA};

pub type BiomeComposition = Vec<BiomeBuilder>;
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
      "mountain" | "mountains" => Some(Self::Mountains),
      _ => None,
    }
  }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClimateType(pub(crate) usize);

impl fmt::Debug for ClimateType {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.name())
  }
}

impl ClimateType {
  pub const GEO_TEST: Self = Self(usize::MAX);
  pub const DEBUG: Self = Self(usize::MAX - 1);

  pub fn all() -> impl Iterator<Item = Self> {
    (0..DATA.climates.len()).map(Self)
  }

  pub fn name(self) -> &'static str {
    match self {
      Self::GEO_TEST => "Geo Test",
      Self::DEBUG => "Debug Climate",
      Self(i) => &DATA.climates[i].name,
    }
  }

  pub fn color(self) -> u32 {
    // Same fallback palette as the local climate editor when JSON color is null.
    const PALETTE: [u32; 14] = [
      0xdceefa, 0x9fcfe7, 0xbab1da, 0xdbc5a6, 0xead080, 0xa5d7c2, 0xc1dc96, 0x70b6aa, 0xedb5a2,
      0xf2a353, 0x94c5d8, 0xdbdf82, 0x9bc780, 0x58b48b,
    ];
    match self {
      Self::GEO_TEST => 0xffffff,
      Self::DEBUG => 0xff00ff,
      Self(i) => DATA.climates[i]
        .color
        .as_ref()
        .map_or(PALETTE[i % PALETTE.len()], |s| u32::from_str_radix(&s[1..], 16).unwrap()),
    }
  }

  pub fn from_name(name: &str) -> Option<Self> {
    let normalize = |s: &str| s.to_lowercase().replace([' ', '_', '-'], "");
    let key = normalize(name);
    let find = |key: &str| {
      Self::all().chain([Self::DEBUG, Self::GEO_TEST]).find(|c| normalize(c.name()) == key)
    };
    find(&key).or_else(|| {
      // Existing worlds may have saved one of the old override names.
      find(match key.as_str() {
        "monsoon" => "tropicalmonsoon",
        "savanna" => "drytropical",
        "tropical" => "wettropical",
        "badlands" => "hotdesert",
        _ => return None,
      })
    })
  }
}

pub struct CompositionLookup {
  pub blank: BiomeComposition,
  pub override_biome: Option<BiomeBuilder>,
  override_variants: HashMap<GeographicType, BiomeBuilder>,
  pub lookup: HashMap<(GeographicType, ClimateType), BiomeComposition>,
  pub region_names: HashMap<ClimateType, Vec<&'static str>>,
}

impl CompositionLookup {
  pub fn new(seed: u64) -> Self {
    use GeographicType::*;
    let mut lookup = HashMap::new();
    let mut region_names = HashMap::new();
    for climate in ClimateType::all() {
      let definition = &DATA.climates[climate.0];
      let forced = crate::feature::ECOREGION_OVERRIDE.filter(|(c, _)| *c == climate);
      let members: Vec<_> = definition
        .ecoregions
        .iter()
        .filter(|m| {
          m.percentage > 0
            && forced.is_none_or(|(_, n)| m.name == n || DATA.regions[&m.name][&Standard].0 == n)
        })
        .collect();
      assert!(!members.is_empty(), "no selectable ecoregions for {}", definition.name);
      region_names.insert(climate, members.iter().map(|m| m.name.as_str()).collect());
      for geo in [Standard, Hills, Mountains, River, Canyon, Beach, Delta] {
        let biomes = members
          .iter()
          .map(|m| {
            let variants = &DATA.regions[&m.name];
            let (id, build) = variants.get(&geo).unwrap_or(&variants[&Standard]);
            BiomeBuilder::build(seed, id, m.percentage, *build)
          })
          .collect();
        lookup.insert((geo, climate), biomes);
      }
      for (&geo, &(id, build)) in &DATA.overrides[climate.0] {
        lookup.insert((geo, climate), vec![BiomeBuilder::build(seed, id, 1, build)]);
      }
    }
    for (geo, id) in [
      (Standard, "geo_test_standard"),
      (Hills, "geo_test_hills"),
      (Mountains, "geo_test_mountains"),
      (River, "geo_test_river"),
      (Canyon, "geo_test_canyon"),
      (Beach, "geo_test_beach"),
      (Delta, "geo_test_delta"),
      (Ocean, "geo_test_ocean"),
      (MushroomIsland, "geo_test_mushroom_island"),
    ] {
      let (_, build) = crate::catalog_builder(id).unwrap();
      lookup.insert((geo, ClimateType::GEO_TEST), vec![BiomeBuilder::build(seed, id, 1, build)]);
    }
    region_names.insert(ClimateType::GEO_TEST, vec!["Geo Test"]);
    Self {
      blank: vec![BiomeBuilder::build(seed, "blank", 1, blank)],
      override_biome: crate::feature::NAMED_BIOME_OVERRIDE
        .map(|(id, build)| BiomeBuilder::build(seed, id, 1, build)),
      override_variants: crate::feature::NAMED_BIOME_VARIANTS
        .iter()
        .filter(|(parent, _, _, _)| {
          crate::feature::NAMED_BIOME_OVERRIDE
            .is_some_and(|(id, _)| crate::biome_identity(id).0 == crate::biome_identity(parent).0)
        })
        .map(|&(_, geo, id, build)| (geo, BiomeBuilder::build(seed, id, 1, build)))
        .collect(),
      lookup,
      region_names,
    }
  }

  pub fn override_for(&self, geographic: GeographicType) -> Option<&BiomeBuilder> {
    self.override_biome.as_ref().map(|b| self.override_variants.get(&geographic).unwrap_or(b))
  }

  pub fn choose(&self, geo: GeographicType, climate: ClimateType) -> &BiomeComposition {
    self.lookup.get(&(geo, climate)).unwrap_or(&self.blank)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn json_ecoregions_keep_their_weights_and_geographic_builders() {
    let lookup = CompositionLookup::new(0);
    for climate in ClimateType::all() {
      let def = &DATA.climates[climate.0];
      let members: Vec<_> = def.ecoregions.iter().filter(|m| m.percentage > 0).collect();
      for g in [
        GeographicType::Standard,
        GeographicType::Hills,
        GeographicType::Mountains,
        GeographicType::River,
        GeographicType::Canyon,
        GeographicType::Beach,
        GeographicType::Delta,
      ] {
        let actual = lookup.choose(g, climate);
        assert_eq!(actual.len(), members.len());
        for (i, (biome, member)) in actual.iter().zip(&members).enumerate() {
          let regions = &DATA.regions[&member.name];
          let expected = regions.get(&g).unwrap_or(&regions[&GeographicType::Standard]);
          assert_eq!(biome.name, expected.0);
          assert_eq!(lookup.region_names[&climate][i], member.name);
          assert_eq!(biome.rarity, member.percentage);
        }
      }
    }
  }

  #[test]
  fn project_keeps_distinct_rainforest_deltas_and_ocean() {
    let lookup = CompositionLookup::new(0);
    let climate = ClimateType::from_name("Wet Tropical").unwrap();
    let mix = lookup.choose(GeographicType::Delta, climate);
    assert_eq!((mix[0].name, mix[0].rarity), ("flooded_rainforest", 45));
    assert_eq!((mix[1].name, mix[1].rarity), ("mangrove_swamp", 15));
    assert_eq!(lookup.choose(GeographicType::Ocean, climate)[0].name, "deep_jungle_ocean");
  }
}
