//! The side panel. Every control of a keybind is made by [`App::control`], from
//! the table in `actions.rs`.

use eframe::egui::{self, Color32, Sense, Vec2};

use crate::{
  actions::{Action, BINDINGS, Binding, MODE_GROUPS},
  app::{App, THRESHOLDS},
  contours,
  hover::HoverSection,
  keycap::{KeyControl, Kind},
  render::{FormulaChannels, RenderMode},
};

const DEFAULT_WIDTH: f32 = 300.0;
/// How far the panel can be dragged. egui adds its margins to the minimum, so
/// the narrowest it gets is 296, which the two columns of the mode grid just
/// fit in.
const WIDTH_RANGE: std::ops::RangeInclusive<f32> = 280.0..=600.0;
/// The width of a column of the mode grid, where there is room.
const MODE_COLUMN_WIDTH: f32 = 130.0;

impl App {
  pub fn side_panel(&mut self, ctx: &egui::Context) {
    egui::SidePanel::left("controls").default_width(DEFAULT_WIDTH).width_range(WIDTH_RANGE).show(
      ctx,
      |ui| {
        fixed_size(ui, |ui| {
          // Filling the width keeps short contents from shrinking the panel.
          egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.controls(ui));
        });
      },
    );
  }

  fn controls(&mut self, ui: &mut egui::Ui) {
    self.seed_controls(ui);

    ui.separator();
    self.mode_controls(ui);

    self.mode_options(ui);

    ui.separator();
    ui.heading("Options");
    let options: Vec<&Binding> = BINDINGS
      .iter()
      .filter(|b| self.toggled(b.action).is_some() && !b.action.mode_specific())
      .collect();
    for binding in options {
      self.control(ui, binding);
    }

    ui.separator();
    // Above the readout, whose height changes as the mouse leaves the map.
    egui::CollapsingHeader::new(egui::RichText::new("Generator").heading()).show(ui, |ui| {
      let noise = self.hover_sampler().latest().map(|hover| hover.noise);
      self.generator.ui(ui, noise);
    });

    ui.separator();
    self.hover_readout(ui);
  }

  /// The checkbox, or button, of one binding.
  fn control(&mut self, ui: &mut egui::Ui, binding: &Binding) {
    let kind = match (binding.action, self.toggled(binding.action)) {
      (_, Some(on)) => Kind::Checkbox(on),
      (Action::Mode(mode), None) => Kind::Choice(mode == self.mode()),
      (_, None) => Kind::Button,
    };
    if ui.add_enabled(self.applies(binding.action), KeyControl { binding, kind }).clicked() {
      self.run(ui.ctx(), binding.action);
    }
  }

  fn seed_controls(&mut self, ui: &mut egui::Ui) {
    let field = ui.horizontal(|ui| {
      ui.label("Seed");
      ui.add(
        egui::TextEdit::singleline(&mut self.seed_text)
          .id_source("seed")
          .desired_width(f32::INFINITY),
      )
    }).inner;
    let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    ui.horizontal(|ui| {
      if ui.button("Load").clicked() || entered {
        self.load_seed(ui.ctx());
      }
      let beside = |b: &&Binding| matches!(b.action, Action::RandomSeed | Action::Quit);
      for binding in BINDINGS.iter().filter(beside) {
        self.control(ui, binding);
      }
    });
    if let Some(error) = &self.seed_error {
      ui.colored_label(ui.visuals().error_fg_color, error);
    }
  }

  fn mode_controls(&mut self, ui: &mut egui::Ui) {
    ui.heading("Mode");
    let column = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
    for (group, modes) in MODE_GROUPS {
      ui.weak(*group);
      egui::Grid::new(*group).num_columns(2).min_col_width(column.min(MODE_COLUMN_WIDTH)).show(
        ui,
        |ui| {
          for row in modes.chunks(2) {
            for binding in row {
              self.control(ui, binding);
            }
            ui.end_row();
          }
        },
      );
    }
  }

  /// The options that only the current mode has.
  fn mode_options(&mut self, ui: &mut egui::Ui) {
    let bindings: Vec<&Binding> =
      BINDINGS.iter().filter(|b| b.action.mode_specific() && self.applies(b.action)).collect();
    ui.separator();
    ui.heading("Mode Options");
    if bindings.is_empty() && !matches!(self.mode(), RenderMode::ClimateFormula(_)) {
      ui.weak("None for this mode");
    }
    if matches!(self.mode(), RenderMode::ClimateFormula(_)) {
      for (channels, label) in [
        (FormulaChannels::Both, "Temperature and humidity"),
        (FormulaChannels::Temperature, "Temperature only (X, red)"),
        (FormulaChannels::Humidity, "Humidity only (Y, blue)"),
      ] {
        ui.radio_value(&mut self.formula_channels, channels, label);
      }
    }
    for binding in bindings {
      if binding.action == Action::NextThreshold {
        ui.horizontal(|ui| {
          ui.label("Minimum runoff");
          egui::ComboBox::from_id_source("threshold")
            .width(60.0)
            .selected_text(format!("{}+", self.threshold))
            .show_ui(ui, |ui| {
              for threshold in THRESHOLDS {
                ui.selectable_value(&mut self.threshold, threshold, format!("{threshold}+"));
              }
            });
        });
      }
      if binding.action == Action::ContourInterval {
        self.interval_picker(ui);
      }
      self.control(ui, binding);
    }
  }

  fn interval_picker(&mut self, ui: &mut egui::Ui) {
    let name = |picked: Option<i32>| match picked {
      Some(interval) => format!("{interval} blocks"),
      None => "Auto".to_string(),
    };
    ui.horizontal(|ui| {
      ui.label("Contour interval");
      egui::ComboBox::from_id_source("interval")
        .width(80.0)
        .selected_text(name(self.contours))
        .show_ui(ui, |ui| {
          for picked in std::iter::once(None).chain(contours::INTERVALS.map(Some)) {
            ui.selectable_value(&mut self.contours, picked, name(picked));
          }
        });
    });
    ui.weak(format!("Showing every {} blocks", self.interval));
  }

  fn hover_readout(&mut self, ui: &mut egui::Ui) {
    let sampler = self.hover_sampler();
    ui.horizontal(|ui| {
      ui.heading("Under the mouse");
      if sampler.pos().is_some() && sampler.sampling() {
        ui.weak("sampling...");
      }
    });
    match sampler.latest() {
      Some(hover) => hover_rows(ui, &hover.sections),
      None => {
        ui.weak("Hover over the map");
      }
    }
  }
}

/// The hover readout, as a column of names beside a column of values. Long
/// values wrap, so that they never need more width than the panel has.
fn hover_rows(ui: &mut egui::Ui, sections: &[HoverSection]) {
  let font = egui::TextStyle::Body.resolve(ui.style());
  let name_width = sections
    .iter()
    .flat_map(|section| &section.rows)
    .map(|(name, _)| {
      ui.fonts(|f| f.layout_no_wrap((*name).to_owned(), font.clone(), Color32::WHITE).size().x)
    })
    .fold(0.0, f32::max);

  for section in sections {
    if let Some(title) = section.title {
      ui.add_space(8.0);
      ui.strong(title);
    }
    for (name, value) in &section.rows {
      ui.horizontal_top(|ui| {
        ui.allocate_ui(Vec2::new(name_width, 0.0), |ui| {
          ui.set_min_width(name_width);
          ui.label(*name);
        });
        ui.add(egui::Label::new(egui::RichText::new(value).monospace()).wrap(true));
      });
    }
  }
}

/// Fills `ui` with contents which can't change its size. egui saves the width
/// of a panel from what its contents measured, so anything wider than the panel
/// would otherwise widen it.
fn fixed_size(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
  let rect = ui.available_rect_before_wrap();
  let mut child = ui.child_ui(rect, *ui.layout());
  child.set_clip_rect(rect.intersect(ui.clip_rect()));
  add_contents(&mut child);
  ui.allocate_rect(rect, Sense::hover());
}
