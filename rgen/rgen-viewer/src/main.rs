use eframe::egui;

mod actions;
mod app;
mod color;
mod facts;
mod hover;
mod keycap;
mod legend;
mod map;
mod overlay;
mod panel;
mod pool;
mod region;
mod render;
mod store;
mod tiles;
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
    ..Default::default()
  };
  eframe::run_native(
    "RGen Viewer",
    options,
    Box::new(move |cc| Box::new(app::App::new(&cc.egui_ctx, seed))),
  )
}
