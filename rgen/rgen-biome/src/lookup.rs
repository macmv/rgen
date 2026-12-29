use std::{cell::RefCell, num::NonZero};

use lru::LruCache;
use rgen_base::{Biome, Pos};
use rgen_placer::noise::NoiseGenerator;

use crate::{
  WorldBiomes,
  builder::BiomeBuilder,
  columns::ColumnBiome,
  feature,
  table::{ClimateType, GeographicType},
  terrain::{is_canyon, is_delta, is_river, watershed_coast},
};

#[derive(Debug)]
pub enum ContinentalnessCategory {
  MushroomIsland,
  Sea,
  Coast,
  NearInland,
  MidInland,
  FarInland,
}

#[derive(Debug)]
pub enum PeaksValleysCategory {
  Valley,
  LowSlice,
  MidSlice,
  HighSlice,
  Peak,
}

// This is a key to lookup any biome quickly. This key is generated from all the
// noise maps and composition tables.
#[derive(Clone, Copy)]
pub(crate) struct BiomeKey {
  pub(crate) geographic: GeographicType,
  climate:               ClimateType,
  variance:              u32,
}

impl WorldBiomes {
  pub fn choose_biome(&self, pos: Pos) -> &BiomeBuilder {
    // Check for Y + 1 to avoid caves showing up on the surface.
    if self.height_info(pos + Pos::new(0, 1, 0)).underground() {
      self.choose_cave_biome(pos)
    } else {
      self.choose_surface_biome(pos)
    }
  }

  pub fn choose_cave_biome(&self, _pos: Pos) -> &BiomeBuilder {
    // FIXME: This needs rewriting.
    /*
    let biomes = &self.old_table[(temperature * self.old_table.len() as f64) as usize]   [(humidity * self.old_table[0].len() as f64) as usize];
    */
    &self.composition_lookup.blank[0]
  }

  pub fn geographic_type(&self, pos: Pos) -> GeographicType {
    self.geographic_type_from(pos, || self.watershed_column(pos).1)
  }

  /// `geographic_type`, for callers that may already have the geography from
  /// `watershed_column`. It is only asked for with flat terrain.
  pub(crate) fn geographic_type_from(
    &self,
    pos: Pos,
    watershed: impl FnOnce() -> Option<GeographicType>,
  ) -> GeographicType {
    #[cfg(feature = "dev")]
    if let Some(ty) = self.dev_settings.geographic_type_override {
      return ty;
    }

    if let Some(geographic) = feature::geographic_override() {
      return geographic;
    }

    if feature::flat_terrain() {
      return watershed().unwrap_or_else(|| self.inland_hilliness(pos));
    }

    let noise = self.terrain.sample(pos.x as f64, pos.z as f64);
    if is_delta(noise) {
      return GeographicType::Delta;
    }

    if is_canyon(noise) {
      return GeographicType::Canyon;
    }

    // Include the dry bank around the water channel in the river region.
    if is_river(noise) {
      return GeographicType::River;
    }

    if let Some(coast) = watershed_coast(noise) {
      return coast;
    }

    use ContinentalnessCategory::*;

    // Legacy coastal selection; ordinary inland terrain uses local hilliness.
    match self.continentalness_category(pos) {
      MushroomIsland | Sea => return GeographicType::Ocean,
      Coast => return GeographicType::Beach,
      _ => {}
    }

    self.inland_hilliness(pos)
  }

  fn forced_climate(&self) -> Option<ClimateType> {
    #[cfg(feature = "dev")]
    if let Some(ty) = self.dev_settings.climate_type_override {
      return Some(ty);
    }
    feature::climate_override()
  }

  pub fn climate_type(&self, pos: Pos) -> ClimateType {
    self.forced_climate().unwrap_or_else(|| self.sample_climate(pos, feature::working_climate_mix()))
  }

  fn sample_climate(&self, pos: Pos, working_mix: bool) -> ClimateType {
    self.climate_fields(pos, working_mix).0
  }

  /// Climate and its underlying temperature (X) and humidity (Y) for map displays.
  pub fn climate_inputs(&self, pos: Pos) -> (ClimateType, f64, f64) {
    let (climate, temperature, humidity) = self.climate_fields(pos, feature::working_climate_mix());
    (self.forced_climate().unwrap_or(climate), temperature, humidity)
  }

  fn climate_fields(&self, pos: Pos, working_mix: bool) -> (ClimateType, f64, f64) {
    let (t, h) = if working_mix {
      self.test_climate.sample(pos.x, pos.z)
    } else {
      (self.temperature(pos), self.humidity(pos))
    };
    let (climate, humidity) = crate::climate_data::DATA.sample(t, h, working_mix);
    (climate, t, humidity)
  }

  pub fn choose_surface_biome(&self, pos: Pos) -> &BiomeBuilder {
    let key = self.choose_surface_biome_cached(pos);
    self.choose_surface_biome_from_key(key)
  }

  /// Keep the generation biome and offer its own ecoregion's mountain biome for
  /// snow.
  pub fn surface_biome_ids(&self, pos: Pos) -> (Biome, Option<Biome>) {
    let key = self.choose_surface_biome_cached(pos);
    self.column_biome_ids(self.column_biome(pos, key))
  }

  pub(crate) fn column_biome_ids(&self, column: ColumnBiome) -> (Biome, Option<Biome>) {
    let key = column.key;
    let current = self.choose_surface_biome_from_key(key).id;
    let mountain = if column.inland {
      let id = self
        .choose_surface_biome_from_key(BiomeKey { geographic: GeographicType::Mountains, ..key })
        .id;
      (id != current && id != Biome::Void).then_some(id)
    } else {
      None
    };
    (current, mountain)
  }

  /// The JSON ecoregion name, independent of which biome its geography uses.
  pub fn ecoregion_at(&self, pos: Pos) -> Option<&'static str> {
    let key = self.choose_surface_biome_cached(pos);
    if !enabled!(Biomes)
      || feature::BIOME_OVERRIDE
      || self.composition_lookup.override_for(key.geographic).is_some()
      || matches!(key.geographic, GeographicType::Ocean | GeographicType::MushroomIsland)
    {
      return None;
    }
    let rows = self.ecoregion_rows(key.climate);
    if rows.is_empty() { return None; }
    self.ecoregion_name(key.climate, weighted_index(rows, key.variance))
  }

  pub(crate) fn choose_surface_biome_from_key(&self, key: BiomeKey) -> &BiomeBuilder {
    if !enabled!(Biomes) {
      return &self.composition_lookup.blank[0];
    }

    if let Some(biome) = self.composition_lookup.override_for(key.geographic) {
      return biome;
    }

    let biomes = if crate::feature::BIOME_OVERRIDE {
      &self.composition_lookup.blank
    } else {
      self.composition_lookup.choose(key.geographic, key.climate)
    };

    weighted_biome(biomes, key.variance)
  }

  fn choose_surface_biome_cached(&self, pos: Pos) -> BiomeKey {
    // Inspector splines and density toggles can change without a new seed.
    if cfg!(feature = "inspector") {
      return self.choose_surface_biome_uncached(pos);
    }
    #[cfg(feature = "dev")]
    type CacheKey = (u64, i32, i32, crate::DevSettings);
    #[cfg(not(feature = "dev"))]
    type CacheKey = (u64, i32, i32);

    thread_local! {
      static CACHE: RefCell<LruCache<CacheKey, BiomeKey>> = RefCell::new(LruCache::new(NonZero::new(256).unwrap()));
    }

    CACHE.with(|cache| {
      let mut cache = cache.borrow_mut();
      // Worlds with the same seed may have different saved overrides.
      #[cfg(feature = "dev")]
      let key = (self.seed, pos.x, pos.z, self.dev_settings);
      #[cfg(not(feature = "dev"))]
      let key = (self.seed, pos.x, pos.z);

      if let Some(biome) = cache.get(&key) {
        return *biome;
      }

      let biome = self.choose_surface_biome_uncached(pos);
      cache.put(key, biome);
      biome
    })
  }

  fn choose_surface_biome_uncached(&self, pos: Pos) -> BiomeKey {
    profile_function!();

    self.biome_key(pos, self.geographic_type(pos))
  }

  pub(crate) fn biome_key(&self, pos: Pos, geographic: GeographicType) -> BiomeKey {
    let owner = self.variance_map.owner_at(pos.x, pos.z);
    let climate = if matches!(geographic, GeographicType::Ocean | GeographicType::MushroomIsland) {
      self.climate_type(pos)
    } else {
      self.forced_climate().unwrap_or_else(|| self.region_climate(pos, owner))
    };
    BiomeKey { geographic, climate, variance: self.variance_map.roll(owner) }
  }

  /// Weighted ecoregion rows in project JSON order.
  pub fn ecoregion_rows(&self, climate: ClimateType) -> &[BiomeBuilder] {
    self.composition_lookup.lookup.get(&(GeographicType::Standard, climate))
      .map_or(&[], Vec::as_slice)
  }

  pub fn ecoregion_name(&self, climate: ClimateType, row: usize) -> Option<&'static str> {
    self.composition_lookup.region_names.get(&climate)?.get(row).copied()
  }

  /// Climate and weighted row of the ecoregion cell under a map sample.
  pub fn ecoregion_row_at(&self, pos: Pos) -> (ClimateType, usize) {
    let owner = self.variance_map.owner_at(pos.x, pos.z);
    let climate = self.forced_climate().unwrap_or_else(|| self.region_climate(pos, owner));
    let rows = self.ecoregion_rows(climate);
    let row = if rows.is_empty() { 0 } else { weighted_index(rows, self.variance_map.roll(owner)) };
    (climate, row)
  }

  /// Winning climate of the biome-roll region at this world column.
  pub fn region_climate_at(&self, pos: Pos) -> ClimateType {
    self.forced_climate().unwrap_or_else(|| self.region_climate(pos, self.variance_map.owner_at(pos.x, pos.z)))
  }

  fn region_climate(&self, pos: Pos, owner: u16) -> ClimateType {
    // The region shapes repeat, while the climate fields use absolute world coordinates.
    let origin = self.variance_map.region_origin(owner, pos.x, pos.z);
    let working_mix = feature::working_climate_mix();
    type Key = (u64, (i32, i32), bool);
    thread_local! {
      static WINNERS: RefCell<LruCache<Key, ClimateType>> =
        RefCell::new(LruCache::new(NonZero::new(4096).unwrap()));
    }
    WINNERS.with_borrow_mut(|cache| *cache.get_or_insert((self.seed, origin, working_mix), || {
      let mut votes = Vec::<(ClimateType, u32)>::new();
      self.variance_map.visit_blocks(owner, origin, |x, z| {
        let climate = self.sample_climate(Pos::new(x, 0, z), working_mix);
        if let Some((_, count)) = votes.iter_mut().find(|(c, _)| *c == climate) {
          *count += 1;
        } else {
          votes.push((climate, 1));
        }
      });
      votes.into_iter().max_by_key(|&(c, n)| (n, std::cmp::Reverse(c))).unwrap().0
    }))
  }

  pub fn continentalness_category(&self, pos: Pos) -> ContinentalnessCategory {
    let continentalness = self.sample_continentalness(pos);

    match continentalness {
      x if x < 0.02 => ContinentalnessCategory::MushroomIsland,
      x if x < 0.32 => ContinentalnessCategory::Sea,
      x if x < 0.37 => ContinentalnessCategory::Coast,
      x if x < 0.60 => ContinentalnessCategory::NearInland,
      x if x < 0.80 => ContinentalnessCategory::MidInland,
      _ => ContinentalnessCategory::FarInland,
    }
  }

  pub fn peaks_valleys_category(&self, pos: Pos) -> PeaksValleysCategory {
    let continentalness = self.sample_continentalness(pos);
    let peaks_valleys = self.sample_peaks_valleys(pos);

    let v = if peaks_valleys > 0.5 { 1.0 - peaks_valleys } else { peaks_valleys };

    // This is a bit odd, but its required for rivers. We need to modify the
    // border of the valley edge given the continentalness, so that river
    // edges line up correctly.
    //
    // Also these numbers are really fine-tuned. Change at your own risk.
    let river_edge = 0.445 + (continentalness - 0.3) * 0.2;

    match v {
      x if x < 0.2 => PeaksValleysCategory::Peak,
      x if x < 0.3 => PeaksValleysCategory::HighSlice,
      x if x < 0.4 => PeaksValleysCategory::MidSlice,
      x if x < river_edge => PeaksValleysCategory::LowSlice,
      _ => PeaksValleysCategory::Valley,
    }
  }

  pub fn erosion_category(&self, pos: Pos) -> u8 {
    let erosion = self.sample_erosion(pos);

    match erosion {
      x if x < 0.20 => 0,
      x if x < 0.33 => 1,
      x if x < 0.40 => 2,
      x if x < 0.50 => 3,
      x if x < 0.60 => 4,
      x if x < 0.80 => 5,
      _ => 6,
    }
  }

  fn temperature(&self, pos: Pos) -> f64 {
    self.temperature_map.generate(pos.x as f64, pos.z as f64) * 0.5 + 0.5
  }

  fn humidity(&self, pos: Pos) -> f64 {
    self.humidity_map.generate(pos.x as f64, pos.z as f64) * 0.5 + 0.5
  }

  /// Ownership cell used by the ecoregion noise map.
  pub fn ecoregion_cell(&self, pos: Pos) -> u16 { self.variance_map.owner_at(pos.x, pos.z) }

  /// Stable weighted-selection roll shared by all columns in this region.
  pub fn biome_region_roll(&self, pos: Pos) -> u32 { self.variance_map.roll(self.ecoregion_cell(pos)) }
}

fn weighted_biome(biomes: &[BiomeBuilder], roll: u32) -> &BiomeBuilder {
  &biomes[weighted_index(biomes, roll)]
}

fn weighted_index(biomes: &[BiomeBuilder], roll: u32) -> usize {
  let total = biomes.iter().map(|b| b.rarity).sum::<u32>();
  let mut variance = roll % total;
  for (index, biome) in biomes.iter().enumerate() {
    variance = match variance.checked_sub(biome.rarity) {
      Some(v) => v,
      None => return index,
    };
  }
  0
}
