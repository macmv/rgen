use eframe::egui;

mod actions;
mod app;
mod color;
mod contours;
mod facts;
mod generator;
mod hover;
mod keycap;
mod legend;
mod map;
mod overlay;
mod panel;
mod pool;
mod region;
mod relief;
mod render;
mod store;
mod theme;
mod tiles;
mod topo;
mod vectors;
mod world;

fn main() -> Result<(), eframe::Error> {
  let seed = match std::env::args().nth(1) {
    Some(arg) => arg.parse().unwrap_or_else(|e| {
      eprintln!("Invalid seed: {e}");
      std::process::exit(1);
    }),
    None => rand::random::<u64>(),
  };
  println!("Using seed {seed}");

  let options = eframe::NativeOptions {
    viewport: egui::ViewportBuilder::default().with_inner_size([1400.0, 900.0]),
    follow_system_theme: false,
    default_theme: eframe::Theme::Light,
    ..Default::default()
  };
  eframe::run_native(
    "RGen Viewer",
    options,
    Box::new(move |cc| {
      theme::apply(&cc.egui_ctx);
      Box::new(app::App::new(&cc.egui_ctx, seed))
    }),
  )
}
