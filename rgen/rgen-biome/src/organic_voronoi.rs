use rgen_placer::{Random, Rng};

const TILE_BLOCKS: i32 = 4;
const BORDER_BEND: i32 = 3;
// One ecoregion seed per 256-by-256-block square on the 4-block growth grid.
const SEED_SPACING: usize = 64;
const SIDE: usize = 2048; // The ownership map repeats every 8192 world blocks.
const UNCLAIMED: u16 = u16::MAX;

/// World-seeded regions grown on a wrapping grid. The wrap keeps growth
/// continuous across the edges of the repeating sample.
pub(crate) struct OrganicVoronoi {
  seed:   u64,
  owners: Vec<u16>,
  rolls:  Vec<u32>,
  // Inclusive tile bounds relative to each region's unwrapped seed cell.
  bounds: Vec<[i32; 4]>,
}

impl OrganicVoronoi {
  pub(crate) fn new(seed: u64) -> Self {
    let mut growth = Rng::new(seed);
    let mut rolls = Rng::new(seed ^ 0xB108_EA73_05C9_246D);
    let mut map = Self { seed, owners: vec![UNCLAIMED; SIDE * SIDE], rolls: Vec::new(), bounds: Vec::new() };
    let mut frontier = Vec::new();

    for z in (0..SIDE).step_by(SEED_SPACING) {
      for x in (0..SIDE).step_by(SEED_SPACING) {
        let x = x + growth.range(0..SEED_SPACING as i32) as usize;
        let z = z + growth.range(0..SEED_SPACING as i32) as usize;
        let tile = z * SIDE + x;
        map.owners[tile] = map.rolls.len() as u16;
        map.rolls.push(rolls.next() as u32);
        frontier.push(tile);
      }
    }

    while !frontier.is_empty() {
      let index = growth.range(0..frontier.len() as i32) as usize;
      let tile = frontier.swap_remove(index);
      let owner = map.owners[tile];
      let x = tile % SIDE;
      let row = tile - x;
      let neighbors = [
        row + ((x + SIDE - 1) % SIDE),
        row + ((x + 1) % SIDE),
        (tile + SIDE * SIDE - SIDE) % (SIDE * SIDE),
        (tile + SIDE) % (SIDE * SIDE),
      ];

      // A claim always extends from an owned tile, so a region can never
      // leave a disconnected island of its own tiles.
      for neighbor in neighbors {
        if map.owners[neighbor] == UNCLAIMED {
          map.owners[neighbor] = owner;
          frontier.push(neighbor);
        }
      }
    }

    map.bounds.resize(map.rolls.len(), [i32::MAX, i32::MIN, i32::MAX, i32::MIN]);
    for (tile, &owner) in map.owners.iter().enumerate() {
      let (ox, oz) = Self::origin_tile(owner);
      let dx = Self::wrapped_offset((tile % SIDE) as i32 - ox);
      let dz = Self::wrapped_offset((tile / SIDE) as i32 - oz);
      let b = &mut map.bounds[owner as usize];
      b[0] = b[0].min(dx);
      b[1] = b[1].max(dx);
      b[2] = b[2].min(dz);
      b[3] = b[3].max(dz);
    }
    map
  }

  fn origin_tile(owner: u16) -> (i32, i32) {
    let per_row = (SIDE / SEED_SPACING) as i32;
    let i = i32::from(owner);
    ((i % per_row) * SEED_SPACING as i32, (i / per_row) * SEED_SPACING as i32)
  }

  fn wrapped_offset(delta: i32) -> i32 {
    (delta + SIDE as i32 / 2).rem_euclid(SIDE as i32) - SIDE as i32 / 2
  }

  pub(crate) fn region_origin(&self, owner: u16, x: i32, z: i32) -> (i32, i32) {
    let (ox, oz) = Self::origin_tile(owner);
    let origin = |block: i32, base| {
      let tile = block.div_euclid(TILE_BLOCKS);
      (tile - Self::wrapped_offset(tile - base)) * TILE_BLOCKS
    };
    (origin(x, ox), origin(z, oz))
  }

  pub(crate) fn visit_blocks(&self, owner: u16, origin: (i32, i32), mut visit: impl FnMut(i32, i32)) {
    let [xmin, xmax, zmin, zmax] = self.bounds[owner as usize];
    // Include both the four-center fringe and the block-scale border bend.
    let fringe = TILE_BLOCKS / 2 + BORDER_BEND;
    let start = |tile| tile * TILE_BLOCKS - fringe;
    let end = |tile| (tile + 1) * TILE_BLOCKS + fringe;
    for dz in start(zmin)..end(zmax) {
      for dx in start(xmin)..end(xmax) {
        let (x, z) = (origin.0 + dx, origin.1 + dz);
        if self.owner_at(x, z) == owner { visit(x, z); }
      }
    }
  }

  pub(crate) fn roll(&self, owner: u16) -> u32 { self.rolls[owner as usize] }

  pub(crate) fn owner_at(&self, x: i32, z: i32) -> u16 {
    // Bend groups several blocks at a time, with a smaller, independent
    // nudge at each block. Wrap the noise lattice with the ownership map.
    let period = SIDE as i32 * TILE_BLOCKS;
    let (x, z) = (x.rem_euclid(period), z.rem_euclid(period));
    let spacing = 4;
    let random_pair = |x: i32, z: i32, salt: u64| {
      let bits = Rng::new(self.seed ^ salt ^ (x as u64).wrapping_mul(0x9e3779b97f4a7c15)
        ^ (z as u64).wrapping_mul(0xbf58476d1ce4e5b9)).next();
      [(bits & 255) as i32 - 128, ((bits >> 32) & 255) as i32 - 128]
    };
    let (fx, fz) = (x % spacing, z % spacing);
    let mut bend = [0; 2];
    for (dz, wz) in [(0, spacing - fz), (1, fz)] {
      for (dx, wx) in [(0, spacing - fx), (1, fx)] {
        let lattice = period / spacing;
        let point = random_pair((x / spacing + dx) % lattice, (z / spacing + dz) % lattice, 0x8923);
        for axis in 0..2 { bend[axis] += wx * wz * point[axis]; }
      }
    }
    let fine = random_pair(x, z, 0xf4cb);
    let shift = |axis: usize| {
      let unit = spacing * spacing * 128;
      let value = bend[axis] * (BORDER_BEND - 1) + fine[axis] * spacing * spacing;
      (value + unit / 2).div_euclid(unit)
    };
    let (x, z) = (x + shift(0), z + shift(1));
    // Resolve blocks between four neighboring tile centers. Most blocks see
    // the same owner at all four centers and need no boundary calculation.
    let axis = |block: i32| {
      let block = block.rem_euclid(SIDE as i32 * TILE_BLOCKS) - TILE_BLOCKS / 2;
      (block.div_euclid(TILE_BLOCKS), block.rem_euclid(TILE_BLOCKS))
    };
    let (tx, x) = axis(x);
    let (tz, z) = axis(z);
    let corners = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dz)| {
      let tile_x = (tx + dx).rem_euclid(SIDE as i32) as usize;
      let tile_z = (tz + dz).rem_euclid(SIDE as i32) as usize;
      (tile_z * SIDE + tile_x, dx, dz)
    });
    let first = self.owners[corners[0].0];
    if corners.iter().all(|&(tile, _, _)| self.owners[tile] == first) {
      return first;
    }

    // Jitter each center by up to one block in sixteenths of a block.
    // Adjacent samples share the same centers, including across the wrap.
    let mut best = i32::MAX;
    let mut owner = first;
    for (tile, dx, dz) in corners {
      let mut rng = Rng::new(self.seed ^ (tile as u64).wrapping_mul(0x9e3779b97f4a7c15));
      let offsets = rng.next();
      let offset_x = (offsets & 31) as i32 - 16;
      let offset_z = ((offsets >> 32) & 31) as i32 - 16;
      let delta_x = (x - dx * TILE_BLOCKS) * 16 + 8 - offset_x;
      let delta_z = (z - dz * TILE_BLOCKS) * 16 + 8 - offset_z;
      let distance = delta_x * delta_x + delta_z * delta_z;
      if distance < best {
        best = distance;
        owner = self.owners[tile];
      }
    }
    owner
  }
}
