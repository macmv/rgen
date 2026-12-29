//! Defines the JNI interface.

use std::cell::RefCell;

use jni::{
  JNIEnv,
  objects::{JByteArray, JCharArray, JClass, JObject, JShortArray, JString, JValue},
  sys::{jbyte, jint, jlong, jobject, jobjectArray, jstring},
};
use rgen_world::PartialWorldStorage;

use crate::{ctx::Context, lookup_biome_info, lookup_block_info};
use rgen_base::{BiomeId, ChunkPos, ChunkRelPos, Pos, StateId};
use rgen_spline::Cosine;

#[allow(dead_code)]
struct JniWorldStorage<'a, 'b: 'a> {
  env: RefCell<&'a mut JNIEnv<'b>>,
}

impl PartialWorldStorage for JniWorldStorage<'_, '_> {
  fn get(&self, pos: Pos) -> StateId {
    let raw_id = self
      .env
      .borrow_mut()
      .call_static_method(
        "net/macmv/rgen/rust/RustGenerator",
        "get_block",
        "(IIII)S",
        &[JValue::Int(0), JValue::Int(pos.x), JValue::Int(pos.y), JValue::Int(pos.z)],
      )
      .unwrap();

    StateId(raw_id.s().unwrap() as u16)
  }

  fn set(&mut self, pos: Pos, block: StateId) {
    self
      .env
      .borrow_mut()
      .call_static_method(
        "net/macmv/rgen/rust/RustGenerator",
        "set_block",
        "(IIIIS)V",
        &[
          JValue::Int(0),
          JValue::Int(pos.x),
          JValue::Int(pos.y),
          JValue::Int(pos.z),
          JValue::Short(block.0 as i16),
        ],
      )
      .unwrap();
  }

  fn surfaces(&self, _: Pos) -> &[u8] { &[] }
}

/// Initializes the terrain generator for a specific seed. Call this function on
/// each world load.
#[unsafe(no_mangle)]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_init(_env: JNIEnv, _class: JClass) {
  crate::logger::init();

  let server_addr = format!("127.0.0.1:{}", puffin_http::DEFAULT_PORT);
  let puffin_server = puffin_http::Server::new(&server_addr).unwrap();
  unsafe {
    PUFFIN_SERVER = Some(puffin_server);
  }
  puffin::set_scopes_on(true);
}

static mut PUFFIN_SERVER: Option<puffin_http::Server> = None;

#[unsafe(no_mangle)]
pub extern "system" fn rgen_deinit() {
  // Drop the server, to unbind from the port.
  unsafe {
    PUFFIN_SERVER = None;
  }
}

/// Initializes the terrain generator for a specific seed. Call this function on
/// each world load.
#[unsafe(no_mangle)]
#[cfg_attr(not(feature = "dev"), allow(unused_variables))]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_init_1world(
  mut env: JNIEnv,
  _class: JClass,
  seed: jlong,
  world_dir: JString,
) {
  let blocks = lookup_block_info(&mut env);
  let biomes = lookup_biome_info(&mut env);

  #[cfg(feature = "dev")]
  {
    let world_dir: String = env.get_string(&world_dir).unwrap().into();
    Context::init(blocks, biomes, seed, std::path::Path::new(&world_dir));
  }

  #[cfg(not(feature = "dev"))]
  Context::init(blocks, biomes, seed);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_wait_1for_1log(
  mut env: JNIEnv,
  _class: JClass,
) -> jobject {
  let Some(log) = crate::logger::poll() else { return std::ptr::null_mut() };
  let result = (|| -> jni::errors::Result<jobject> {
    let jmessage = env.new_string(log.message)?;
    let obj = env.new_object("net/macmv/rgen/rust/OwnedLog", "()V", &[])?;
    env.set_field(&obj, "level", "B", (log.level as i8).into())?;
    env.set_field(&obj, "message", "Ljava/lang/String;", (&jmessage).into())?;
    Ok(obj.into_raw())
  })();
  match result {
    Ok(obj) => obj,
    Err(jni::errors::Error::JavaException) => std::ptr::null_mut(),
    Err(error) => {
      let _ = env.throw_new("java/lang/IllegalStateException", error.to_string());
      std::ptr::null_mut()
    }
  }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_build_1chunk(
  env: JNIEnv,
  _class: JClass,
  data: JCharArray,
  surfaces: JShortArray,
  chunk_x: jint,
  chunk_z: jint,
) {
  let len = env.get_array_length(&data).unwrap();
  assert_eq!(len, 65536, "data array must be 65536 elements long");

  assert_eq!(env.get_array_length(&surfaces).unwrap(), 256);

  Context::run(|ctx| {
    puffin::GlobalProfiler::lock().new_frame();

    ctx.world.generate(ChunkPos::new(chunk_x, chunk_z), |chunk| {
      env.set_char_array_region(data, 0, chunk.data()).unwrap();
      let heights: [i16; 256] = std::array::from_fn(|index| {
        let column = ChunkRelPos::new((index & 15) as u8, 0, (index >> 4) as u8);
        chunk.surfaces(column).first().map_or(-1, |&y| i16::from(y))
      });
      env.set_short_array_region(surfaces, 0, &heights).unwrap();
    });
  });
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_build_1biomes(
  env: JNIEnv,
  _class: JClass,
  biomes: JByteArray,
  mountain_biomes: JByteArray,
  chunk_x: jint,
  chunk_z: jint,
) {
  let len = env.get_array_length(&biomes).unwrap();
  assert_eq!(len, 256, "biomes array must be 256 elements long");

  assert_eq!(env.get_array_length(&mountain_biomes).unwrap(), 256);
  let mut biome_out = [0; 256];
  let mut mountain_out = [-1; 256];

  Context::run(|ctx| {
    let chunk_pos = ChunkPos::new(chunk_x, chunk_z);

    // The game asks for this just after `build_chunk`, so the chunk and the
    // biomes worked out for it are nearly always still around.
    let cache = ctx.world.chunk_cache(chunk_pos);
    let columns = ctx.generator.chunk_surface_biome_ids(cache.as_ref(), chunk_pos);

    for x in 0..16 {
      for z in 0..16 {
        let (biome, mountain) = columns[x][z];
        let index = (z << 4 | x) as usize;
        biome_out[index] = ctx.context.biomes.lookup(biome).unwrap_or(BiomeId::VOID).0 as i8;
        if let Some(id) = mountain.and_then(|id| ctx.context.biomes.lookup(id)) {
          mountain_out[index] = id.0 as i8;
        }
      }
    }
  });

  env.set_byte_array_region(biomes, 0, &biome_out).unwrap();
  env.set_byte_array_region(mountain_biomes, 0, &mountain_out).unwrap();
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_build_1biomes_1region(
  env: JNIEnv,
  _class: JClass,
  biomes: JByteArray,
  cell_x: jint,
  cell_z: jint,
  width: jint,
  height: jint,
) {
  let len = env.get_array_length(&biomes).unwrap();
  assert_eq!(len, width * height, "biomes array must be 256 elements long");

  let mut biome_out = vec![0; (width * height) as usize];

  Context::run(|ctx| {
    for x in 0..width {
      for z in 0..height {
        // Neil's stupid ass caves are causing problems again the fix of 255
        // makes the vanilla biome set to the surface rgen biome rather
        // than the underground bullshit.
        let pos = Pos::new((x + cell_x) * 4, 255, (z + cell_z) * 4);

        let biome = ctx.generator.choose_biome(pos).id;
        biome_out[(z * width + x) as usize] =
          ctx.context.biomes.lookup(biome).unwrap_or(BiomeId::VOID).0 as i8;
      }
    }
  });

  env.set_byte_array_region(biomes, 0, &biome_out).unwrap();
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_debug_1info(
  mut env: JNIEnv,
  _class: JClass,
  block_x: jint,
  block_y: jint,
  block_z: jint,
  overlay: jint,
) -> jobjectArray {
  let pos = Pos::new(block_x, block_y, block_z);

  let lines = Context::run(|ctx| {
    let biome = if overlay != 0 {
      ctx.generator.choose_surface_biome(pos)
    } else {
      ctx.generator.choose_biome(pos)
    };
    let ecoregion = ctx.generator.ecoregion_at(pos).unwrap_or("none");

    let continentalness = ctx.generator.sample_continentalness(pos);
    let peaks_valleys = ctx.generator.sample_peaks_valleys(pos);
    let erosion = ctx.generator.sample_erosion(pos);

    let continentalness_cat = ctx.generator.continentalness_category(pos);
    let peaks_valleys_cat = ctx.generator.peaks_valleys_category(pos);
    let erosion_cat = ctx.generator.erosion_category(pos);

    let geographic_type = ctx.generator.geographic_type(pos);
    let climate_type = ctx.generator.climate_type(pos);

    let c = rgen_biome::CONTINENTALNESS.sample::<Cosine>(continentalness);
    let i = rgen_biome::HEIGHT_IMPACT.sample::<Cosine>(c / 128.0);
    let p = rgen_biome::PEAKS_VALLEYS.sample::<Cosine>(peaks_valleys);
    let e = rgen_biome::EROSION.sample::<Cosine>(erosion);

    let mut lines = if overlay != 0 {
      vec![
        format!("Climate: {climate_type:?}"),
        format!("Ecoregion: {ecoregion}"),
        format!("Geography: {geographic_type:?}"),
        format!("Biome: {} · {}", biome.display_name, biome.name),
      ]
    } else {
      vec![format!("biome: {} | id: {} | ecoregion: {ecoregion}", biome.display_name, biome.name)]
    };
    lines.extend([
      format!("Continentalness: {continentalness_cat:?} ({continentalness:.3})"),
      format!("Peaks: {peaks_valleys_cat:?} ({peaks_valleys:.3})"),
      format!("Erosion: {erosion_cat} ({erosion:.3})"),
    ]);
    if overlay == 0 {
      lines.push(format!("geo: {geographic_type:?}, clim: {climate_type:?}"));
    }
    lines.push(format!("C: {c:.3}  P: {p:.3}  E: {e:.3}  I: {i:.3}"));
    lines
  });

  let mut arr = env
    .new_object_array(lines.len() as i32, "java/lang/String", env.new_string("").unwrap())
    .unwrap();
  for (i, line) in lines.iter().enumerate() {
    env.set_object_array_element(&mut arr, i as i32, env.new_string(line).unwrap()).unwrap();
  }
  arr.as_raw()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_climateTypes(
  mut env: JNIEnv, _class: JClass,
) -> jobjectArray {
  use rgen_biome::ClimateType;
  let names: Vec<_> = ClimateType::all().chain([ClimateType::DEBUG, ClimateType::GEO_TEST])
    .map(|c| c.name().to_lowercase().replace(' ', "_")).collect();
  let array = env.new_object_array(names.len() as i32, "java/lang/String", JObject::null()).unwrap();
  for (i, name) in names.iter().enumerate() {
    env.set_object_array_element(&array, i as i32, env.new_string(name).unwrap()).unwrap();
  }
  array.into_raw()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_get_1biome_1at(
  _env: JNIEnv,
  _class: JClass,
  block_x: jint,
  block_z: jint,
) -> jbyte {
  let pos = Pos::new(block_x, 0, block_z);

  Context::run(|ctx| {
    let biome = ctx.generator.choose_surface_biome(pos);
    ctx.context.biomes.lookup(biome.id).unwrap_or(BiomeId::VOID).0 as i8
  })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_get_1biome_1name_1at(
  env: JNIEnv,
  _class: JClass,
  block_x: jint,
  block_y: jint,
  block_z: jint,
) -> jstring {
  let pos = Pos::new(block_x, block_y, block_z);

  let biome = Context::run(|ctx| {
    let biome = ctx.generator.choose_biome(pos);

    biome.display_name.to_string()
  });

  env.new_string(biome).unwrap().as_raw()
}

// This is for re-loading the generator.
#[unsafe(no_mangle)]
pub extern "system" fn rgen_get_seed() -> u64 { Context::run(|ctx| ctx.context.seed) }
