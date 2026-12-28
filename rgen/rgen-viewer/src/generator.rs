//! The generator settings in the side panel: the switches, the height splines,
//! and which layers each change makes stale.
//!
//! Only settings that change what the map shows are offered. The toggles for
//! caves, surface layers, biome patches, ores and decorations are left out, as
//! those only change the blocks of chunks, which the map never generates.

use std::ops::RangeInclusive;

use eframe::egui::{self, Color32, DragValue};
use egui_plot::{Line, Plot, Points, VLine};
use rgen_biome::{ClimateType, GeographicType, Keys, Splines, config::Config};
use rgen_spline::Cosine;

use crate::facts::LayerKind;

const CLIMATES: [ClimateType; 15] = [
  ClimateType::IceCap,
  ClimateType::Tundra,
  ClimateType::SubArctic,
  ClimateType::CoolTemperate,
  ClimateType::DryTemperate,
  ClimateType::WarmTemperate,
  ClimateType::WetTemperate,
  ClimateType::Mediterranean,
  ClimateType::Monsoon,
  ClimateType::Savanna,
  ClimateType::HotDesert,
  ClimateType::BadLands,
  ClimateType::Tropical,
  ClimateType::DebugClimate,
  ClimateType::GeoTest,
];

const GEOGRAPHIES: [GeographicType; 9] = [
  GeographicType::MushroomIsland,
  GeographicType::Ocean,
  GeographicType::Beach,
  GeographicType::Delta,
  GeographicType::Canyon,
  GeographicType::River,
  GeographicType::Standard,
  GeographicType::Hills,
  GeographicType::Mountains,
];

const MARKER: Color32 = Color32::from_rgb(200, 75, 0);

/// Which layers a change of settings makes out of date.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stale {
  noise:    bool,
  climate:  bool,
  /// The surface from the height function alone.
  fast:     bool,
  /// The surface from scanning each column.
  accurate: bool,
  biomes:   bool,
  /// The drainage layer. This is also everything else that only depends on
  /// drainage, which is the channel overlays and drainage vectors.
  drainage: bool,
}

impl Stale {
  pub fn between(old: &Config, new: &Config) -> Stale {
    // Everything is named, so that a new setting can't be forgotten.
    let Config {
      flat_terrain,
      watersheds,
      working_climate_mix,
      climate_override,
      geographic_override,
      noise_3d,
      biomes,
      splines,
    } = new;

    let drainage = *watersheds != old.watersheds;
    let climate =
      *working_climate_mix != old.working_climate_mix || *climate_override != old.climate_override;
    // With flat terrain, nothing reads the splines.
    let splined = !*flat_terrain && !same_splines(splines, &old.splines);
    let height = drainage || *flat_terrain != old.flat_terrain || splined;
    let noise_3d = *noise_3d != old.noise_3d;
    Stale {
      noise: drainage || climate,
      climate,
      fast: height,
      accurate: height || noise_3d,
      // Geography comes from the shape of the surface.
      biomes: height
        || noise_3d
        || climate
        || *geographic_override != old.geographic_override
        || *biomes != old.biomes,
      drainage,
    }
  }

  pub fn contains(self, kind: LayerKind) -> bool {
    match kind {
      LayerKind::Noise => self.noise,
      LayerKind::Ecoregions => false, // Cell ownership depends only on the seed.
      LayerKind::RegionClimates => self.climate,
      LayerKind::Surface { accurate: false } => self.fast,
      LayerKind::Surface { accurate: true } => self.accurate,
      LayerKind::Biomes => self.biomes,
      LayerKind::Watershed => self.drainage,
    }
  }

  /// Whether nothing is out of date.
  pub fn is_empty(self) -> bool { self == Stale::default() }

  /// Whether what only depends on drainage is out of date.
  pub fn drainage(self) -> bool { self.drainage }
}

fn same_splines(a: &Splines, b: &Splines) -> bool {
  a.continentalness.storage == b.continentalness.storage
    && a.erosion.storage == b.erosion.storage
    && a.peaks_valleys.storage == b.peaks_valleys.storage
    && a.height_impact.storage == b.height_impact.storage
}

/// What has been picked in the panel.
pub struct Generator {
  picked:      Config,
  /// Generate with the game's splines, keeping the edited ones.
  game_shown:  bool,
  /// The splines of the game.
  game_spline: Splines,
}

impl Generator {
  pub fn new() -> Generator {
    Generator { picked: Config::game(), game_shown: false, game_spline: Splines::game() }
  }

  /// What the map should be generated with.
  pub fn config(&self) -> Config {
    let mut config = self.picked.clone();
    if self.game_shown {
      config.splines = self.game_spline.clone();
    }
    config
  }

  /// `noise` is the continentalness, erosion, and peaks and valleys of the
  /// block under the mouse, which are marked on the splines.
  pub fn ui(&mut self, ui: &mut egui::Ui, noise: Option<[f64; 3]>) {
    let config = &mut self.picked;
    ui.checkbox(&mut config.flat_terrain, "Flat terrain (splines unused)");
    ui.checkbox(&mut config.watersheds, "Watershed rivers");
    ui.checkbox(&mut config.working_climate_mix, "Test climate mix");
    ui.checkbox(&mut config.noise_3d, "3D density noise");
    ui.checkbox(&mut config.biomes, "Biome variety");
    override_picker(ui, "Climate", &mut config.climate_override, &CLIMATES);
    override_picker(ui, "Geography", &mut config.geographic_override, &GEOGRAPHIES);
    if ui.button("Reset generator").clicked() {
      self.picked = Config::game();
      self.game_shown = false;
    }

    egui::CollapsingHeader::new("Height splines").show(ui, |ui| self.splines(ui, noise));
  }

  fn splines(&mut self, ui: &mut egui::Ui, noise: Option<[f64; 3]>) {
    if self.picked.flat_terrain {
      ui.colored_label(ui.visuals().warn_fg_color, "These do nothing while Flat terrain is on.");
      if ui.button("Turn off Flat terrain").clicked() {
        self.picked.flat_terrain = false;
      }
    }
    ui.checkbox(&mut self.game_shown, "Show the game's splines");
    ui.horizontal(|ui| {
      if ui.button("Copy as Rust").clicked() {
        ui.ctx().copy_text(self.picked.splines.to_rust());
      }
      if ui.button("Reset splines").clicked() {
        self.picked.splines = self.game_spline.clone();
      }
    });

    let splines = &mut self.picked.splines;
    let [continentalness, erosion, peaks_valleys] = match noise {
      Some(noise) => noise.map(Some),
      None => [None; 3],
    };
    // Height impact is looked up with the height that continentalness gives.
    let impact = continentalness.map(|c| splines.continentalness.sample::<Cosine>(c) / 128.0);
    spline_editor(
      ui,
      "Continentalness",
      &mut splines.continentalness,
      0.0..=128.0,
      continentalness,
    );
    spline_editor(ui, "Erosion", &mut splines.erosion, 0.0..=1.0, erosion);
    spline_editor(
      ui,
      "Peaks and valleys",
      &mut splines.peaks_valleys,
      -128.0..=256.0,
      peaks_valleys,
    );
    ui.weak("Below, x is the continentalness height / 128.");
    spline_editor(ui, "Height impact", &mut splines.height_impact, 0.0..=1.0, impact);
  }
}

/// A dropdown of a setting that can be forced to one value.
fn override_picker<T: Copy + PartialEq + std::fmt::Debug>(
  ui: &mut egui::Ui,
  name: &str,
  picked: &mut Option<T>,
  choices: &[T],
) {
  let text = |choice: Option<T>| match choice {
    Some(choice) => format!("{choice:?}"),
    None => "Normal".to_string(),
  };
  ui.horizontal(|ui| {
    ui.label(name);
    egui::ComboBox::from_id_source(name).width(140.0).selected_text(text(*picked)).show_ui(
      ui,
      |ui| {
        for choice in std::iter::once(None).chain(choices.iter().copied().map(Some)) {
          ui.selectable_value(picked, choice, text(choice));
        }
      },
    );
  });
}

/// The plot and key editor of one spline.
fn spline_editor(
  ui: &mut egui::Ui,
  name: &str,
  spline: &mut Keys,
  range: RangeInclusive<f64>,
  marker: Option<f64>,
) {
  egui::CollapsingHeader::new(name).show(ui, |ui| {
    plot_spline(ui, name, spline, &range, marker);

    let len = spline.storage.len();
    let span = range.end() - range.start();
    let mut remove = None;

    for i in 0..len {
      ui.horizontal(|ui| {
        let fixed = i == 0 || i == len - 1;
        let lo = if i == 0 { 0.0 } else { spline.storage[i - 1].0 + 1e-4 };
        let hi = if i == len - 1 { 1.0 } else { spline.storage[i + 1].0 - 1e-4 };

        ui.add_enabled(
          !fixed,
          DragValue::new(&mut spline.storage[i].0).speed(0.002).clamp_range(lo..=hi.max(lo)),
        );
        ui.add(
          DragValue::new(&mut spline.storage[i].1).speed(span / 400.0).clamp_range(range.clone()),
        );

        if !fixed && len > 2 && ui.small_button("x").clicked() {
          remove = Some(i);
        }
      });
    }

    if let Some(i) = remove {
      spline.storage.remove(i);
    }

    if ui.button("Add key").clicked() {
      add_key(spline);
    }
  });
}

/// Splits the widest gap between two keys, at the curve's current value.
fn add_key(spline: &mut Keys) {
  let width = |i: usize| spline.storage[i + 1].0 - spline.storage[i].0;
  let Some(gap) = (0..spline.storage.len() - 1).max_by(|&a, &b| width(a).total_cmp(&width(b)))
  else {
    return;
  };
  let t = (spline.storage[gap].0 + spline.storage[gap + 1].0) / 2.0;
  let v = spline.sample::<Cosine>(t);
  spline.storage.insert(gap + 1, (t, v));
}

fn plot_spline(
  ui: &mut egui::Ui,
  name: &str,
  spline: &Keys,
  range: &RangeInclusive<f64>,
  marker: Option<f64>,
) {
  Plot::new(name)
    .height(110.0)
    .allow_drag(false)
    .allow_zoom(false)
    .allow_scroll(false)
    .allow_boxed_zoom(false)
    .include_x(0.0)
    .include_x(1.0)
    .include_y(*range.start())
    .include_y(*range.end())
    .show(ui, |plot| {
      let curve: Vec<[f64; 2]> = (0..=200)
        .map(|i| {
          let x = f64::from(i) / 200.0;
          [x, spline.sample::<Cosine>(x)]
        })
        .collect();
      plot.line(Line::new(curve));
      let keys: Vec<[f64; 2]> = spline.storage.iter().map(|k| [k.0, k.1]).collect();
      plot.points(Points::new(keys).radius(4.0_f32));

      if let Some(x) = marker {
        let x = x.clamp(0.0, 1.0);
        plot.vline(VLine::new(x).color(MARKER));
        let point = vec![[x, spline.sample::<Cosine>(x)]];
        plot.points(Points::new(point).radius(6.0_f32).color(MARKER));
      }
    });
}

#[cfg(test)]
mod tests {
  use super::*;

  const KINDS: [LayerKind; 5] = [
    LayerKind::Noise,
    LayerKind::Surface { accurate: false },
    LayerKind::Surface { accurate: true },
    LayerKind::Biomes,
    LayerKind::Watershed,
  ];

  fn stale(old: &Config, change: impl FnOnce(&mut Config)) -> [bool; 5] {
    let mut new = old.clone();
    change(&mut new);
    let stale = Stale::between(old, &new);
    KINDS.map(|kind| stale.contains(kind))
  }

  #[test]
  fn only_what_a_change_affects_is_stale() {
    const T: bool = true;
    const F: bool = false;
    let game = Config::game();
    assert!(Stale::between(&game, &game.clone()).is_empty());

    let raise = |c: &mut Config| c.splines.erosion.storage[0].1 = 0.5;
    assert_eq!(stale(&game, raise), [F, F, F, F, F]);
    let splined = Config { flat_terrain: false, ..Config::game() };
    assert_eq!(stale(&splined, raise), [F, T, T, T, F]);
    assert_eq!(stale(&game, |c| c.flat_terrain = false), [F, T, T, T, F]);
    assert_eq!(stale(&game, |c| c.watersheds = true), [T, T, T, T, T]);
    assert_eq!(stale(&game, |c| c.noise_3d = false), [F, F, T, T, F]);
    assert_eq!(stale(&game, |c| c.biomes = false), [F, F, F, T, F]);
    assert_eq!(stale(&game, |c| c.working_climate_mix = false), [T, F, F, T, F]);
    assert_eq!(stale(&game, |c| c.climate_override = Some(ClimateType::Tundra)), [T, F, F, T, F]);
    assert_eq!(
      stale(&game, |c| c.geographic_override = Some(GeographicType::Hills)),
      [F, F, F, T, F]
    );
  }

  #[test]
  fn game_splines_can_be_shown_without_losing_edits() {
    let mut generator = Generator::new();
    add_key(&mut generator.picked.splines.erosion);
    let edited = generator.config().splines;
    assert!(!same_splines(&edited, &Splines::game()));
    generator.game_shown = true;
    assert!(same_splines(&generator.config().splines, &Splines::game()));
    generator.game_shown = false;
    assert!(same_splines(&generator.config().splines, &edited));
  }
}
