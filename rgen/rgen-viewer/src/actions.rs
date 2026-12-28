//! Viewer controls and their optional keyboard shortcuts.

use eframe::egui::Key;

use crate::render::{FormulaChannels, RenderMode};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
  Mode(RenderMode),
  AccurateHeight,
  WaterHatching,
  Water,
  ExactClimateBoundaries,
  EcoregionBoundaries,
  ChunkBorders,
  Vectors,
  ColorKey,
  NextThreshold,
  WatershedColors,
  SamplePoints,
  ContourLines,
  ContourInterval,
  RandomSeed,
  Quit,
}

impl Action {
  /// Whether this action means anything in `mode`, with the contour lines
  /// overlaid or not.
  pub fn applies(self, mode: RenderMode, contour_lines: bool) -> bool {
    match self {
      // The topographic map always has them.
      Action::ContourLines => mode != RenderMode::Topo,
      Action::ContourInterval => contour_lines || mode == RenderMode::Topo,
      Action::NextThreshold | Action::WatershedColors => mode == RenderMode::Channels,
      Action::Vectors => mode == RenderMode::Drainage,
      Action::SamplePoints => mode == RenderMode::BroadElevation,
      _ => true,
    }
  }

  /// Whether this action is only offered in some modes, and so is listed with
  /// them.
  pub fn mode_specific(self) -> bool {
    matches!(
      self,
      Action::NextThreshold
        | Action::WatershedColors
        | Action::Vectors
        | Action::SamplePoints
        | Action::ContourInterval
    )
  }
}

pub struct Binding {
  pub action: Action,
  pub key:    Option<Key>,
  pub name:   &'static str,
}

impl Binding {
  const fn new(action: Action, key: Option<Key>, name: &'static str) -> Binding {
    Binding { action, key, name }
  }

  const fn mode(mode: RenderMode, key: Option<Key>, name: &'static str) -> Binding {
    Binding::new(Action::Mode(mode), key, name)
  }

  pub fn key_name(&self) -> Option<&'static str> {
    self.key.map(|key| if self.action == Action::Water { "Ctrl+W" } else { key.name() })
  }

  pub fn matches(&self, key: Key, modifiers: eframe::egui::Modifiers) -> bool {
    self.key == Some(key) && if self.action == Action::Water {
      modifiers.ctrl && !modifiers.alt && !modifiers.shift && !modifiers.mac_cmd
    } else {
      modifiers.is_none()
    }
  }
}

pub const MODE_GROUPS: &[(&str, &[Binding])] = &[
  ("Surface", &[
    Binding::mode(RenderMode::Biomes, Some(Key::Num1), "Biomes(Ecoregion)"),
    Binding::mode(RenderMode::Topo, Some(Key::Num2), "Topography"),
    Binding::mode(RenderMode::Geography, Some(Key::Num3), "Geography"),
    Binding::mode(RenderMode::Climate, Some(Key::Num4), "Climate"),
    Binding::mode(RenderMode::Terrain, Some(Key::Num5), "Terrain"),
  ]),
  ("Watershed", &[
    Binding::mode(RenderMode::LandWater, None, "Land/Water(1)"),
    Binding::mode(RenderMode::BroadElevation, None, "Broad Elevation(2)"),
    Binding::mode(RenderMode::Drainage, None, "Drainage(3)"),
    Binding::mode(RenderMode::Runoff, None, "Runoff(4)"),
    Binding::mode(RenderMode::Channels, None, "Channels(5)"),
    Binding::mode(RenderMode::RiverNetwork, None, "River Network(6)"),
  ]),
  ("Noise", &[
    Binding::mode(RenderMode::Height, None, "Height"),
    Binding::mode(RenderMode::Voronoi, None, "Ecoregions"),
    Binding::mode(RenderMode::Continentalness, None, "Continentalness"),
    Binding::mode(RenderMode::PeaksValleys, None, "Peaks/Valleys"),
    Binding::mode(RenderMode::Erosion, None, "Erosion"),
    Binding::mode(RenderMode::ClimateFormula(FormulaChannels::Both), None, "Climate Formula"),
  ]),
];

pub const BINDINGS: &[Binding] = &[
  Binding::new(Action::AccurateHeight, Some(Key::H), "Accurate Height"),
  Binding::new(Action::WaterHatching, Some(Key::W), "Water Hatching"),
  Binding::new(Action::Water, Some(Key::W), "Water"),
  Binding::new(Action::ExactClimateBoundaries, Some(Key::B), "Exact Climate Bounding"),
  Binding::new(Action::EcoregionBoundaries, Some(Key::R), "Ecoregions Bounding"),
  Binding::new(Action::ChunkBorders, Some(Key::C), "Chunk Borders"),
  Binding::new(Action::ColorKey, Some(Key::K), "Color Key"),
  Binding::new(Action::ContourLines, Some(Key::L), "Contour Lines"),
  Binding::new(Action::Vectors, None, "Drainage Vectors"),
  Binding::new(Action::NextThreshold, None, "Next threshold"),
  Binding::new(Action::WatershedColors, None, "Watershed colors"),
  Binding::new(Action::SamplePoints, None, "Elevation points"),
  Binding::new(Action::ContourInterval, None, "Next interval"),
  Binding::new(Action::RandomSeed, None, "Random seed"),
  Binding::new(Action::Quit, None, "Quit"),
];

pub fn modes() -> impl Iterator<Item = &'static Binding> {
  MODE_GROUPS.iter().flat_map(|(_, modes)| modes.iter())
}

/// Every binding, modes included.
pub fn all() -> impl Iterator<Item = &'static Binding> { modes().chain(BINDINGS) }

#[cfg(test)]
mod tests {
  use super::*;
  use eframe::egui::Modifiers;

  #[test]
  fn shortcuts_are_unique_and_limited_to_surface_and_global_options() {
    let bound: Vec<_> = all().filter(|b| b.key.is_some()).collect();
    assert_eq!(bound.len(), 13);
    for binding in bound {
      let modifiers = if binding.action == Action::Water {
        Modifiers::CTRL
      } else {
        Modifiers::NONE
      };
      let key = binding.key.unwrap();
      assert_eq!(all().filter(|b| b.matches(key, modifiers)).count(), 1);
      assert!(binding.matches(key, modifiers));
      assert!(!binding.matches(key, modifiers | Modifiers::SHIFT));
    }
    assert!(MODE_GROUPS[1..].iter().flat_map(|(_, modes)| *modes).all(|b| b.key.is_none()));
    assert!(BINDINGS.iter().filter(|b| b.action.mode_specific()).all(|b| b.key.is_none()));
  }
}
