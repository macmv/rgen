// The local editor loads this same catalog as a classic script, including under file://.
use std::{collections::{BTreeMap, HashSet}, env, fs, path::Path};

fn main() {
  println!("cargo:rerun-if-changed=biome-names.js");
  let source = include_str!("biome-names.js").trim();
  let data = source.strip_prefix("const biomeNames = ").unwrap().strip_suffix(';').unwrap();
  let catalog: BTreeMap<String, Vec<String>> = serde_json::from_str(data).unwrap();
  let mut code = String::from("/// Resolve a qualified ID or Rust builder name to its ID and display name.\npub fn biome_identity(id: &str) -> (&str, &str) { match id {\n");
  let mut keys = HashSet::new();
  for (display, ids) in catalog {
    for id in ids {
      assert!(keys.insert(id.clone()), "duplicate biome ID: {id}");
      let mut pattern = format!("{id:?}");
      if let Some((base, qualifier)) = id.split_once('(') {
        let builder = format!("{base}_{}", qualifier.strip_suffix(')').unwrap());
        assert!(keys.insert(builder.clone()), "duplicate biome builder: {builder}");
        pattern.push_str(&format!(" | {builder:?}"));
      }
      code.push_str(&format!("{pattern} => ({id:?}, {display:?}),\n"));
    }
  }
  code.push_str("other => (other, other),\n} }\n");
  fs::write(Path::new(&env::var_os("OUT_DIR").unwrap()).join("biome_identity.rs"), code).unwrap();
}
