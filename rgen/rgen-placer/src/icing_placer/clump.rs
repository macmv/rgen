use std::ops::RangeInclusive;

use rgen_base::{BlockFilter, BlockState, ChunkPos, ChunkRelPos};

use crate::{BiomeCachedChunk, IcingPlacer, Random, Rng, chunk_placer::util::for_each_clump_point};

/// Clusters of a single plant.
pub struct Clumps {
  pub place_above: BlockFilter,
  pub place:       BlockState,

  pub radius:        RangeInclusive<u8>,
  pub attempts:      u32,
  pub avg_per_chunk: f64,
}

/// Clusters of plants that occupy two blocks.
pub struct DoubleClumps {
  pub place_above:   BlockFilter,
  pub lower:         BlockState,
  pub upper:         BlockState,
  pub radius:        RangeInclusive<u8>,
  pub attempts:      u32,
  pub avg_per_chunk: f64,
}

impl IcingPlacer for DoubleClumps {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    for_each_clump_point(
      rng.next(),
      chunk_pos,
      self.avg_per_chunk,
      &self.radius,
      self.attempts,
      |column, _| {
        for i in 0..chunk.chunk.surfaces(column).len() {
          let y = i32::from(chunk.chunk.surfaces(column)[i]);
          let ground = column.with_y(y);
          let lower = column.with_y(y + 1);
          let upper = column.with_y(y + 2);
          if upper.y() <= 255
            && chunk.is_active(ground)
            && self.place_above.contains(chunk.get(ground))
            && chunk.get(lower) == block![air]
            && chunk.get(upper) == block![air]
          {
            chunk.set(lower, self.lower);
            chunk.set(upper, self.upper);
          }
        }
      },
    );
  }
}

/// Clusters of short and tall grass.
pub struct GrassClumps {
  pub place_above:      BlockFilter,
  pub place_short:      BlockState,
  pub place_tall_lower: BlockState,
  pub place_tall_upper: BlockState,

  pub radius:        RangeInclusive<u8>,
  pub attempts:      u32,
  pub avg_per_chunk: f64,
}

impl GrassClumps {
  pub fn new() -> Self {
    GrassClumps {
      place_above:      block![grass].into(),
      place_short:      block![tallgrass[1]],     // Grass
      place_tall_lower: block![double_plant[2]],  // Tall grass lower
      place_tall_upper: block![double_plant[10]], // Tall grass upper

      radius:        4..=10,
      attempts:      60,
      avg_per_chunk: 3.0,
    }
  }
}

fn for_each_plant_surface(
  chunk: &mut BiomeCachedChunk,
  column: ChunkRelPos,
  filter: &BlockFilter,
  mut place: impl FnMut(&mut BiomeCachedChunk, ChunkRelPos),
) {
  for i in 0..chunk.chunk.surfaces(column).len() {
    let below = column.with_y(i32::from(chunk.chunk.surfaces(column)[i]));
    place(chunk, below);
  }

  if !matches!(filter, BlockFilter::All) && filter.contains(block![water].block) {
    // The cached terrain surface is the bed, so find the open water above it.
    let water = block![water[level = 0]];
    if let Some(y) = (0..255).rev().find(|&y| {
      chunk.get(column.with_y(y)) == water && chunk.get(column.with_y(y + 1)) == block![air]
    }) {
      place(chunk, column.with_y(y));
    }
  }

  // Tree and root logs are placed after the terrain surface cache is built.
  let covered = block![rgen:covered_jungle_log].block;
  if filter.contains(covered) {
    for y in 0..255 {
      let below = column.with_y(y);
      if chunk.get(below).block_kind() == covered
        && !chunk.chunk.surfaces(column).contains(&(y as u8))
      {
        place(chunk, below);
      }
    }
  }
}

impl IcingPlacer for Clumps {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    self.place_with(chunk, rng, chunk_pos, false, |_| self.place);
  }
}

impl Clumps {
  pub fn near_water(self) -> impl IcingPlacer { ShorelineClumps(self) }

  pub fn with_random_metadata(self) -> impl IcingPlacer { RandomMetadataClumps(self) }

  fn place_with(
    &self,
    chunk: &mut BiomeCachedChunk,
    rng: &mut Rng,
    chunk_pos: ChunkPos,
    near_water: bool,
    state: impl Fn(u64) -> BlockState,
  ) {
    for_each_clump_point(
      rng.next(),
      chunk_pos,
      self.avg_per_chunk,
      &self.radius,
      self.attempts,
      |column, seed| {
        for_each_plant_surface(chunk, column, &self.place_above, |chunk, below| {
          let pos = below.with_y(below.y() + 1);

          if pos.y() <= 255
            && chunk.is_active(below)
            && self.place_above.contains(chunk.get(below))
            && chunk.get(pos) == block![air]
            && (!near_water || super::glasswort::water_within_three_blocks(chunk, pos))
          {
            chunk.set(pos, state(seed));
          }
        });
      },
    );
  }
}

struct ShorelineClumps(Clumps);

impl IcingPlacer for ShorelineClumps {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    self.0.place_with(chunk, rng, chunk_pos, true, |_| self.0.place);
  }
}

pub struct MixedGrassClumps {
  pub grass:  GrassClumps,
  pub flower: BlockState,
}

impl IcingPlacer for MixedGrassClumps {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    self.grass.place_with_flower(chunk, rng, chunk_pos, Some(self.flower));
  }
}

struct RandomMetadataClumps(Clumps);

impl IcingPlacer for RandomMetadataClumps {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    self.0.place_with(chunk, rng, chunk_pos, false, |seed| {
      self.0.place.with_data(Rng::new(seed).range(0..16) as u8)
    });
  }
}

impl IcingPlacer for GrassClumps {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    self.place_with_flower(chunk, rng, chunk_pos, None);
  }
}

impl GrassClumps {
  fn place_with_flower(
    &self,
    chunk: &mut BiomeCachedChunk,
    rng: &mut Rng,
    chunk_pos: ChunkPos,
    flower: Option<BlockState>,
  ) {
    for_each_clump_point(
      rng.next(),
      chunk_pos,
      self.avg_per_chunk,
      &self.radius,
      self.attempts,
      |column, seed| {
        let mut rng = Rng::new(seed);

        for_each_plant_surface(chunk, column, &self.place_above, |chunk, below| {
          let pos = below.with_y(below.y() + 1);
          let above = below.with_y(below.y() + 2);

          if pos.y() <= 255
            && chunk.is_active(below)
            && self.place_above.contains(chunk.get(below))
            && chunk.get(pos) == block![air]
          {
            let height = *rng.choose(&[1, 1, 1, 1, 1, 1, 2]);

            if height == 1 {
              let short = flower.filter(|_| rng.range(0..3) == 0).unwrap_or(self.place_short);
              chunk.set(pos, short);
            } else if above.y() <= 255 && chunk.get(above) == block![air] {
              chunk.set(pos, self.place_tall_lower);
              chunk.set(above, self.place_tall_upper);
            }
          }
        });
      },
    );
  }
}

pub struct DriedGrassClumps {
  pub place_above:   BlockFilter,
  pub radius:        RangeInclusive<u8>,
  pub attempts:      u32,
  pub avg_per_chunk: f64,
}

impl IcingPlacer for DriedGrassClumps {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    self.place_colors(chunk, rng, chunk_pos, &[0, 1, 2], true);
  }
}

struct BrownYellowGrassClumps(DriedGrassClumps);

impl IcingPlacer for BrownYellowGrassClumps {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    self.0.place_colors(chunk, rng, chunk_pos, &[0, 2], true);
  }
}

struct BrownYellowShortGrassClumps(DriedGrassClumps);

impl IcingPlacer for BrownYellowShortGrassClumps {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    self.0.place_colors(chunk, rng, chunk_pos, &[0, 2], false);
  }
}

#[derive(Clone, Copy)]
pub enum DriedGrassColor {
  Brown,
  Green,
  Yellow,
}

struct ShortDriedGrassClumps {
  clumps: DriedGrassClumps,
  colors: Vec<usize>,
}

impl IcingPlacer for ShortDriedGrassClumps {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    self.clumps.place_colors(chunk, rng, chunk_pos, &self.colors, false);
  }
}

impl DriedGrassClumps {
  pub fn short_only(self, colors: &[DriedGrassColor]) -> impl IcingPlacer + use<> {
    assert!(!colors.is_empty());
    ShortDriedGrassClumps {
      clumps: self,
      colors: colors.iter().map(|&color| color as usize).collect(),
    }
  }

  /// Keep height and shape variation, but use only brown and yellow plants.
  pub fn without_green(self) -> impl IcingPlacer { BrownYellowGrassClumps(self) }

  /// Use only short brown and yellow plants.
  pub fn brown_yellow_short_only(self) -> impl IcingPlacer { BrownYellowShortGrassClumps(self) }

  fn place_colors(
    &self,
    chunk: &mut BiomeCachedChunk,
    rng: &mut Rng,
    chunk_pos: ChunkPos,
    colors: &[usize],
    allow_tall: bool,
  ) {
    let short = [
      [
        block![rgen:dried_grass[variant = "brown_1"]],
        block![rgen:dried_grass[variant = "brown_2"]],
        block![rgen:dried_grass[variant = "brown_3"]],
      ],
      [
        block![rgen:dried_grass[variant = "green_1"]],
        block![rgen:dried_grass[variant = "green_2"]],
        block![rgen:dried_grass[variant = "green_3"]],
      ],
      [
        block![rgen:dried_grass[variant = "yellow_1"]],
        block![rgen:dried_grass[variant = "yellow_2"]],
        block![rgen:dried_grass[variant = "yellow_3"]],
      ],
    ];
    let tall_lower = [
      [
        block![rgen:double_tall_dried_grass[half = "lower", variant = "brown_1"]],
        block![rgen:double_tall_dried_grass[half = "lower", variant = "brown_2"]],
      ],
      [
        block![rgen:double_tall_dried_grass[half = "lower", variant = "green_1"]],
        block![rgen:double_tall_dried_grass[half = "lower", variant = "green_2"]],
      ],
      [
        block![rgen:double_tall_dried_grass[half = "lower", variant = "yellow_1"]],
        block![rgen:double_tall_dried_grass[half = "lower", variant = "yellow_2"]],
      ],
    ];
    let tall_upper = [
      [
        block![rgen:double_tall_dried_grass[half = "upper", variant = "brown_1"]],
        block![rgen:double_tall_dried_grass[half = "upper", variant = "brown_2"]],
      ],
      [
        block![rgen:double_tall_dried_grass[half = "upper", variant = "green_1"]],
        block![rgen:double_tall_dried_grass[half = "upper", variant = "green_2"]],
      ],
      [
        block![rgen:double_tall_dried_grass[half = "upper", variant = "yellow_1"]],
        block![rgen:double_tall_dried_grass[half = "upper", variant = "yellow_2"]],
      ],
    ];

    for_each_clump_point(
      rng.next(),
      chunk_pos,
      self.avg_per_chunk,
      &self.radius,
      self.attempts,
      |column, seed| {
        let mut rng = Rng::new(seed);
        for i in 0..chunk.chunk.surfaces(column).len() {
          let below = column.with_y(chunk.chunk.surfaces(column)[i] as i32);
          let pos = below.with_y(below.y() + 1);
          if pos.y() > 255
            || !chunk.is_active(below)
            || !self.place_above.contains(chunk.get(below))
            || chunk.get(pos) != block![air]
          {
            continue;
          }
          let color = *rng.choose(colors);
          if !allow_tall || rng.range(0..2) == 0 {
            let variant = rng.range(0..3) as usize;
            chunk.set(pos, short[color][variant]);
          } else {
            let above = pos.with_y(pos.y() + 1);
            if above.y() > 255 || chunk.get(above) != block![air] {
              continue;
            }
            let variant = rng.range(0..2) as usize;
            chunk.set(pos, tall_lower[color][variant]);
            chunk.set(above, tall_upper[color][variant]);
          }
        }
      },
    );
  }
}

/// Decorate grassy pockets on an otherwise sandy beach.
pub struct BeachGrassAndFerns;

impl IcingPlacer for BeachGrassAndFerns {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    let mut rng = crate::chunk_placer::util::chunk_rng(rng, chunk_pos);
    for x in 0..16 {
      for z in 0..16 {
        let column = rgen_base::ChunkRelPos::new(x, 0, z);
        let Some(&height) = chunk.chunk.surfaces(column).first() else { continue };
        let ground = column.with_y(i32::from(height));
        let plant = column.with_y(i32::from(height) + 1);
        if height < 255
          && chunk.is_active(ground)
          && chunk.get(ground) == block![grass]
          && chunk.get(plant) == block![air]
        {
          match rng.range(0..3) {
            0 => chunk.set(plant, block![tallgrass[type = "tall_grass"]]),
            1 => chunk.set(plant, block![tallgrass[type = "fern"]]),
            _ => {}
          }
        }
      }
    }
  }
}

pub struct ElephantGrassClumps {
  pub place_above: BlockFilter,
  pub radius: RangeInclusive<u8>,
  pub attempts: u32,
  pub avg_per_chunk: f64,
}

impl IcingPlacer for ElephantGrassClumps {
  fn place(&self, chunk: &mut BiomeCachedChunk, rng: &mut Rng, chunk_pos: ChunkPos) {
    for_each_clump_point(
      rng.next(), chunk_pos, self.avg_per_chunk, &self.radius, self.attempts,
      |column, seed| {
        let variant_b = Rng::new(seed).range(0..2) == 1;
        for i in 0..chunk.chunk.surfaces(column).len() {
          let y = i32::from(chunk.chunk.surfaces(column)[i]);
          let ground = column.with_y(y);
          if y + 3 > 255 || !chunk.is_active(ground) || !self.place_above.contains(chunk.get(ground))
            || (1..=3).any(|offset| chunk.get(column.with_y(y + offset)) != block![air])
          {
            continue;
          }
          for section in 0..3 {
            let mut grass = block![rgen:elephant_grass[section = 0, variant_b = false]];
            grass.set_prop("section", section);
            grass.set_prop("variant_b", variant_b);
            chunk.set(column.with_y(y + section + 1), grass);
          }
        }
      },
    );
  }
}
