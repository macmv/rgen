//! Runs `CachedWorld` with many callers at once, with a generator that checks
//! what it is given.

use std::{
  collections::HashSet,
  sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
    mpsc,
  },
  time::Duration,
};

use rgen_base::{Chunk, ChunkCache, ChunkPos, ChunkRelPos, Pos, StateId, block};
use rgen_world::{CachedWorld, Context, Generator, PartialWorld};

const BASE_Y: i32 = 1;
const DECORATION_Y: i32 = 10;
const ICE_Y: i32 = 20;
/// Written by a decoration into a chunk that was already iced.
const LATE_Y: i32 = 30;

#[derive(Default)]
struct Checker {
  decorating:   Mutex<HashSet<(i32, i32)>>,
  most_at_once: AtomicUsize,
  /// Two decorations that could edit the same chunk ran at the same time.
  overlaps:     AtomicUsize,
  /// A chunk was iced without the decorations of all its neighbors.
  missing:      AtomicUsize,
  /// The cache set on a chunk in `generate_base` could not be read back.
  lost_caches:  AtomicUsize,
}

/// Where the decoration from the chunk `x` and `z` away puts its block.
fn marker(x: i32, z: i32) -> ChunkRelPos {
  ChunkRelPos::new((x + 1) as u8, DECORATION_Y, (z + 1) as u8)
}

fn has_block(chunk: &Chunk, pos: ChunkRelPos) -> bool { chunk.get(pos) != StateId::AIR }

fn is_cache_of(cache: Option<&ChunkCache>, pos: ChunkPos) -> bool {
  cache.and_then(|c| c.downcast_ref::<ChunkPos>()) == Some(&pos)
}

impl Generator for Checker {
  fn generate_base(&self, ctx: &Context, chunk: &mut Chunk, pos: ChunkPos) {
    chunk.set_cache(Arc::new(pos));
    chunk.set(ChunkRelPos::new(0, BASE_Y, 0), ctx.blocks.encode(block![stone]));
  }

  fn decorate(&self, world: &mut PartialWorld, pos: ChunkPos) {
    {
      let mut active = self.decorating.lock().unwrap();
      if active.iter().any(|&(x, z)| (x - pos.x).abs() <= 2 && (z - pos.z).abs() <= 2) {
        self.overlaps.fetch_add(1, SeqCst);
      }
      active.insert((pos.x, pos.z));
      self.most_at_once.fetch_max(active.len(), SeqCst);
    }

    // Long enough for other decorations to start.
    std::thread::sleep(Duration::from_millis(1));

    for x in -1..=1 {
      for z in -1..=1 {
        let min = (pos + ChunkPos::new(x, z)).min_block_pos();
        if !is_cache_of(world.chunk_cache(pos + ChunkPos::new(x, z)), pos + ChunkPos::new(x, z)) {
          self.lost_caches.fetch_add(1, SeqCst);
        }
        if world.get(min + Pos::new(0, ICE_Y, 0)) != block![air] {
          world.set(min + Pos::new(0, LATE_Y, 0), block![dirt]);
        }
        let rel = marker(-x, -z);
        let offset = Pos::new(rel.x().into(), DECORATION_Y, rel.z().into());
        world.set(min + offset, block![dirt]);
      }
    }

    self.decorating.lock().unwrap().remove(&(pos.x, pos.z));
  }

  fn ice(&self, ctx: &Context, chunk: &mut Chunk, pos: ChunkPos) {
    if !is_cache_of(chunk.cache(), pos) {
      self.lost_caches.fetch_add(1, SeqCst);
    }
    for x in -1..=1 {
      for z in -1..=1 {
        if !has_block(chunk, marker(x, z)) {
          self.missing.fetch_add(1, SeqCst);
        }
      }
    }
    chunk.set(ChunkRelPos::new(0, ICE_Y, 0), ctx.blocks.encode(block![stone]));
  }
}

/// Requests every chunk in a square from `callers` threads, `rounds` times.
/// This fails if any call takes too long, which would mean it is stuck.
fn run(callers: usize, rounds: usize, side: i32, gc: bool) -> Arc<Checker> {
  let ctx = Arc::new(Context::new_test(1));
  let generator = Arc::new(Checker::default());
  let world = Arc::new(CachedWorld::new());
  world.spawn_threads(&ctx, &generator);

  let stop = Arc::new(AtomicBool::new(false));
  let collector = gc.then(|| {
    let (world, stop) = (world.clone(), stop.clone());
    std::thread::spawn(move || {
      while !stop.load(SeqCst) {
        world.gc();
        std::thread::sleep(Duration::from_millis(1));
      }
    })
  });

  let next = Arc::new(AtomicUsize::new(0));
  let (tx, rx) = mpsc::channel();
  let total = (side * side) as usize * rounds;
  for _ in 0..callers {
    let (world, next, tx, generator) = (world.clone(), next.clone(), tx.clone(), generator.clone());
    std::thread::spawn(move || {
      loop {
        let i = next.fetch_add(1, SeqCst);
        if i >= total {
          break;
        }
        let i = (i % (side * side) as usize) as i32;
        let pos = ChunkPos::new(i % side - side / 2, i / side - side / 2);
        let complete = world.generate(pos, |chunk| {
          has_block(chunk, ChunkRelPos::new(0, BASE_Y, 0))
            && has_block(chunk, ChunkRelPos::new(0, ICE_Y, 0))
            && !has_block(chunk, ChunkRelPos::new(0, LATE_Y, 0))
        });
        // The GC may have taken the chunk already.
        if !gc && !is_cache_of(world.chunk_cache(pos).as_ref(), pos) {
          generator.lost_caches.fetch_add(1, SeqCst);
        }
        tx.send(complete).unwrap();
      }
    });
  }

  for _ in 0..total {
    let complete = rx.recv_timeout(Duration::from_secs(30)).expect("a chunk was never generated");
    assert!(complete, "a caller got an unfinished or re-edited chunk");
  }

  stop.store(true, SeqCst);
  if let Some(collector) = collector {
    collector.join().unwrap();
  }

  generator
}

#[test]
fn concurrent_callers_get_every_decoration() {
  let checker = run(32, 1, 24, false);

  assert_eq!(checker.missing.load(SeqCst), 0);
  assert_eq!(checker.overlaps.load(SeqCst), 0);
  assert_eq!(checker.lost_caches.load(SeqCst), 0);
  if std::thread::available_parallelism().is_ok_and(|n| n.get() > 1) {
    assert!(checker.most_at_once.load(SeqCst) > 1, "decorations never ran in parallel");
  }
}

#[test]
fn single_caller_gets_every_decoration() {
  let checker = run(1, 1, 12, false);

  assert_eq!(checker.missing.load(SeqCst), 0);
  assert_eq!(checker.lost_caches.load(SeqCst), 0);
}

// Removing chunks and generating them again can lose some decorations, so this
// doesn't check `missing`.
#[test]
fn gc_never_removes_chunks_in_use() {
  let checker = run(32, 4, 12, true);

  assert_eq!(checker.overlaps.load(SeqCst), 0);
  assert_eq!(checker.lost_caches.load(SeqCst), 0);
}
