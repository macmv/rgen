//! The colors of the categorical render modes, and their names.

use rgen_biome::{ClimateType, GeographicType};

use crate::{color::Color, render::RenderMode};

const fn geography_legend() -> [(GeographicType, &'static str); 9] {
  [
    (GeographicType::MushroomIsland, "Mushroom Island"),
    (GeographicType::Ocean, "Ocean"),
    (GeographicType::Beach, "Beach"),
    (GeographicType::Canyon, "Canyon"),
    (GeographicType::River, "River"),
    (GeographicType::Delta, "Delta"),
    (GeographicType::Standard, "Standard"),
    (GeographicType::Hills, "Hills"),
    (GeographicType::Mountains, "Mountains"),
  ]
}

const fn climate_legend() -> [(ClimateType, &'static str); 14] {
  [
    (ClimateType::IceCap, "Ice Cap"),
    (ClimateType::Tundra, "Tundra"),
    (ClimateType::SubArctic, "Sub-Arctic"),
    (ClimateType::CoolTemperate, "Cool Temperate"),
    (ClimateType::DryTemperate, "Dry Temperate"),
    (ClimateType::WarmTemperate, "Warm Temperate"),
    (ClimateType::WetTemperate, "Wet Temperate"),
    (ClimateType::Mediterranean, "Mediterranean"),
    (ClimateType::Monsoon, "Monsoon"),
    (ClimateType::Savanna, "Savanna"),
    (ClimateType::HotDesert, "Hot Desert"),
    (ClimateType::BadLands, "Badlands"),
    (ClimateType::Tropical, "Tropical"),
    (ClimateType::DebugClimate, "Debug Climate"),
  ]
}

pub fn geography_color(category: GeographicType) -> Color {
  Color::from_hex(match category {
    GeographicType::MushroomIsland => 0xb56acb,
    GeographicType::Ocean => 0x2456a6,
    GeographicType::Beach => 0xe8d47a,
    GeographicType::Canyon => 0xa64b32,
    GeographicType::River => 0x38b4d8,
    GeographicType::Delta => 0xe58a32,
    GeographicType::Standard => 0x78ad55,
    GeographicType::Hills => 0xb1bd55,
    GeographicType::Mountains => 0x8999b0,
  })
}

pub fn climate_color(category: ClimateType) -> Color {
  Color::from_hex(match category {
    ClimateType::IceCap => 0xe8f4ff,
    ClimateType::Tundra => 0xc1d8d0,
    ClimateType::SubArctic => 0x719e98,
    ClimateType::CoolTemperate => 0x4b9b82,
    ClimateType::DryTemperate => 0xb7ae67,
    ClimateType::WarmTemperate => 0x80bd55,
    ClimateType::WetTemperate => 0x299b83,
    ClimateType::Mediterranean => 0xd7b64e,
    ClimateType::Monsoon => 0x168b63,
    ClimateType::Savanna => 0xd3a43b,
    ClimateType::HotDesert => 0xe4772c,
    ClimateType::BadLands => 0xb24d3c,
    ClimateType::Tropical => 0x176b4b,
    ClimateType::DebugClimate => 0xff00ff,
    ClimateType::GeoTest => 0xffffff,
  })
}

/// The color key of a render mode, if it has one.
pub fn color_key(mode: RenderMode) -> Option<Vec<(Color, &'static str)>> {
  match mode {
    RenderMode::Geography => {
      Some(geography_legend().into_iter().map(|(c, name)| (geography_color(c), name)).collect())
    }
    RenderMode::Climate => {
      Some(climate_legend().into_iter().map(|(c, name)| (climate_color(c), name)).collect())
    }
    _ => None,
  }
}
