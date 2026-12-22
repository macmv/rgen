use std::sync::Arc;

use eframe::egui::{self, Align2, Color32, FontId, Sense, Vec2};
use rgen_base::Pos;

use crate::{
  actions::{Action, BINDINGS, Binding},
  hover::Hover,
  legend,
  map::MapView,
  render::{RenderMode, RenderOptions, RenderSettings},
  tiles::Tiles,
  vectors::VectorOverlay,
  world::World,
};

/// Everything that belongs to one seed. Replaced as a whole to change seeds.
struct Session {
  world:   Arc<World>,
  tiles:   Tiles,
  vectors: VectorOverlay,
}

impl Session {
  fn new(ctx: &egui::Context, seed: u64) -> Session {
    let world = Arc::new(World::new(seed));
    Session { tiles: Tiles::new(ctx, &world), vectors: VectorOverlay::new(seed), world }
  }
}

pub struct App {
  session: Session,
  view:    MapView,
  hover:   Option<Hover>,

  seed_text:    String,
  seed_error:   Option<String>,
  /// Whether the seed field had focus last frame.
  seed_focused: bool,

  settings:      RenderSettings,
  vectors:       bool,
  chunk_borders: bool,
  color_key:     bool,
}

impl App {
  pub fn new(ctx: &egui::Context, seed: u64) -> App {
    App {
      session:       Session::new(ctx, seed),
      view:          MapView::new(),
      hover:         None,
      seed_text:     seed.to_string(),
      seed_error:    None,
      seed_focused:  false,
      settings:      RenderSettings {
        mode:    RenderMode::Biomes,
        options: RenderOptions { water_hatch: false, accurate_height: false },
      },
      vectors:       false,
      chunk_borders: false,
      color_key:     false,
    }
  }

  fn set_seed(&mut self, ctx: &egui::Context, seed: u64) {
    println!("Using seed {seed}");
    self.session = Session::new(ctx, seed);
    self.hover = None;
    self.seed_text = seed.to_string();
    self.seed_error = None;
  }

  fn load_seed(&mut self, ctx: &egui::Context) {
    match self.seed_text.trim().parse() {
      Ok(seed) if seed == self.session.world.seed => self.seed_error = None,
      Ok(seed) => self.set_seed(ctx, seed),
      Err(e) => self.seed_error = Some(format!("Invalid seed: {e}")),
    }
  }

  fn run(&mut self, ctx: &egui::Context, action: Action) {
    match action {
      Action::Mode(mode) => self.settings.mode = mode,
      Action::Vectors => self.vectors = !self.vectors,
      Action::AccurateHeight => self.settings.options.accurate_height ^= true,
      Action::WaterHatch => self.settings.options.water_hatch ^= true,
      Action::ChunkBorders => self.chunk_borders = !self.chunk_borders,
      Action::ColorKey => self.color_key = !self.color_key,
      Action::RandomSeed => self.set_seed(ctx, rand::random()),
      Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
    }
  }

  /// Whether this action is an on/off setting, and if so, whether it is on.
  fn toggled(&self, action: Action) -> Option<bool> {
    match action {
      Action::Vectors => Some(self.vectors),
      Action::AccurateHeight => Some(self.settings.options.accurate_height),
      Action::WaterHatch => Some(self.settings.options.water_hatch),
      Action::ChunkBorders => Some(self.chunk_borders),
      Action::ColorKey => Some(self.color_key),
      Action::Mode(_) | Action::RandomSeed | Action::Quit => None,
    }
  }

  fn keyboard(&mut self, ctx: &egui::Context) {
    // Keys typed into the seed field aren't commands. egui drops focus on the
    // same frame that Escape is pressed, so this has to look at the last frame,
    // or leaving the field would quit.
    if self.seed_focused {
      return;
    }
    let pressed: Vec<Action> = ctx.input(|input| {
      input
        .events
        .iter()
        .filter_map(|event| match event {
          egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. }
            if modifiers.is_none() =>
          {
            BINDINGS.iter().find(|b| b.key == *key).map(|b| b.action)
          }
          _ => None,
        })
        .collect()
    });
    for action in pressed {
      self.run(ctx, action);
    }
  }

  /// The checkbox, or button, of one binding.
  fn control(&mut self, ui: &mut egui::Ui, binding: &Binding) {
    let clicked = match (binding.action, self.toggled(binding.action)) {
      (_, Some(mut on)) => ui.checkbox(&mut on, binding.label()).changed(),
      (Action::Mode(mode), None) => {
        ui.selectable_label(mode == self.settings.mode, binding.label()).clicked()
      }
      (_, None) => ui.button(binding.label()).clicked(),
    };
    if clicked {
      self.run(ui.ctx(), binding.action);
    }
  }

  fn controls(&mut self, ui: &mut egui::Ui) {
    let modes = || {
      BINDINGS.iter().filter_map(|b| match b.action {
        Action::Mode(mode) => Some((mode, b)),
        _ => None,
      })
    };

    self.seed_controls(ui);

    ui.separator();
    ui.heading("Mode");
    let selected = modes().find(|(mode, _)| *mode == self.settings.mode).map_or("", |m| m.1.name);
    egui::ComboBox::from_id_source("mode").width(200.0).selected_text(selected).show_ui(ui, |ui| {
      for (mode, binding) in modes() {
        ui.selectable_value(&mut self.settings.mode, mode, binding.name);
      }
    });
    for (_, binding) in modes() {
      self.control(ui, binding);
    }

    ui.separator();
    ui.heading("Options");
    for binding in BINDINGS.iter().filter(|b| self.toggled(b.action).is_some()).collect::<Vec<_>>()
    {
      self.control(ui, binding);
    }

    ui.separator();
    for binding in BINDINGS.iter().filter(|b| b.action == Action::Quit) {
      self.control(ui, binding);
    }

    ui.separator();
    ui.heading("Under the mouse");
    match &self.hover {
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
      for binding in BINDINGS.iter().filter(|b| b.action == Action::RandomSeed) {
        self.control(ui, binding);
      }
    });
    if let Some(error) = &self.seed_error {
      ui.colored_label(Color32::LIGHT_RED, error);
    }
  }

  fn map(&mut self, ui: &mut egui::Ui) {
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::BLACK);

    if response.dragged() {
      self.view.drag(response.drag_delta());
    }

    if let Some(mouse) = response.hover_pos() {
      let offset = mouse - rect.min;
      let notches = ui.input(scroll_notches);
      if notches != 0.0 {
        self.view.zoom_around(offset, notches);
      }

      // Sample at the top of the world, to pick the surface biome.
      let block = self.view.block_at(offset);
      let pos = Pos::new(block.0.floor() as i32, 255, block.1.floor() as i32);
      let accurate = self.settings.options.accurate_height;
      if self.hover.as_ref().is_none_or(|h| h.pos != pos || h.accurate != accurate) {
        self.hover = Some(Hover::new(&self.session.world, pos, accurate));
        // The panel showing it has already been drawn.
        ui.ctx().request_repaint();
      }
    } else if self.hover.take().is_some() {
      ui.ctx().request_repaint();
    }

    let session = &mut self.session;
    session.tiles.update(ui.ctx(), self.settings, self.view.area(rect));
    self.view.draw_tiles(&painter, rect, &session.tiles, self.settings.mode);

    if self.vectors {
      session.vectors.draw(&painter, rect, &self.view);
      painter.text(
        rect.left_bottom() + Vec2::new(8.0, -8.0),
        Align2::LEFT_BOTTOM,
        "cyan: river | orange: valley | arrows: downstream",
        FontId::proportional(14.0),
        Color32::WHITE,
      );
    }
    if let Some(hover) = &self.hover {
      self.view.draw_block_outline(&painter, rect, hover.pos);
    }
    if self.chunk_borders {
      self.view.draw_chunk_borders(&painter, rect);
    }
    if self.color_key {
      self.draw_color_key(ui.ctx(), rect);
    }
  }

  fn draw_color_key(&self, ctx: &egui::Context, map: egui::Rect) {
    let Some(rows) = legend::color_key(self.settings.mode) else { return };

    egui::Window::new("Color key")
      .pivot(Align2::RIGHT_TOP)
      .fixed_pos(map.right_top() + Vec2::new(-12.0, 12.0))
      .collapsible(false)
      .resizable(false)
      .show(ctx, |ui| {
        for (color, name) in rows {
          ui.horizontal(|ui| {
            let (swatch, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
            ui.painter().rect_filled(swatch, 0.0, color.to_egui());
            ui.label(name);
          });
        }
      });
  }
}

/// How far the wheel was turned this frame.
fn scroll_notches(input: &egui::InputState) -> f64 {
  input
    .events
    .iter()
    .map(|event| match event {
      // Touchpads scroll in points.
      egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, .. } => {
        f64::from(delta.y) / 50.0
      }
      egui::Event::MouseWheel { delta, .. } => f64::from(delta.y),
      _ => 0.0,
    })
    .sum()
}

impl eframe::App for App {
  fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
    self.keyboard(ctx);

    egui::SidePanel::left("controls").exact_width(260.0).show(ctx, |ui| {
      egui::ScrollArea::vertical().show(ui, |ui| self.controls(ui));
    });
    egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| self.map(ui));
  }
}
