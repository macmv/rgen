//! What is known about the block under the mouse.

use rgen_base::Pos;

use crate::world::World;

/// Kept so that it is only sampled when the mouse moves to another block.
pub struct Hover {
  pub pos:  Pos,
  pub rows: Vec<(&'static str, String)>,
}

impl Hover {
  pub fn new(world: &World, pos: Pos) -> Hover {
    let g = &world.generator;
    let chunk = pos.chunk();
    let surface = world.surface(pos);
    let water = if surface.water { " (water)" } else { "" };
    let rows = vec![
      ("Block", format!("{}, {}", pos.x, pos.z)),
      ("Chunk", format!("{}, {}", chunk.x, chunk.z)),
      ("Height", format!("{:.2}{water}", surface.height)),
      ("Biome", g.choose_biome(pos).name.to_string()),
      ("Geography", format!("{:?}", g.geographic_type(pos))),
      ("Climate", format!("{:?}", g.climate_type(pos))),
      ("Continentalness", format!("{:.5}", g.sample_continentalness(pos))),
      ("Erosion", format!("{:.5}", g.sample_erosion(pos))),
      ("Peaks and valleys", format!("{:.5}", g.sample_peaks_valleys(pos))),
    ];
    Hover { pos, rows }
  }
}
