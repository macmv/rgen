//! Everything that can be done with a key. The buttons, checkboxes and keyboard
//! handling all read this table, so a control always shows the key that
//! triggers it.

use eframe::egui::Key;

use crate::render::RenderMode;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
  Mode(RenderMode),
  Vectors,
  AccurateHeight,
  WaterHatch,
  ChunkBorders,
  ColorKey,
  RandomSeed,
  Quit,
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

  /// The text of this binding's control.
  pub fn label(&self) -> String {
    let key = match self.key {
      Key::Escape => "Esc",
      key => key.name(),
    };
    format!("[{key}] {}", self.name)
  }
}

pub const BINDINGS: &[Binding] = &[
  Binding::new(Action::Mode(RenderMode::Biomes), Key::Num1, "Biomes"),
  Binding::new(Action::Mode(RenderMode::Continentalness), Key::Num2, "Continentalness"),
  Binding::new(Action::Mode(RenderMode::Erosion), Key::Num3, "Erosion"),
  Binding::new(Action::Mode(RenderMode::PeaksValleys), Key::Num4, "Peaks and valleys"),
  Binding::new(Action::Mode(RenderMode::Height), Key::Num5, "Height"),
  Binding::new(Action::Mode(RenderMode::Voronoi), Key::Num6, "Biome regions"),
  Binding::new(Action::Mode(RenderMode::Geography), Key::Num7, "Geography"),
  Binding::new(Action::Mode(RenderMode::Climate), Key::Num8, "Climate"),
  Binding::new(Action::Vectors, Key::V, "Drainage vectors"),
  Binding::new(Action::AccurateHeight, Key::H, "Accurate height"),
  Binding::new(Action::WaterHatch, Key::W, "Water hatching"),
  Binding::new(Action::ChunkBorders, Key::G, "Chunk borders"),
  Binding::new(Action::ColorKey, Key::K, "Color key"),
  Binding::new(Action::RandomSeed, Key::R, "Random seed"),
  Binding::new(Action::Quit, Key::Escape, "Quit"),
];
