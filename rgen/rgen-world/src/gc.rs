use rgen_base::ChunkPos;

use crate::{
  CachedWorld, Stage,
  cached::{Entry, Job},
};

/// Chunks that haven't been returned from `generate` are kept for this many GC
/// passes after they were last needed.
const KEEP_PASSES: u64 = 3;

impl CachedWorld {
  pub fn gc(&self) {
    let mut state = self.state.lock();
    state.gc_pass += 1;

    let state = &mut *state;
    let chunks = &state.chunks;
    let mut gc = vec![];

    // Whether `f` matches any chunk in the 3x3 around `pos`.
    let any_near = |pos: ChunkPos, f: fn(&Entry) -> bool| {
      (-1..=1).any(|x| (-1..=1).any(|z| chunks.get(&(pos + ChunkPos::new(x, z))).is_some_and(f)))
    };

    for (&pos, entry) in chunks.iter() {
      // Never remove a chunk that someone is waiting for, or that is next to a
      // pending job: the job either is using it, or will need it. Removing
      // those would have the job generate them again, possibly forever.
      if entry.callers > 0 || any_near(pos, |n| n.job != Job::Idle) {
        continue;
      }

      // Chunks generated ahead of time have decorations from their neighbors,
      // which would be lost if they were removed and generated again.
      if !state.delivered.contains(&pos) && state.gc_pass - entry.touched <= KEEP_PASSES {
        continue;
      }

      let can_gc = match entry.done {
        None => true,

        // Base chunks: These can be GC'ed if none of the 8 surrounding chunks
        // are decorated.
        Some(Stage::Base) => !any_near(pos, |n| n.done >= Some(Stage::Decorated)),

        // Decorated chunks: These can be GC'ed if none of the 8 surrounding
        // chunks are neighbor decorated.
        Some(Stage::Decorated) => !any_near(pos, |n| n.done == Some(Stage::NeighborDecorated)),

        Some(Stage::NeighborDecorated) => true,
      };

      if can_gc {
        gc.push(pos);
      }
    }

    for pos in gc {
      state.chunks.remove(&pos);
    }
  }
}
