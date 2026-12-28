// The local editor loads this same catalog as a classic script, including under file://.
use std::{collections::{BTreeMap, HashSet}, env, fs, path::Path};

fn main() {
  println!("cargo:rerun-if-changed=biome-names.js");
  let source = include_str!("biome-names.js").trim();
  let (data, aliases) = source.strip_prefix("const biomeNames = ").unwrap()
    .split_once(";\n\nconst retiredBiomeIds = ").unwrap();
  let mut retired: BTreeMap<String, Vec<String>> =
    serde_json::from_str(aliases.strip_suffix(';').unwrap()).unwrap();
  let catalog: BTreeMap<String, Vec<String>> = serde_json::from_str(data).unwrap();
  let mut code = String::from("/// Resolve a qualified ID or legacy builder name to its ID and display name.\npub fn biome_identity(id: &str) -> (&str, &str) { match id {\n");
  let mut keys = HashSet::new();
  for (display, ids) in catalog {
    for id in ids {
      assert!(keys.insert(id.clone()), "duplicate biome ID: {id}");
      let mut pattern = format!("{id:?}");
      let old_ids = retired.remove(&id).unwrap_or_default();
      for old in &old_ids {
        assert!(keys.insert(old.clone()), "duplicate retired ID: {old}");
        pattern.push_str(&format!(" | {old:?}"));
      }
      for spelling in std::iter::once(&id).chain(&old_ids) {
        if let Some((base, qualifier)) = spelling.split_once('(') {
          let legacy = format!("{base}_{}", qualifier.strip_suffix(')').unwrap());
          assert!(keys.insert(legacy.clone()), "duplicate biome alias: {legacy}");
          pattern.push_str(&format!(" | {legacy:?}"));
        }
      }
      code.push_str(&format!("{pattern} => ({id:?}, {display:?}),\n"));
    }
  }
  assert!(retired.is_empty(), "retired IDs must point to a current biome");
  code.push_str("other => (other, other),\n} }\n");
  fs::write(Path::new(&env::var_os("OUT_DIR").unwrap()).join("biome_identity.rs"), code).unwrap();
}
