//! Version 1 of the saved Forge village pieces. Dimensions and relative coordinates are
//! part of the save format: new shapes need a new revision.
use std::sync::LazyLock;

use rgen_base::{Pos, StateId, block};
use rgen_llama::Structure;
use rgen_world::BlockInfoSupplier;

use crate::{WorldBiomes, table::GeographicType};

static HOUSES: LazyLock<[Structure; 2]> = LazyLock::new(|| [
  rgen_llama::parse(include_str!("structure/village/building/house_1.ll")),
  rgen_llama::parse(include_str!("structure/village/building/house_2.ll")),
]);

fn ground(world: &WorldBiomes, x: i32, z: i32) -> Option<i32> {
  let p = Pos::new(x, 0, z);
  let mut info = world.height_info(p);
  let upper = info.max_height() as i32;
  if upper > 238 { return None }
  (64..upper).rev().find(|&y| {
    info.move_to(p.with_y(y));
    info.underground()
  })
}

/// Each row is an inclusive box (min XYZ, max XYZ). The floor is two blocks above
/// min Y, leaving room to bed the foundations. Last row reserves the optional mod lot.
pub fn plan(world: &WorldBiomes, x: i32, z: i32) -> Vec<i32> {
  if !matches!(world.geographic_type(Pos::new(x, 0, z)), GeographicType::Standard | GeographicType::Hills | GeographicType::River) {
    return vec![];
  }
  let Some(y) = ground(world, x, z) else { return vec![] };
  let mut boxes = vec![[x-8, y-2, z, x+8, y+4, z+2]];
  for (index, house) in HOUSES.iter().enumerate() {
    let left = x - 7 + index as i32 * 9;
    boxes.push([left, y-2, z+3, left + house.width() as i32-1, y+house.height() as i32-1, z+2+house.depth() as i32]);
  }
  boxes.push([x-8, y-2, z-13, x+8, y+16, z-1]);
  for b in &boxes {
    for xx in b[0]..=b[3] {
      for zz in b[2]..=b[5] {
        if !ground(world, xx, zz).is_some_and(|h| (h-y).abs() <= 2) { return vec![] }
      }
    }
  }
  boxes.into_iter().flatten().collect()
}

/// Emit contiguous vertical runs directly into an intersecting chunk primer.
pub fn render(
  blocks: &BlockInfoSupplier, kind: i32, b: &[i32], cx: i32, cz: i32, door: u16, floor: Option<u16>,
  mut column: impl FnMut(i32, &[u16]),
) {
  if b.len() != 6 || !(0..=3).contains(&kind) || !(0..=238).contains(&b[1]) { return }
  let foundation = blocks.encode(block![cobblestone]).0;
  let path = blocks.encode(block![grass_path]).0;
  let mut run = [StateId::AIR.0; 18];
  for x in b[0].max(cx*16)..=b[3].min(cx*16+15) {
    for z in b[2].max(cz*16)..=b[5].min(cz*16+15) {
      run.fill(0);
      run[..2].fill(foundation);
      if kind == 0 {
        run[2] = path;
      } else if kind == 1 || kind == 2 {
        let house = &HOUSES[(kind-1) as usize];
        for h in 0..house.height() as i32 {
          let p = Pos::new(x-b[0], h, z-b[2]);
          run[2+h as usize] = blocks.encode(house.get(p)).0;
        }
        if z == b[2] && x-b[0] == house.width() as i32/2 {
          run[3] = door | 3;
          run[4] = door | 8;
        }
      }
      if let Some(concrete) = floor {
        run[2] = concrete;
      }
      column(((x & 15) << 12) | ((z & 15) << 8) | b[1], &run);
    }
  }
}
