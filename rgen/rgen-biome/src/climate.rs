use rgen_placer::noise::{NoiseGenerator, OctavedNoise, PerlinNoise};

/// Independent Perlin fields for sampling the climate table.
pub(crate) struct ClimateNoise {
  temperature: OctavedNoise<PerlinNoise, 3>,
  humidity:    OctavedNoise<PerlinNoise, 3>,
  boundary:    [PerlinNoise; 2],
}

impl ClimateNoise {
  pub(crate) fn new(seed: u64) -> Self {
    // Add detail to the climate values themselves so nearby boundaries can vary independently.
    let field = |salt| {
      OctavedNoise::new(seed.wrapping_add(salt), 1.0 / 8_000.0)
        .with_lacu(3.25)
        .with_pers(0.34)
    };
    Self {
      temperature: field(0xB81D_746B),
      humidity: field(0x5C92_E13F),
      boundary: [PerlinNoise { seed: seed ^ 0x7124_CC49 }, PerlinNoise { seed: seed ^ 0xBE32_9D17 }],
    }
  }

  /// Returns (temperature, humidity), each normalized to the table's 0–1 range.
  pub(crate) fn sample(&self, x: i32, z: i32) -> (f64, f64) {
    let (x, z) = (f64::from(x), f64::from(z));
    // Displace the sampling position equally for both fields. This adds local
    // bends while preserving the ordering of the climate transitions.
    let u = (0.8 * x + 0.6 * z) / 320.0;
    let v = (0.8 * z - 0.6 * x) / 320.0;
    let x = x + 72.0 * self.boundary[0].generate(u, v);
    let z = z + 72.0 * self.boundary[1].generate(u, v);
    (0.5 + 0.5 * self.temperature.generate(x, z), 0.5 + 0.5 * self.humidity.generate(x, z))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn neighboring_columns_cannot_skip_a_climate_band() {
    for seed in [0, 1, 1234, u64::MAX] {
      let climate = ClimateNoise::new(seed);
      for x in (-2048..2048).step_by(17) {
        for z in (-2048..2048).step_by(23) {
          let (t, h) = climate.sample(x, z);
          let (next_t, next_h) = climate.sample(x + 1, z + 1);
          assert!((t - next_t).abs() < 1.0 / 8.0 && (h - next_h).abs() < 1.0 / 12.0);
        }
      }
    }
  }
}
