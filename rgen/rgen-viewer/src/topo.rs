//! The colors of the topographic map: beige land with a faint hillshade, navy
//! sea and blue water. Its contour lines are drawn by [`crate::contours`].

use crate::{
  color::Color,
  legend::{BEIGE, NAVY, TOPO_WATER},
  relief,
  world::SEA_LEVEL,
};

/// The color of the map under the contours.
pub fn base_color(height: f64, land: bool, gradient: (f64, f64)) -> Color {
  if height < SEA_LEVEL {
    Color::from_hex(if land { TOPO_WATER } else { NAVY })
  } else {
    relief::hillshade(Color::from_hex(BEIGE), gradient, 0.3)
  }
}
