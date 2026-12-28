//! A control which shows the key that triggers it, drawn as a keycap.

use eframe::egui::{
  Align2, Color32, FontId, Rect, Response, Sense, Shape, TextStyle, Ui, Vec2, Widget, WidgetInfo,
  WidgetText, WidgetType, pos2, vec2,
};

use crate::actions::Binding;

/// Every keycap is the same size, so that the names next to them line up.
const CAP_SIZE: Vec2 = vec2(24.0, 17.0);
const CAP_ROUNDING: f32 = 3.0;
const CAP_FONT_SIZE: f32 = 10.0;
/// How much of the sides of the key shows below its top, which makes it look
/// raised.
const CAP_DEPTH: f32 = 2.0;
/// Space between the keycap and the name of the binding.
const CAP_SPACING: f32 = 5.0;

#[derive(Clone, Copy)]
pub enum Kind {
  Button,
  /// One of several choices, and whether it is the chosen one.
  Choice(bool),
  /// An on/off setting, and whether it is on.
  Checkbox(bool),
}

/// The whole control is one widget, so clicking anywhere on it, including on
/// the keycap, does the same thing.
pub struct KeyControl<'a> {
  pub binding: &'a Binding,
  pub kind:    Kind,
}

impl Widget for KeyControl<'_> {
  fn ui(self, ui: &mut Ui) -> Response {
    let KeyControl { binding, kind } = self;
    let padding = ui.spacing().button_padding;
    let checkbox_width = match kind {
      Kind::Checkbox(_) => ui.spacing().icon_width + ui.spacing().icon_spacing,
      Kind::Button | Kind::Choice(_) => 0.0,
    };

    // Everything left of the name.
    let key = binding.key_name();
    let cap_width = key.map_or(0.0, |label| CAP_SIZE.x.max(label.len() as f32 * 7.0 + 6.0));
    let prefix = padding.x + checkbox_width + key.map_or(0.0, |_| cap_width + CAP_SPACING);
    let name = WidgetText::from(binding.name).into_galley(
      ui,
      None,
      ui.available_width() - prefix - padding.x,
      TextStyle::Button,
    );

    // At least a point of the control shows above and below the keycap.
    let height =
      (name.size().y + 2.0 * padding.y).max(CAP_SIZE.y + 2.0).max(ui.spacing().interact_size.y);
    let size = vec2(prefix + name.size().x + padding.x, height);
    // At least, so that the whole row of a dropdown is highlighted.
    let (rect, response) = ui.allocate_at_least(size, Sense::click());
    response.widget_info(|| match kind {
      Kind::Button => WidgetInfo::labeled(WidgetType::Button, binding.name),
      Kind::Choice(on) => WidgetInfo::selected(WidgetType::SelectableLabel, on, binding.name),
      Kind::Checkbox(on) => WidgetInfo::selected(WidgetType::Checkbox, on, binding.name),
    });

    if !ui.is_rect_visible(rect) {
      return response;
    }

    let visuals = match kind {
      Kind::Choice(selected) => ui.style().interact_selectable(&response, selected),
      Kind::Button | Kind::Checkbox(_) => *ui.style().interact(&response),
    };

    // The background, drawn the way egui draws its own widgets of each kind.
    let framed = match kind {
      Kind::Button => true,
      Kind::Choice(selected) => selected || response.hovered() || response.has_focus(),
      Kind::Checkbox(_) => false,
    };
    if framed {
      ui.painter().rect(
        rect.expand(visuals.expansion),
        visuals.rounding,
        visuals.weak_bg_fill,
        visuals.bg_stroke,
      );
    }

    let mut left = rect.left() + padding.x;
    if let Kind::Checkbox(on) = kind {
      let area = Rect::from_min_max(pos2(left, rect.top()), rect.max);
      let (check, frame) = ui.spacing().icon_rectangles(area);
      ui.painter().rect(
        frame.expand(visuals.expansion),
        visuals.rounding,
        visuals.bg_fill,
        visuals.bg_stroke,
      );
      if on {
        ui.painter().add(Shape::line(
          vec![
            pos2(check.left(), check.center().y),
            pos2(check.center().x, check.bottom()),
            pos2(check.right(), check.top()),
          ],
          visuals.fg_stroke,
        ));
      }
      left += checkbox_width;
    }

    if let Some(label) = key {
      let cap = Rect::from_min_size(pos2(left, rect.center().y - CAP_SIZE.y / 2.0), vec2(cap_width, CAP_SIZE.y));
      paint_cap(ui, cap, label, response.hovered());
      left = cap.right() + CAP_SPACING;
    }
    let name_pos = pos2(left, rect.center().y - name.size().y / 2.0);
    ui.painter().galley(name_pos, name, visuals.text_color());

    response
  }
}

/// The keycap has its own background, so that it reads the same on top of a
/// plain, hovered, or selected control.
fn paint_cap(ui: &Ui, rect: Rect, key: &str, hovered: bool) {
  let visuals = ui.visuals();
  let edge: Color32 = if hovered {
    visuals.widgets.hovered.bg_stroke.color
  } else {
    visuals.widgets.noninteractive.bg_stroke.color
  };
  // On whole pixels, so that the thin edges are sharp and every cap matches.
  let snap = |v: f32| ui.painter().round_to_pixel(v);
  let rect = Rect::from_min_size(pos2(snap(rect.left()), snap(rect.top())), rect.size());
  ui.painter().rect_filled(rect, CAP_ROUNDING, edge);
  let face = Rect::from_min_max(rect.min + vec2(1.0, 1.0), rect.max - vec2(1.0, 1.0 + CAP_DEPTH));
  ui.painter().rect_filled(face, CAP_ROUNDING - 1.0, visuals.extreme_bg_color);
  ui.painter().text(
    face.center(),
    Align2::CENTER_CENTER,
    key,
    FontId::proportional(CAP_FONT_SIZE),
    visuals.weak_text_color(),
  );
}
