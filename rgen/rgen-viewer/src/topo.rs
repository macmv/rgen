//! The colors of the topographic map: beige land with a faint hillshade, navy
//! water. Its contour lines are drawn by [`crate::contours`].

use crate::{
  color::Color,
  legend::{BEIGE, NAVY},
  relief,
};

/// The color of the map under the contours.
pub fn base_color(water: bool, gradient: (f64, f64)) -> Color {
  if water {
    Color::from_hex(NAVY)
  } else {
    relief::hillshade(Color::from_hex(BEIGE), gradient, 0.3)
  }
}
