use std::{
  sync::Arc,
  time::{Duration, Instant},
};

use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Vec2};
use rgen_base::Pos;
use rgen_biome::config::Config;

use crate::{
  actions::{self, Action},
  contours::{self, Style},
  generator::{Generator, Stale},
  hover::{HoverRequest, HoverSampler},
  legend,
  map::MapView,
  overlay::Overlay,
  render::{FormulaChannels, RenderMode, RenderOptions, RenderSettings},
  store::Store,
  tiles::{self, Tiles},
  vectors::VectorOverlay,
  world::World,
};

/// While the mouse is held, such as when dragging a spline key, the map is
/// generated again at most this often.
const MIN_APPLY: Duration = Duration::from_millis(100);
/// How long a change waits for the map to show the last one, while the mouse is
/// held. After the first, it only waits if nothing at all has been painted.
const APPLY_PATIENCE: (Duration, Duration) = (Duration::from_millis(750), Duration::from_secs(3));

/// The least runoff of the channels that can be picked to be shown.
pub const THRESHOLDS: [u64; 3] = [1, 16, 64];

/// Everything that belongs to one seed. Replaced as a whole to change seeds.
struct Session {
  world:   Arc<World>,
  vectors: VectorOverlay,
  hover:   HoverSampler,
  overlay: Overlay,
}

impl Session {
  fn new(ctx: &egui::Context, seed: u64, config: Config) -> Session {
    let world = Arc::new(World::with_config(seed, config));
    Session {
      vectors: VectorOverlay::new(ctx, &world),
      hover: HoverSampler::new(ctx, &world),
      overlay: Overlay::new(ctx, &world),
      world,
    }
  }

  /// Takes on other settings. What doesn't depend on drainage is all that is
  /// sampled again, unless `drainage` changed.
  fn reconfigure(&mut self, ctx: &egui::Context, config: Config, drainage: bool) {
    self.world = Arc::new(self.world.reconfigured(config));
    self.hover.set_world(ctx, &self.world);
    if drainage {
      self.vectors.set_world(ctx, &self.world);
      self.overlay.set_world(ctx, &self.world);
    }
  }
}

pub struct App {
  session: Session,
  view:    MapView,
  /// These outlive a session, to keep the map on screen while the seed changes.
  store:   Store,
  tiles:   Tiles,

  pub seed_text:  String,
  pub seed_error: Option<String>,
  /// Whether a text editor had keyboard focus last frame.
  typing:         bool,

  pub generator: Generator,
  /// The settings of the last change that the map has taken on.
  applied:       Config,
  /// When the map was last generated again, and what had been painted then.
  applied_at:    (Instant, u64),

  /// The mode that is picked. Its tiles may be of another, see
  /// [`App::render_settings`].
  mode:             RenderMode,
  options:          RenderOptions,
  ecoregion_water:   bool,
  pub formula_channels: FormulaChannels,
  vectors:          bool,
  chunk_borders:    bool,
  color_key:        bool,
  /// The least runoff of the channel paths that are shown.
  pub threshold:    u64,
  watershed_colors: bool,
  sample_points:    bool,
  /// The picked contour interval, or `None` to pick one by zoom.
  pub contours:     Option<i32>,
  /// The interval that the map was last drawn with.
  pub interval:     i32,
}

impl App {
  pub fn new(ctx: &egui::Context, seed: u64) -> App {
    let generator = Generator::new();
    let applied = generator.config();
    let session = Session::new(ctx, seed, applied.clone());
    App {
      store: Store::new(ctx, &session.world),
      tiles: Tiles::new(ctx),
      session,
      view: MapView::new(),
      seed_text: seed.to_string(),
      seed_error: None,
      typing: false,
      generator,
      applied,
      applied_at: (Instant::now(), 0),
      mode: RenderMode::Biomes,
      options: RenderOptions::default(),
      ecoregion_water: true,
      formula_channels: FormulaChannels::Both,
      vectors: false,
      chunk_borders: false,
      color_key: false,
      threshold: THRESHOLDS[1],
      watershed_colors: false,
      sample_points: false,
      contours: None,
      interval: contours::interval(None, 1.0),
    }
  }

  pub fn mode(&self) -> RenderMode { self.mode }

  pub fn hover_sampler(&self) -> &HoverSampler { &self.session.hover }

  /// Whether this action means anything right now.
  pub fn applies(&self, action: Action) -> bool {
    action.applies(self.mode, self.options.contour_lines)
  }

  /// What the tiles are rendered with.
  fn render_settings(&self) -> RenderSettings {
    let mode = match self.mode {
      RenderMode::Channels if self.watershed_colors => RenderMode::WatershedChannels,
      RenderMode::ClimateFormula(_) => RenderMode::ClimateFormula(self.formula_channels),
      mode => mode,
    };
    let mut options = self.options;
    if mode == RenderMode::Biomes {
      options.water.fill = self.ecoregion_water;
    }
    RenderSettings { mode, options }
  }

  fn set_seed(&mut self, ctx: &egui::Context, seed: u64) {
    println!("Using seed {seed}");
    self.applied = self.generator.config();
    self.session = Session::new(ctx, seed, self.applied.clone());
    self.store.set_world(ctx, &self.session.world);
    self.tiles.invalidate();
    self.seed_text = seed.to_string();
    self.seed_error = None;
  }

  /// Generates the map again if the generator settings have changed in a way
  /// that it shows. What is on screen stays until it is replaced.
  fn apply_settings(&mut self, ctx: &egui::Context) {
    let config = self.generator.config();
    let stale = Stale::between(&self.applied, &config);
    if stale.is_empty() {
      // Such as splines that nothing reads. Later changes compare with these.
      self.applied = config;
      return;
    }

    // While dragging, give each change a chance to be seen, rather than
    // throwing away all of its work for the next one.
    if ctx.input(|i| i.pointer.any_down()) {
      let (at, painted) = self.applied_at;
      let waited = at.elapsed();
      let shown = self.store.complete() && self.tiles.settled();
      let ready = waited >= MIN_APPLY
        && (shown
          || (waited >= APPLY_PATIENCE.0 && self.tiles.painted() > painted)
          || waited >= APPLY_PATIENCE.1);
      if !ready {
        ctx.request_repaint_after(MIN_APPLY / 2);
        return;
      }
    }

    self.session.reconfigure(ctx, config.clone(), stale.drainage());
    self.store.reconfigure(&self.session.world, |kind| stale.contains(kind));
    self.applied = config;
    self.applied_at = (Instant::now(), self.tiles.painted());
  }

  pub fn load_seed(&mut self, ctx: &egui::Context) {
    match self.seed_text.trim().parse() {
      Ok(seed) if seed == self.session.world.seed => self.seed_error = None,
      Ok(seed) => self.set_seed(ctx, seed),
      Err(e) => self.seed_error = Some(format!("Invalid seed: {e}")),
    }
  }

  pub fn run(&mut self, ctx: &egui::Context, action: Action) {
    if !self.applies(action) {
      return;
    }
    match action {
      Action::Mode(mode) => {
        if mode == RenderMode::Biomes && self.mode != mode {
          self.ecoregion_water = true;
        }
        self.mode = mode;
      }
      Action::AccurateHeight => self.options.accurate_height ^= true,
      Action::EcoregionBoundaries => self.options.ecoregion_boundaries ^= true,
      Action::ExactClimateBoundaries => self.options.exact_climate_boundaries ^= true,
      Action::Water if self.mode == RenderMode::Biomes => self.ecoregion_water ^= true,
      Action::Water => self.options.water.fill ^= true,
      Action::WaterHatching => self.options.water.hatching ^= true,
      Action::ChunkBorders => self.chunk_borders ^= true,
      Action::Vectors => self.vectors ^= true,
      Action::ColorKey => self.color_key ^= true,
      Action::NextThreshold => {
        let next = THRESHOLDS.iter().position(|&t| t == self.threshold).map_or(0, |i| i + 1);
        self.threshold = THRESHOLDS[next % THRESHOLDS.len()];
      }
      Action::WatershedColors => self.watershed_colors ^= true,
      Action::SamplePoints => self.sample_points ^= true,
      Action::ContourLines => self.options.contour_lines ^= true,
      Action::ContourInterval => {
        // Automatic, then each of the intervals.
        self.contours = match self.contours {
          None => Some(contours::INTERVALS[0]),
          Some(picked) => contours::INTERVALS.iter().copied().find(|&i| i > picked),
        };
      }
      Action::RandomSeed => self.set_seed(ctx, rand::random()),
      Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
    }
  }

  /// Whether this action is an on/off setting, and if so, whether it is on.
  pub fn toggled(&self, action: Action) -> Option<bool> {
    match action {
      Action::AccurateHeight => Some(self.options.accurate_height),
      Action::EcoregionBoundaries => Some(self.options.ecoregion_boundaries),
      Action::ExactClimateBoundaries => Some(self.options.exact_climate_boundaries),
      Action::Water => Some(self.render_settings().options.water.fill),
      Action::WaterHatching => Some(self.options.water.hatching),
      Action::ChunkBorders => Some(self.chunk_borders),
      Action::Vectors => Some(self.vectors),
      Action::ColorKey => Some(self.color_key),
      Action::WatershedColors => Some(self.watershed_colors),
      Action::SamplePoints => Some(self.sample_points),
      Action::ContourLines => Some(self.options.contour_lines || self.mode == RenderMode::Topo),
      Action::Mode(_)
      | Action::NextThreshold
      | Action::ContourInterval
      | Action::RandomSeed
      | Action::Quit => None,
    }
  }

  fn keyboard(&mut self, ctx: &egui::Context) {
    // Leave shortcut characters available to an active text editor.
    if self.typing {
      return;
    }
    let pressed: Vec<Action> = ctx.input(|input| {
      input
        .events
        .iter()
        .filter_map(|event| match event {
          egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. } => {
            actions::all().find(|b| b.matches(*key, *modifiers)).map(|b| b.action)
          }
          _ => None,
        })
        .collect()
    });
    for action in pressed {
      self.run(ctx, action);
    }
  }

  fn map(&mut self, ui: &mut egui::Ui) {
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::BLACK);

    if response.dragged() {
      self.view.drag(response.drag_delta());
    }

    let mut request = None;
    if let Some(mouse) = response.hover_pos() {
      let offset = mouse - rect.min;
      let notches = ui.input(scroll_notches);
      if notches != 0.0 {
        self.view.zoom_around(offset, notches, ui.ctx().pixels_per_point());
      }

      // Sample at the top of the world, to pick the surface biome.
      let block = self.view.block_at(offset);
      let pos = Pos::new(block.0.floor() as i32, 255, block.1.floor() as i32);
      let accurate = self.options.accurate_height;
      request = Some(HoverRequest { pos, accurate, mode: self.mode });
    }
    self.session.hover.update(ui.ctx(), request);

    let settings = self.render_settings();
    let area = self.view.area(rect, ui.ctx().pixels_per_point());
    self.store.update(tiles::demand(settings, area));
    self.tiles.update(ui.ctx(), &self.store, settings, area);
    let session = &mut self.session;
    self.view.draw_tiles(&painter, rect, &self.tiles);

    let topo = settings.mode == RenderMode::Topo;
    if settings.contour_lines() {
      let pixels_per_block = self.view.zoom() * f64::from(ui.ctx().pixels_per_point());
      let interval = contours::interval(self.contours, pixels_per_block);
      let style = if topo { Style::Topo } else { Style::Overlay };
      self.view.draw_contours(&painter, rect, &self.tiles, interval, style);
      if self.interval != interval {
        self.interval = interval;
        // The panel showing it has already been drawn.
        ui.ctx().request_repaint();
      }
    }

    session.overlay.draw(
      &painter,
      rect,
      &self.view,
      settings.mode,
      self.threshold,
      self.sample_points,
    );
    if self.vectors && self.mode == RenderMode::Drainage {
      session.vectors.draw(&painter, rect, &self.view);
      let visuals = ui.visuals();
      let caption = painter.layout_no_wrap(
        "cyan: river | orange: valley | arrows: downstream".to_owned(),
        FontId::proportional(14.0),
        visuals.text_color(),
      );
      let area = Align2::LEFT_BOTTOM.anchor_rect(Rect::from_min_size(
        rect.left_bottom() + Vec2::new(8.0, -8.0),
        caption.size(),
      ));
      painter.rect(area.expand(4.0), 3.0, visuals.window_fill, visuals.window_stroke);
      painter.galley(area.min, caption, visuals.text_color());
    }
    let arrow = session.hover.latest().and_then(|hover| hover.arrow);
    if let Some((mode, from, to)) = arrow
      && mode == self.mode
    {
      self.view.draw_arrow(&painter, rect, from, to);
    }
    if let Some(pos) = self.session.hover.pos() {
      self.view.draw_block_outline(&painter, rect, pos);
    }
    if self.chunk_borders {
      self.view.draw_chunk_borders(&painter, rect);
    }
    if self.color_key {
      self.draw_color_key(ui.ctx(), rect);
    }
  }

  fn draw_color_key(&self, ctx: &egui::Context, map: egui::Rect) {
    let (title, mut rows) =
      legend::color_key(self.render_settings().mode, self.sample_points, self.interval);
    if self.mode == RenderMode::Biomes && self.ecoregion_water {
      rows.push((crate::color::Color::from_hex(legend::NAVY), "Water"));
    }
    if self.options.contour_lines && self.mode != RenderMode::Topo {
      rows.extend(legend::contour_key(self.interval, Style::Overlay));
    }

    egui::Window::new(title)
      .id(egui::Id::new("color key"))
      .pivot(Align2::RIGHT_TOP)
      .fixed_pos(map.right_top() + Vec2::new(-12.0, 12.0))
      .collapsible(false)
      .resizable(false)
      .vscroll(self.mode == RenderMode::Biomes)
      .show(ctx, |ui| {
        if self.mode == RenderMode::Biomes {
          let generator = &self.session.world.generator;
          for (climate, label) in legend::climate_legend().into_iter()
            .chain([(rgen_biome::ClimateType::GeoTest, "Geo Test")]) {
            let regions = generator.ecoregion_rows(climate);
            let heading = egui::RichText::new(label)
              .background_color(legend::climate_color(climate).to_egui())
              .color(Color32::BLACK);
            ui.collapsing(heading, |ui| {
              if regions.is_empty() {
                key_row(ui, legend::climate_color(climate), label);
              }
              for (index, region) in regions.iter().enumerate() {
                use rgen_biome::ClimateType::*;
                let name = match (climate, index) {
                  (Tropical, 1) => "Mangrove Rainforest",
                  (HotDesert, 1) => "Green Desert",
                  _ => region.name,
                };
                key_row(ui, legend::ecoregion_color(climate, index, regions.len()), &name.replace('_', " "));
              }
            });
          }
        }
        for (color, name) in rows {
          key_row(ui, color, name);
        }
      });
  }
}

fn key_row(ui: &mut egui::Ui, color: crate::color::Color, name: &str) {
  ui.horizontal(|ui| {
    let (swatch, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
    // Some colors are close to that of the window.
    let border = ui.visuals().window_stroke;
    ui.painter().rect(swatch, 0.0, color.to_egui(), border);
    ui.label(name);
  });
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

    self.side_panel(ctx);
    self.apply_settings(ctx);
    egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| self.map(ui));
    self.typing = ctx.memory(|m| m.focus())
      .is_some_and(|id| egui::text_edit::TextEditState::load(ctx, id).is_some());
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn entering_ecoregions_enables_water_and_preserves_other_modes_water_setting() {
    let ctx = egui::Context::default();
    let mut app = App::new(&ctx, 1234);
    assert!(app.render_settings().options.water.fill);
    app.run(&ctx, Action::Water);
    assert_eq!(app.toggled(Action::Water), Some(false));
    app.run(&ctx, Action::Mode(RenderMode::Climate));
    assert!(!app.render_settings().options.water.fill);
    app.run(&ctx, Action::Mode(RenderMode::Biomes));
    assert!(app.render_settings().options.water.fill);
    app.run(&ctx, Action::Mode(RenderMode::Height));
    assert!(!app.render_settings().options.water.fill);
  }
}
