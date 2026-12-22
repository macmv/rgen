#![cfg(feature = "inspector")]

use rgen_base::Pos;
use rgen_biome::{
  WorldBiomes,
  config::{Config, Settings},
};
use rgen_world::Context;

type Column = (f64, f64, f64, &'static str, String, (i32, i32));

/// Everything about some columns that the settings could change.
fn sample(world: &WorldBiomes) -> Vec<Column> {
  (0..24)
    .map(|i| {
      let pos = Pos::new(i * 397 - 4000, 255, i * 211 - 2000);
      (
        world.sample_height(pos),
        world.sample_peaks_valleys(pos),
        world.broad_elevation(pos),
        world.choose_biome(pos).name,
        format!("{:?} {:?}", world.geographic_type(pos), world.climate_type(pos)),
        world.drainage(pos).outlet,
      )
    })
    .collect()
}

fn sample_with(world: &WorldBiomes, config: Config) -> Vec<Column> {
  Settings::new(config).enter();
  sample(world)
}

#[test]
fn settings_change_what_their_threads_generate() {
  let ctx = Context::new_test(1234);
  let world = WorldBiomes::new(&ctx.blocks, ctx.seed);
  let plain = sample(&world);
  assert_eq!(sample_with(&world, Config::game()), plain);

  let mut raised = Config::game();
  for key in &mut raised.splines.continentalness.storage {
    key.1 += 40.0;
  }
  // Flat terrain ignores the splines.
  assert_eq!(sample_with(&world, raised.clone()), plain);
  raised.flat_terrain = false;
  let splined = sample_with(&world, Config { flat_terrain: false, ..Config::game() });
  assert_ne!(splined, plain);
  assert_ne!(sample_with(&world, raised), splined);

  for config in [
    Config { watersheds: true, ..Config::game() },
    Config { working_climate_mix: false, ..Config::game() },
    Config { biomes: false, ..Config::game() },
  ] {
    assert_ne!(sample_with(&world, config.clone()), plain, "{config:?}");
    // Nothing is left in the caches of this thread.
    assert_eq!(sample_with(&world, Config::game()), plain, "after {config:?}");
  }

  // Another thread, which entered nothing, generates what the game does.
  Settings::new(Config { watersheds: true, ..Config::game() }).enter();
  std::thread::scope(|scope| {
    scope.spawn(|| assert_eq!(sample(&world), plain));
  });
}
