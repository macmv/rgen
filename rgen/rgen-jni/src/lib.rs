//! Defines the JNI interface, and allows for dynamically reloading the actual
//! JNI implementation.

#![allow(non_snake_case)]

use std::{
  ffi::{CStr, CString, OsStr},
  os::unix::ffi::OsStrExt,
  path::Path,
  process::Command,
  sync::atomic::{AtomicUsize, Ordering},
};

use jni::{
  JNIEnv,
  objects::{JByteArray, JCharArray, JClass, JString, JValue},
  sys::{jbyte, jint, jlong, jobject, jobjectArray, jstring},
};
use libc::{Dl_info, RTLD_LOCAL, RTLD_NOW, c_void, dladdr, dlerror, dlopen, dlsym};
use parking_lot::RwLock;

const PROJECT_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

macro_rules! functions {
  (
    $(
      fn $name:ident($($arg:ident: $arg_ty:ty),* $(,)?) -> $ret:ty;
    )*
  ) => {
    struct Symbols {
      handle: *mut c_void,

      rgen_get_seed: fn() -> u64,
      rgen_deinit: fn(),

      Java_net_macmv_rgen_rust_RustGenerator_init: fn(JNIEnv, JClass),

      $(
        $name: fn($($arg_ty),*) -> $ret,
      )*
    }

    $(
      #[unsafe(no_mangle)]
      pub extern "system" fn $name($($arg: $arg_ty),*) -> $ret {
        symbols(|s| {
          (s.$name)($($arg),*)
        })
      }
    )*

    impl Symbols {
      unsafe fn load(handle: *mut c_void) -> Self {
        unsafe {
          Self {
            handle,

            #[allow(clippy::missing_transmute_annotations)]
            rgen_get_seed: std::mem::transmute(sym(handle, CStr::from_bytes_with_nul_unchecked(b"rgen_get_seed\0"))),
            #[allow(clippy::missing_transmute_annotations)]
            rgen_deinit: std::mem::transmute(sym(handle, CStr::from_bytes_with_nul_unchecked(b"rgen_deinit\0"))),

            #[allow(clippy::missing_transmute_annotations)]
            Java_net_macmv_rgen_rust_RustGenerator_init: std::mem::transmute(sym(handle, CStr::from_bytes_with_nul_unchecked(b"Java_net_macmv_rgen_rust_RustGenerator_init\0"))),

            $(
              #[allow(clippy::missing_transmute_annotations)]
              $name: std::mem::transmute(sym(handle, CStr::from_bytes_with_nul_unchecked(concat!(stringify!($name), "\0").as_bytes()))),
            )*
          }
        }
      }
    }
  };
}

unsafe impl Send for Symbols {}
unsafe impl Sync for Symbols {}

functions! {
  fn Java_net_macmv_rgen_rust_RustGenerator_init_1world(
    env: JNIEnv,
    class: JClass,
    seed: jlong,
    world_dir: JString,
  ) -> ();

  fn Java_net_macmv_rgen_rust_RustGenerator_wait_1for_1log(
    env: JNIEnv,
    class: JClass,
  ) -> jobject;

  fn Java_net_macmv_rgen_rust_RustGenerator_build_1chunk(
    env: JNIEnv,
    class: JClass,
    data: JCharArray,
    chunk_x: jint,
    chunk_z: jint,
  ) -> ();

  fn Java_net_macmv_rgen_rust_RustGenerator_build_1biomes(
    env: JNIEnv,
    class: JClass,
    biomes: JByteArray,
    chunk_x: jint,
    chunk_z: jint,
  ) -> ();

  fn Java_net_macmv_rgen_rust_RustGenerator_build_1biomes_1region(
    env: JNIEnv,
    class: JClass,
    biomes: JByteArray,
    cell_x: jint,
    cell_z: jint,
    width: jint,
    height: jint,
  ) -> ();

  fn Java_net_macmv_rgen_rust_RustGenerator_debug_1info(
    env: JNIEnv,
    class: JClass,
    block_x: jint,
    block_y: jint,
    block_z: jint,
  ) -> jobjectArray;

  fn Java_net_macmv_rgen_rust_RustGenerator_get_1biome_1at(
    env: JNIEnv,
    class: JClass,
    block_x: jint,
    block_z: jint,
  ) -> jbyte;

  fn Java_net_macmv_rgen_rust_RustGenerator_get_1biome_1name_1at(
    env: JNIEnv,
    class: JClass,
    block_x: jint,
    block_y: jint,
    block_z: jint,
  ) -> jstring;
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_init(env: JNIEnv, class: JClass) {
  let mut s = SYMBOLS.write();
  if s.is_some() {
    panic!("Library already initialized");
  }
  *s = Some(load());

  (s.as_ref().unwrap().Java_net_macmv_rgen_rust_RustGenerator_init)(env, class);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_net_macmv_rgen_rust_RustGenerator_reload_1generator(
  mut env: JNIEnv,
  class: JClass,
  world_dir: JString,
) -> jint {
  match check() {
    Ok(m) => print_warnings(&mut env, &m),
    Err(m) => {
      print_errors(&mut env, &m);
      return 1;
    }
  };

  let mut s = SYMBOLS.write();
  if let Some(s) = s.as_mut() {
    let seed = (s.rgen_get_seed)();
    (s.rgen_deinit)();

    // We're holding onto the symbols lock, so nothing can access those symbols
    // while we're messing with the file. Still, best practice is to unload them
    // before messing with the file.
    unload(s);
    recompile();
    *s = load();

    // And re-initialize the new generator.
    (s.Java_net_macmv_rgen_rust_RustGenerator_init)(
      unsafe { JNIEnv::from_raw(env.get_raw()).unwrap() },
      unsafe { JClass::from_raw(class.as_raw()) },
    );
    (s.Java_net_macmv_rgen_rust_RustGenerator_init_1world)(env, class, seed as i64, world_dir);
  } else {
    panic!("Library not initialized");
  }

  0
}

static SYMBOLS: RwLock<Option<Symbols>> = RwLock::new(None);

fn symbols<R>(f: impl FnOnce(&Symbols) -> R) -> R {
  let s = SYMBOLS.read();
  f(s.as_ref().expect("Library not initialized"))
}

/// "Unloads" the implementation.
///
/// This intentionally does not `dlclose` anything. The old implementation's
/// worker threads are still running, and its thread-local destructors are
/// still registered, so unmapping its code would crash when those threads
/// exit. The old copy is leaked instead; `load` always opens a fresh copy
/// under a unique name, so the new one never aliases it.
fn unload(_s: &Symbols) {}

/// Returns the path of `librgen_jni_impl.so`, which lives next to this
/// library. This works both when extracted from the jar, and when loaded from
/// `java.library.path` during development.
fn impl_path() -> CString {
  unsafe {
    let mut info: Dl_info = std::mem::zeroed();
    if dladdr(impl_path as *const c_void, &mut info) == 0 {
      panic!("Failed to find the path of the rgen_jni library");
    }

    let this = Path::new(OsStr::from_bytes(CStr::from_ptr(info.dli_fname).to_bytes()));
    let dir = this.parent().unwrap_or(Path::new("."));
    CString::new(dir.join("librgen_jni_impl.so").as_os_str().as_bytes()).unwrap()
  }
}

/// Loads the implementation into the main namespace.
///
/// Do not use `dlmopen` with a new namespace here: that gives the
/// implementation its own copy of libc, which shares each thread's TLS with
/// the real libc but has its own pthread key table. Keys created by the
/// implementation then collide with keys owned by other libraries (like
/// libglvnd), and when a thread exits, their destructors get called with the
/// wrong values and segfault.
///
/// `dlopen` returns the already loaded library when given the same path, so
/// each load copies the library to a unique file first.
fn load() -> Symbols {
  static COUNTER: AtomicUsize = AtomicUsize::new(0);

  let src = impl_path();
  let src = Path::new(OsStr::from_bytes(src.to_bytes()));
  let dst = std::env::temp_dir().join(format!(
    "librgen_jni_impl.{}.{}.so",
    std::process::id(),
    COUNTER.fetch_add(1, Ordering::Relaxed),
  ));
  std::fs::copy(src, &dst).unwrap_or_else(|e| panic!("Failed to copy {src:?}: {e}"));
  let path = CString::new(dst.as_os_str().as_bytes()).unwrap();

  unsafe {
    let ptr = dlopen(path.as_ptr(), RTLD_NOW | RTLD_LOCAL);

    // The mapping stays valid after unlinking.
    let _ = std::fs::remove_file(&dst);

    if ptr.is_null() {
      let err = dlerror();
      let err = CStr::from_ptr(err).to_str().unwrap();

      panic!("Failed to load library: {err}");
    }

    Symbols::load(ptr)
  }
}

unsafe fn sym(ptr: *mut c_void, name: &CStr) -> *mut c_void {
  unsafe {
    let sym = dlsym(ptr, name.as_ptr());

    if sym.is_null() {
      let err = dlerror();
      let err = CStr::from_ptr(err).to_str().unwrap();

      panic!("Failed to load symbol: {err}");
    }

    sym
  }
}

fn check() -> Result<String, String> {
  let res = Command::new("cargo")
    .arg("check")
    .arg("-p")
    .arg("rgen-jni-impl")
    .arg("--features")
    .arg("dev")
    .current_dir(PROJECT_ROOT)
    .output()
    .unwrap();

  if res.status.success() {
    let stderr = String::from_utf8_lossy(&res.stderr);
    Ok(stderr.to_string())
  } else {
    let stderr = String::from_utf8_lossy(&res.stderr);
    Err(stderr.to_string())
  }
}

fn recompile() {
  Command::new("cargo")
    .arg("build")
    .arg("--release")
    .arg("-p")
    .arg("rgen-jni-impl")
    .arg("--features")
    .arg("dev")
    .current_dir(PROJECT_ROOT)
    .status()
    .unwrap();
}

fn print_warnings(env: &mut JNIEnv, m: &str) {
  let message = env.new_string(m).unwrap();

  env
    .call_static_method(
      "net/macmv/rgen/rust/RustGenerator",
      "print_warnings",
      "(Ljava/lang/String;)V",
      &[JValue::Object(&message.into())],
    )
    .unwrap();
}

fn print_errors(env: &mut JNIEnv, m: &str) {
  let message = env.new_string(m).unwrap();

  env
    .call_static_method(
      "net/macmv/rgen/rust/RustGenerator",
      "print_errors",
      "(Ljava/lang/String;)V",
      &[JValue::Object(&message.into())],
    )
    .unwrap();
}
