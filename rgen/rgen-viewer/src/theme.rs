//! The colors of the UI chrome: a beige light theme with the palette of the
//! river network map. Map content has its own colors, in `legend.rs`.

use eframe::egui::{
  self, Color32, Stroke, Visuals,
  epaint::Shadow,
  style::{WidgetVisuals, Widgets},
};

const BEIGE: Color32 = Color32::from_rgb(222, 216, 196);
const CREAM: Color32 = Color32::from_rgb(242, 238, 226);
/// Windows and popups, which sit on top of the panel or the map.
const PALE_BEIGE: Color32 = Color32::from_rgb(232, 227, 210);
const BUTTON: Color32 = Color32::from_rgb(208, 200, 176);
const HOVERED: Color32 = Color32::from_rgb(194, 183, 154);
const PRESSED: Color32 = Color32::from_rgb(180, 167, 136);
const GREY_BROWN: Color32 = Color32::from_rgb(150, 144, 128);
const BROWN: Color32 = Color32::from_rgb(170, 100, 50);
const NAVY: Color32 = Color32::from_rgb(46, 82, 128);
/// Behind selected things, light enough for dark text.
const PALE_NAVY: Color32 = Color32::from_rgb(162, 180, 204);
const INK: Color32 = Color32::from_rgb(38, 34, 26);
const DARK_RED: Color32 = Color32::from_rgb(150, 36, 24);

/// Sets the theme. The system theme must not be followed, or it would replace
/// this one.
pub fn apply(ctx: &egui::Context) { ctx.set_visuals(visuals()); }

fn visuals() -> Visuals {
  let base = Visuals::light();
  let widget = |from: WidgetVisuals, fill: Color32, border: Stroke| WidgetVisuals {
    bg_fill: fill,
    weak_bg_fill: fill,
    bg_stroke: border,
    fg_stroke: Stroke::new(from.fg_stroke.width, INK),
    ..from
  };
  let Widgets { noninteractive, inactive, hovered, active, open } = base.widgets;

  Visuals {
    widgets: Widgets {
      noninteractive: WidgetVisuals {
        // Weak text is faded towards this, so it is darker than the panel to
        // keep that text readable.
        weak_bg_fill: GREY_BROWN,
        ..widget(noninteractive, BEIGE, Stroke::new(1.0_f32, GREY_BROWN))
      },
      inactive:       widget(inactive, BUTTON, Stroke::new(1.0_f32, GREY_BROWN)),
      hovered:        widget(hovered, HOVERED, Stroke::new(1.5_f32, BROWN)),
      active:         widget(active, PRESSED, Stroke::new(1.5_f32, NAVY)),
      open:           widget(open, HOVERED, Stroke::new(1.0_f32, NAVY)),
    },
    selection: egui::style::Selection {
      bg_fill: PALE_NAVY,
      // Also the text of selected things, and the border of a focused field.
      stroke:  Stroke::new(1.0_f32, Color32::from_rgb(16, 34, 66)),
    },
    hyperlink_color: NAVY,
    faint_bg_color: PALE_BEIGE,
    extreme_bg_color: CREAM,
    code_bg_color: PALE_BEIGE,
    warn_fg_color: BROWN,
    error_fg_color: DARK_RED,
    panel_fill: BEIGE,
    window_fill: PALE_BEIGE,
    window_stroke: Stroke::new(1.0_f32, GREY_BROWN),
    window_shadow: Shadow { extrusion: 12.0, color: Color32::from_black_alpha(40) },
    popup_shadow: Shadow { extrusion: 8.0, color: Color32::from_black_alpha(40) },
    ..base
  }
}
