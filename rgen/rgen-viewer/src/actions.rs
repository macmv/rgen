//! Everything that can be done with a key. The buttons, checkboxes and keyboard
//! handling all read this table, so a control always shows the key that
//! triggers it.
//!
//! The keys follow the keyboard rows: the number row and the two below it each
//! pick from one group of modes, and the bottom row toggles options.

use eframe::egui::Key;

use crate::render::RenderMode;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
  Mode(RenderMode),
  AccurateHeight,
  WaterHatching,
  ExactClimateBoundaries,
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
  /// overlaid or not. Where it doesn't, its control is hidden and its key does
  /// nothing.
  pub fn applies(self, mode: RenderMode, contour_lines: bool) -> bool {
    match self {
      // The topographic map always has them.
      Action::ContourLines => mode != RenderMode::Topo,
      Action::ContourInterval => contour_lines || mode == RenderMode::Topo,
      Action::NextThreshold | Action::WatershedColors => mode == RenderMode::Channels,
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
        | Action::SamplePoints
        | Action::ContourInterval
    )
  }
}

pub struct Binding {
  pub action: Action,
  pub key:    Key,
  pub name:   &'static str,
}

impl Binding {
  const fn new(action: Action, key: Key, name: &'static str) -> Binding {
    Binding { action, key, name }
  }

  const fn mode(mode: RenderMode, key: Key, name: &'static str) -> Binding {
    Binding::new(Action::Mode(mode), key, name)
  }

  /// What is written on the keycap of this binding's control.
  pub fn key_name(&self) -> &'static str {
    match self.key {
      Key::Escape => "ESC",
      key => key.name(),
    }
  }
}

/// The modes, as they are grouped in the side panel.
pub const MODE_GROUPS: &[(&str, &[Binding])] = &[
  (
    "Surface",
    &[
      Binding::mode(RenderMode::Biomes, Key::Num1, "Biomes"),
      Binding::mode(RenderMode::Height, Key::Num2, "Height"),
      Binding::mode(RenderMode::Geography, Key::Num3, "Geography"),
      Binding::mode(RenderMode::Climate, Key::Num4, "Climate"),
      Binding::mode(RenderMode::Voronoi, Key::Num5, "Biome regions"),
      Binding::mode(RenderMode::Terrain, Key::Num6, "Terrain"),
      Binding::mode(RenderMode::Topo, Key::Num7, "Topo"),
    ],
  ),
  (
    "Noise",
    &[
      Binding::mode(RenderMode::Continentalness, Key::Q, "Continentalness"),
      Binding::mode(RenderMode::Erosion, Key::W, "Erosion"),
      Binding::mode(RenderMode::PeaksValleys, Key::E, "Peaks/valleys"),
    ],
  ),
  (
    "Watershed",
    &[
      Binding::mode(RenderMode::LandWater, Key::A, "Land/water"),
      Binding::mode(RenderMode::BroadElevation, Key::S, "Broad elevation"),
      Binding::mode(RenderMode::Drainage, Key::D, "Drainage"),
      Binding::mode(RenderMode::Runoff, Key::F, "Runoff"),
      Binding::mode(RenderMode::Channels, Key::G, "Channels"),
      Binding::mode(RenderMode::RiverNetwork, Key::H, "River network"),
    ],
  ),
];

/// Everything but the modes.
pub const BINDINGS: &[Binding] = &[
  Binding::new(Action::AccurateHeight, Key::Z, "Accurate height"),
  Binding::new(Action::WaterHatching, Key::X, "Water hatching"),
  Binding::new(Action::ExactClimateBoundaries, Key::K, "Exact climate boundaries"),
  Binding::new(Action::ChunkBorders, Key::C, "Chunk borders"),
  Binding::new(Action::Vectors, Key::V, "Drainage vectors"),
  Binding::new(Action::ColorKey, Key::B, "Color key"),
  Binding::new(Action::NextThreshold, Key::N, "Next threshold"),
  Binding::new(Action::WatershedColors, Key::M, "Watershed colors"),
  Binding::new(Action::SamplePoints, Key::P, "Elevation points"),
  Binding::new(Action::ContourLines, Key::L, "Contour lines"),
  Binding::new(Action::ContourInterval, Key::I, "Next interval"),
  Binding::new(Action::RandomSeed, Key::R, "Random seed"),
  Binding::new(Action::Quit, Key::Escape, "Quit"),
];

pub fn modes() -> impl Iterator<Item = &'static Binding> {
  MODE_GROUPS.iter().flat_map(|(_, modes)| modes.iter())
}

/// Every binding, modes included.
pub fn all() -> impl Iterator<Item = &'static Binding> { modes().chain(BINDINGS) }
