//! Project climate definitions. All generator instances in a process use the same snapshot.
use std::{
  collections::{HashMap, HashSet},
  path::PathBuf,
  sync::LazyLock,
};

use serde::Deserialize;

use crate::{
  biome::BiomeFn,
  catalog_builder,
  table::{ClimateType, GeographicType},
};

pub(crate) type Builder = (&'static str, BiomeFn);

#[derive(Deserialize)]
pub(crate) struct Member {
  pub name: String,
  pub percentage: u32,
}

#[derive(Deserialize)]
pub(crate) struct Climate {
  pub key: String,
  pub name: String,
  pub color: Option<String>,
  pub ecoregions: Vec<Member>,
  #[serde(default)]
  pub geography_biomes: HashMap<String, String>,
}

#[derive(Deserialize)]
struct Region {
  name: String,
  #[serde(default)]
  geography_biomes: HashMap<String, String>,
}

#[derive(Deserialize)]
struct Table {
  rows: String,
  columns: String,
  raw_climate_table: Vec<Vec<String>>,
  magnus_formula: String,
  magnus_curve_value: serde_json::Value,
  default_curve_value: f64,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Section {
  ClimateTable(Table),
  Climates {
    climates: Vec<Climate>,
  },
  Ecoregions {
    ecoregions: Vec<Region>,
  },
  #[serde(other)]
  Other,
}

pub(crate) struct ClimateData {
  pub climates: Vec<Climate>,
  pub regions: HashMap<String, HashMap<GeographicType, Builder>>,
  pub overrides: Vec<HashMap<GeographicType, Builder>>,
  // The length of each column is its inclusive Magnus ceiling plus one.
  columns: Vec<Vec<ClimateType>>,
  height: usize,
}

pub(crate) static DATA: LazyLock<ClimateData> = LazyLock::new(|| {
  let explicit = std::env::var_os("RGEN_CLIMATES_PATH").map(PathBuf::from);
  let path = explicit.or_else(|| {
    let cwd = std::env::current_dir().ok()?;
    let local = cwd.join("climates.json");
    if local.is_file() {
      return Some(local);
    }
    cwd.ancestors().map(|dir| dir.join("rgen/climates.json")).find(|path| path.is_file())
  });
  if let Some(path) = path {
    let text = std::fs::read_to_string(&path)
      .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    ClimateData::parse(&text).unwrap_or_else(|e| panic!("invalid {}: {e}", path.display()))
  } else {
    ClimateData::parse(include_str!("../../climates.json")).expect("invalid packaged climates.json")
  }
});

fn assignments(
  owner: &str,
  source: &HashMap<String, String>,
) -> Result<HashMap<GeographicType, Builder>, String> {
  source
    .iter()
    .map(|(geo, id)| {
      let geo = GeographicType::from_name(geo)
        .ok_or_else(|| format!("{owner}: unknown geography {geo}"))?;
      let builder =
        catalog_builder(id).ok_or_else(|| format!("{owner}: unknown biome builder {id}"))?;
      Ok((geo, builder))
    })
    .collect()
}

// Read the coefficients of the editor's rounded power curve without executing JSON text.
fn curve(table: &Table) -> Result<(f64, f64, f64, f64), String> {
  let formula: String = table.magnus_formula.split_whitespace().collect();
  let coefficients = formula
    .split_once("humidity<=round(")
    .and_then(|(_, s)| s.split_once(")^k)"))
    .and_then(|(s, _)| s.split_once("+"))
    .and_then(|(base, s)| {
      s.split_once("*(temperature/").map(|(span, divisor)| (base, span, divisor))
    })
    .ok_or(
      "unsupported magnus_formula: expected round(base + span * (temperature / divisor) ^ k)",
    )?;
  let number = |s: &str| s.parse::<f64>().map_err(|_| format!("invalid Magnus coefficient {s}"));
  let (base, span, divisor) =
    (number(coefficients.0)?, number(coefficients.1)?, number(coefficients.2)?);
  let k = match &table.magnus_curve_value {
    serde_json::Value::Null => table.default_curve_value,
    serde_json::Value::String(s) if s.is_empty() => table.default_curve_value,
    value => value.as_f64().ok_or("invalid magnus_curve_value")?,
  };
  if ![base, span, divisor, k].iter().all(|v| v.is_finite()) || divisor <= 0.0 || k <= 0.0 {
    return Err("invalid Magnus coefficients or exponent".into());
  }
  Ok((base, span, divisor, k))
}

impl ClimateData {
  pub fn parse(text: &str) -> Result<Self, String> {
    let mut table = None;
    let mut climates = None;
    let mut region_list = None;
    for section in serde_json::from_str::<Vec<Section>>(text).map_err(|e| e.to_string())? {
      match section {
        Section::ClimateTable(t) => table = Some(t),
        Section::Climates { climates: c } => climates = Some(c),
        Section::Ecoregions { ecoregions } => region_list = Some(ecoregions),
        Section::Other => {}
      }
    }
    let table = table.ok_or("missing climate_table")?;
    let climates = climates.ok_or("missing climates")?;
    let mut regions = HashMap::new();
    for region in region_list.ok_or("missing ecoregions")? {
      let map = assignments(&region.name, &region.geography_biomes)?;
      if regions.insert(region.name.clone(), map).is_some() {
        return Err(format!("duplicate ecoregion {}", region.name));
      }
    }
    let mut keys = HashMap::new();
    let mut overrides = Vec::new();
    for (index, c) in climates.iter().enumerate() {
      if c.key.is_empty() || keys.insert(c.key.as_str(), ClimateType(index)).is_some() {
        return Err(format!("empty or duplicate climate key {:?}", c.key));
      }
      if let Some(color) = &c.color {
        if color.len() != 7
          || !color.starts_with('#')
          || u32::from_str_radix(&color[1..], 16).is_err()
        {
          return Err(format!("{}: invalid color {color}", c.name));
        }
      }
      let mut seen = HashSet::new();
      for m in &c.ecoregions {
        if !regions.contains_key(&m.name) || !seen.insert(&m.name) {
          return Err(format!("{}: missing or duplicate ecoregion {}", c.name, m.name));
        }
        if m.percentage > 0 && !regions[&m.name].contains_key(&GeographicType::Standard) {
          return Err(format!("{}: weighted ecoregion {} needs a standard biome", c.name, m.name));
        }
      }
      if c.ecoregions.iter().map(|m| u64::from(m.percentage)).sum::<u64>() != 100 {
        return Err(format!("{}: ecoregion percentages must total 100", c.name));
      }
      let water = assignments(&c.name, &c.geography_biomes)?;
      if water.keys().any(|g| !matches!(g, GeographicType::Ocean | GeographicType::MushroomIsland))
      {
        return Err(format!("{}: assign land geographies to the individual ecoregions", c.name));
      }
      overrides.push(water);
    }
    let raw = &table.raw_climate_table;
    let width = raw.first().map_or(0, Vec::len);
    if table.rows != "humidity"
      || table.columns != "temperature"
      || width == 0
      || raw.iter().any(|r| r.len() != width)
    {
      return Err("expected a rectangular humidity-by-temperature table".into());
    }
    let (base, span, divisor, k) = curve(&table)?;
    let mut columns = Vec::new();
    for x in 0..width {
      let ceiling = (base + span * (x as f64 / divisor).powf(k)).round();
      let mut column = Vec::new();
      for (y, row) in raw.iter().enumerate() {
        let key = row[x].as_str();
        if key.is_empty() || key == "X" {
          continue;
        }
        let climate =
          *keys.get(key).ok_or_else(|| format!("unknown climate {key} at ({x}, {y})"))?;
        if y as f64 <= ceiling {
          column.push((y, climate));
        }
      }
      if column.is_empty() {
        return Err(format!("temperature column {x} has no selectable cells"));
      }
      // A different curve exponent or a partially painted table can expose empty cells.
      // Assign those to the nearest painted humidity in the same temperature column.
      let top = (ceiling as usize).min(raw.len() - 1);
      let cells =
        (0..=top).map(|y| column.iter().min_by_key(|(r, _)| r.abs_diff(y)).unwrap().1).collect();
      columns.push(cells);
    }
    Ok(Self { climates, regions, overrides, columns, height: raw.len() })
  }

  /// Stretch the entire humidity noise interval across the usable cells for this temperature.
  pub fn sample(&self, t: f64, h: f64, rounded: bool) -> (ClimateType, f64) {
    fn neighbors(pos: f64, count: usize) -> [(usize, f64); 2] {
      let edge = pos.round() as usize;
      let w = (0.5 + (pos - edge as f64) / 0.8).clamp(0.0, 1.0);
      let w = w * w * (3.0 - 2.0 * w);
      [(edge.saturating_sub(1), 1.0 - w), (edge.min(count - 1), w)]
    }
    let x = t.clamp(0.0, 1.0) * self.columns.len() as f64;
    let column = &self.columns[(x as usize).min(self.columns.len() - 1)];
    let h = h.clamp(0.0, 1.0);
    let y = h * (column.len() - 1) as f64;
    let mut winner = column[y.round() as usize];
    let humidity = y / self.height.saturating_sub(1).max(1) as f64;
    if rounded {
      let mut cells = [(winner, 0.0); 4];
      for (i, (col, wx)) in neighbors(x, self.columns.len()).into_iter().enumerate() {
        let c = &self.columns[col];
        for (j, (r, wy)) in
          neighbors(0.5 + h * (c.len() - 1) as f64, c.len()).into_iter().enumerate()
        {
          cells[2 * i + j] = (c[r], wx * wy);
        }
      }
      let score = |id| cells.iter().filter(|(c, _)| *c == id).map(|(_, w)| w).sum::<f64>();
      let mut best = score(winner);
      for (id, w) in cells {
        if id != winner && w > 0.0 && score(id) > best {
          winner = id;
          best = score(id);
        }
      }
    }
    (winner, humidity)
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  const PROJECT: &str = include_str!("../../climates.json");

  #[test]
  fn project_cells_and_temperature_dependent_humidity_endpoints() {
    let data = ClimateData::parse(PROJECT).unwrap();
    let sections: Vec<Section> = serde_json::from_str(PROJECT).unwrap();
    let table = sections
      .into_iter()
      .find_map(|s| match s {
        Section::ClimateTable(t) => Some(t),
        _ => None,
      })
      .unwrap();
    let (base, span, divisor, k) = curve(&table).unwrap();
    for (x, column) in data.columns.iter().enumerate() {
      let t = (x as f64 + 0.5) / data.columns.len() as f64;
      let ceiling = (base + span * (x as f64 / divisor).powf(k)).round() as usize;
      assert_eq!(column.len(), ceiling + 1);
      for (y, row) in table.raw_climate_table.iter().enumerate().take(ceiling + 1) {
        if row[x].is_empty() || row[x] == "X" {
          continue;
        }
        let h = y as f64 / ceiling.max(1) as f64;
        for rounded in [false, true] {
          let (climate, humidity) = data.sample(t, h, rounded);
          assert_eq!(data.climates[climate.0].key, row[x]);
          assert!((humidity - y as f64 / (data.height - 1) as f64).abs() < 1e-12);
        }
      }
    }
    assert_eq!(data.sample(0.0, 1.0, false).1, 2.0 / 15.0);
    assert_eq!(data.sample(1.0, 1.0, false).1, 1.0);
  }

  #[test]
  fn edited_curve_and_raw_table_drive_sampling() {
    let mut document: serde_json::Value = serde_json::from_str(PROJECT).unwrap();
    document[0]["default_curve_value"] = 0.5.into();
    document[0]["magnus_curve_value"] = serde_json::Value::Null;
    document[0]["raw_climate_table"][0][0] = "J".into();
    let data = ClimateData::parse(&document.to_string()).unwrap();
    let (cold_dry, _) = data.sample(0.0, 0.0, true);
    assert_eq!(data.climates[cold_dry.0].key, "J");
    let (_, humid) = data.sample(4.5 / 16.0, 1.0, false);
    assert_eq!(humid, 9.0 / 15.0);
    document[0]["magnus_curve_value"] = 2.0.into();
    let data = ClimateData::parse(&document.to_string()).unwrap();
    assert_eq!(data.sample(4.5 / 16.0, 1.0, false).1, 3.0 / 15.0);
  }

  #[test]
  fn invalid_builder_is_reported_with_its_ecoregion() {
    let project =
      PROJECT.replace("\"standard\": \"glacier_error\"", "\"standard\": \"missing_builder\"");
    let error = ClimateData::parse(&project).err().expect("unknown builder must fail");
    assert!(error.contains("Glacier") && error.contains("missing_builder"));
  }
}
