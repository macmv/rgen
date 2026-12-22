//! The side panel. Every control of a keybind is made by [`App::control`], from
//! the table in `actions.rs`.

use eframe::egui::{self, Color32};

use crate::{
  actions::{self, Action, BINDINGS, Binding, MODE_GROUPS},
  app::{App, THRESHOLDS},
};

pub const PANEL_WIDTH: f32 = 300.0;

impl App {
  pub fn controls(&mut self, ui: &mut egui::Ui) {
    self.seed_controls(ui);

    ui.separator();
    self.mode_controls(ui);

    ui.separator();
    ui.heading("Options");
    let options: Vec<&Binding> = BINDINGS
      .iter()
      .filter(|b| self.toggled(b.action).is_some() && !b.action.mode_specific())
      .filter(|b| b.action.applies(self.mode()))
      .collect();
    for binding in options {
      self.control(ui, binding);
    }
    self.mode_options(ui);

    ui.separator();
    self.hover_readout(ui);
  }

  /// The checkbox, or button, of one binding.
  fn control(&mut self, ui: &mut egui::Ui, binding: &Binding) {
    let clicked = match (binding.action, self.toggled(binding.action)) {
      (_, Some(mut on)) => ui.checkbox(&mut on, binding.label()).changed(),
      (Action::Mode(mode), None) => {
        ui.selectable_label(mode == self.mode(), binding.label()).clicked()
      }
      (_, None) => ui.button(binding.label()).clicked(),
    };
    if clicked {
      self.run(ui.ctx(), binding.action);
    }
  }

  fn seed_controls(&mut self, ui: &mut egui::Ui) {
    ui.heading("Seed");
    let field = ui
      .add(egui::TextEdit::singleline(&mut self.seed_text).id_source("seed").desired_width(200.0));
    self.seed_focused = field.has_focus();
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
      ui.colored_label(Color32::LIGHT_RED, error);
    }
  }

  fn mode_controls(&mut self, ui: &mut egui::Ui) {
    ui.heading("Mode");
    let selected = self.mode_binding().map_or("", |b| b.name);
    egui::ComboBox::from_id_source("mode").width(200.0).selected_text(selected).show_ui(ui, |ui| {
      for binding in actions::modes() {
        if let Action::Mode(mode) = binding.action
          && ui.selectable_label(mode == self.mode(), binding.label()).clicked()
        {
          self.run(ui.ctx(), binding.action);
        }
      }
    });

    for (group, modes) in MODE_GROUPS {
      ui.weak(*group);
      egui::Grid::new(*group).num_columns(2).min_col_width(130.0).show(ui, |ui| {
        for row in modes.chunks(2) {
          for binding in row {
            self.control(ui, binding);
          }
          ui.end_row();
        }
      });
    }
  }

  fn mode_binding(&self) -> Option<&'static Binding> {
    actions::modes().find(|b| b.action == Action::Mode(self.mode()))
  }

  /// The options that only the current mode has.
  fn mode_options(&mut self, ui: &mut egui::Ui) {
    let mode = self.mode();
    let bindings: Vec<&Binding> =
      BINDINGS.iter().filter(|b| b.action.mode_specific() && b.action.applies(mode)).collect();
    if bindings.is_empty() {
      return;
    }

    ui.separator();
    ui.heading(format!("{} options", self.mode_binding().map_or("Mode", |b| b.name)));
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
      self.control(ui, binding);
    }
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
      Some(hover) => {
        egui::Grid::new("hover").num_columns(2).show(ui, |ui| {
          for (name, value) in &hover.rows {
            ui.label(*name);
            ui.monospace(value);
            ui.end_row();
          }
        });
      }
      None => {
        ui.weak("Hover over the map");
      }
    }
  }
}
