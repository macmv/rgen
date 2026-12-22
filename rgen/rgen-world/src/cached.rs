//! The chunk cache that the game generates from.
//!
//! Every chunk goes through the stages in `Stage`, on a pool of worker threads.
//! All of the bookkeeping is behind one mutex, which is only held for short
//! periods: a worker takes the chunks it is going to write to out of the cache,
//! runs the generator with the mutex unlocked, and then puts them back. So work
//! on areas that don't overlap runs in parallel:
//!
//! - Base terrain needs nothing.
//! - Decorating takes the whole 3x3 around a chunk, all of which need base
//!   terrain.
//! - Icing takes only its own chunk, once the whole 3x3 is decorated.
//!
//! A worker never holds some chunks while waiting for others: it either takes
//! everything it needs at once, or parks its job on one of the chunks that is
//! in the way, to be queued again when that chunk changes. So this cannot
//! deadlock.

use std::{
  cmp::Reverse,
  collections::{BinaryHeap, HashMap, HashSet},
  panic::{AssertUnwindSafe, catch_unwind},
  sync::Arc,
};

use parking_lot::{Condvar, Mutex, MutexGuard};
use rgen_base::{Chunk, ChunkCache, ChunkPos, Pos, StateId};

use crate::{Context, Generator, PartialWorld, PartialWorldStorage, RADIUS, Stage};

/// How far around a requested chunk to finish chunks ahead of time. The game
/// only asks for one chunk at a time, so this is what keeps the workers busy.
const PREFETCH_RADIUS: i32 = 4;

pub struct CachedWorld {
  pub(crate) state: Mutex<State>,

  /// Signalled when a job is added to `State::ready`.
  work_ready: Condvar,
  /// Signalled when a chunk that someone is waiting for is finished.
  chunk_done: Condvar,
}

#[derive(Default)]
pub(crate) struct State {
  pub(crate) chunks:    HashMap<ChunkPos, Entry>,
  /// The chunks that have been returned from `generate`. There is no point in
  /// generating these ahead of time again.
  pub(crate) delivered: HashSet<ChunkPos>,
  /// Counts the passes of the GC.
  pub(crate) gc_pass:   u64,

  /// Jobs that can be run, best first. An item is stale if its ticket doesn't
  /// match the one in its entry.
  ready:       BinaryHeap<Reverse<(Priority, u64, i32, i32)>>,
  next_ticket: u64,
  /// Counts calls to `generate`.
  requests:    u64,
}

pub(crate) struct Entry {
  /// The last stage that was finished, or `None` if there is no terrain yet.
  pub(crate) done:    Option<Stage>,
  /// The stage this chunk should get to.
  wanted:             Stage,
  /// `None` before the base terrain exists, and while a worker has taken it.
  pub(crate) chunk:   Option<Arc<Chunk>>,
  /// See `Chunk::cache`. This is kept here too, so that it can be read while a
  /// worker has taken the chunk.
  cache:              Option<ChunkCache>,
  /// What is happening to get this chunk to `wanted`.
  pub(crate) job:     Job,
  priority:           Priority,
  /// Chunks with jobs that are parked until this chunk changes.
  pub(crate) waiters: Vec<ChunkPos>,
  /// The number of `generate` calls waiting for this chunk.
  pub(crate) callers: u32,
  /// The GC pass during which this was last needed.
  pub(crate) touched: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Job {
  Idle,
  /// In `State::ready`, with this ticket.
  Queued(u64),
  /// In some other chunk's `waiters`.
  Blocked,
  Running,
}

/// Lower values are run first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Priority {
  class:    u8,
  order:    u64,
  distance: u32,
}

impl Priority {
  const IDLE: Priority = Priority { class: 2, order: 0, distance: 0 };

  /// For a chunk that a caller is blocked on. The oldest request goes first.
  fn waited_on(request: u64) -> Priority { Priority { class: 0, order: request, distance: 0 } }

  /// For chunks generated ahead of time. The newest request is the best guess
  /// at what will be needed next, then the closest chunks.
  fn prefetch(request: u64, x: i32, z: i32) -> Priority {
    Priority { class: 1, order: u64::MAX - request, distance: (x * x + z * z) as u32 }
  }
}

impl Default for Entry {
  fn default() -> Self {
    Entry {
      done:     None,
      wanted:   Stage::Base,
      chunk:    None,
      cache:    None,
      job:      Job::Idle,
      priority: Priority::IDLE,
      waiters:  vec![],
      callers:  0,
      touched:  0,
    }
  }
}

/// The 3x3 chunks that a decoration can edit, taken out of the cache.
struct Neighborhood {
  center: ChunkPos,
  chunks: [Chunk; 9],
}

impl Neighborhood {
  fn index(&self, pos: ChunkPos) -> Option<usize> {
    let x = pos.x.wrapping_sub(self.center.x).wrapping_add(RADIUS);
    let z = pos.z.wrapping_sub(self.center.z).wrapping_add(RADIUS);
    let size = RADIUS * 2 + 1;
    ((0..size).contains(&x) && (0..size).contains(&z)).then(|| (x * size + z) as usize)
  }
}

impl PartialWorldStorage for &mut Neighborhood {
  fn get(&self, pos: Pos) -> StateId {
    match self.index(pos.chunk()) {
      Some(i) => self.chunks[i].get(pos.chunk_rel()),
      None => StateId::AIR,
    }
  }

  fn set(&mut self, pos: Pos, block: StateId) {
    if let Some(i) = self.index(pos.chunk()) {
      self.chunks[i].set(pos.chunk_rel(), block);
    }
  }

  fn surfaces(&self, pos: Pos) -> &[u8] {
    match self.index(pos.chunk()) {
      Some(i) => self.chunks[i].surfaces(pos.chunk_rel()),
      None => &[],
    }
  }

  fn chunk_cache(&self, pos: ChunkPos) -> Option<&ChunkCache> {
    self.chunks[self.index(pos)?].cache()
  }
}

/// The chunks within `RADIUS` of `pos`, in the order of `Neighborhood::index`.
fn neighborhood(pos: ChunkPos) -> impl Iterator<Item = ChunkPos> {
  (-RADIUS..=RADIUS).flat_map(move |x| (-RADIUS..=RADIUS).map(move |z| pos + ChunkPos::new(x, z)))
}

impl CachedWorld {
  #[allow(clippy::new_without_default)]
  pub fn new() -> Self {
    CachedWorld {
      state:      Mutex::new(State::default()),
      work_ready: Condvar::new(),
      chunk_done: Condvar::new(),
    }
  }

  pub fn spawn_threads(
    self: &Arc<Self>,
    ctx: &Arc<Context>,
    generator: &Arc<impl Generator + Send + Sync + 'static>,
  ) {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    for _ in 0..threads {
      let slf = self.clone();
      let ctx = ctx.clone();
      let generator = generator.clone();

      std::thread::spawn(move || slf.work(&ctx, generator.as_ref()));
    }

    // spawn up a GC thread to run every 10 seconds.
    let slf = self.clone();
    std::thread::spawn(move || {
      loop {
        std::thread::sleep(std::time::Duration::from_secs(10));
        slf.gc();
      }
    });
  }

  /// Returns the finished chunk at `pos`, blocking until the worker threads
  /// have generated it.
  pub fn generate<R>(&self, pos: ChunkPos, f: impl FnOnce(&Chunk) -> R) -> R {
    let mut state = self.state.lock();
    state.requests += 1;
    let request = state.requests;

    self.want(&mut state, pos, Stage::NeighborDecorated, Priority::waited_on(request));
    // This stops the GC from removing the chunk while we wait for it.
    state.chunks.get_mut(&pos).unwrap().callers += 1;

    for x in -PREFETCH_RADIUS..=PREFETCH_RADIUS {
      for z in -PREFETCH_RADIUS..=PREFETCH_RADIUS {
        let near = pos + ChunkPos::new(x, z);
        if near != pos && !state.delivered.contains(&near) {
          let priority = Priority::prefetch(request, x, z);
          self.want(&mut state, near, Stage::NeighborDecorated, priority);
        }
      }
    }

    let chunk = loop {
      let entry = &state.chunks[&pos];
      match &entry.chunk {
        Some(chunk) if entry.done == Some(Stage::NeighborDecorated) => break chunk.clone(),
        _ => self.chunk_done.wait(&mut state),
      }
    };
    state.chunks.get_mut(&pos).unwrap().callers -= 1;
    state.delivered.insert(pos);
    drop(state);

    f(&chunk)
  }

  /// The cache of a chunk that is already in the world. This never generates
  /// one, so it is `None` for a chunk that hasn't been built or has been
  /// collected.
  pub fn chunk_cache(&self, pos: ChunkPos) -> Option<ChunkCache> {
    self.state.lock().chunks.get(&pos)?.cache.clone()
  }

  /// Makes sure that the chunk at `pos` gets to `stage`.
  fn want(&self, state: &mut State, pos: ChunkPos, stage: Stage, priority: Priority) {
    let gc_pass = state.gc_pass;
    let entry = state.chunks.entry(pos).or_default();
    entry.touched = gc_pass;
    if entry.done >= Some(stage) {
      return;
    }

    entry.wanted = entry.wanted.max(stage);
    let boosted = priority < entry.priority;
    entry.priority = entry.priority.min(priority);

    match entry.job {
      Job::Idle => self.queue(state, pos),
      // A parked job is run again when boosted, so that it passes the new
      // priority on to the chunks it is waiting for.
      Job::Queued(_) | Job::Blocked if boosted => self.queue(state, pos),
      _ => {}
    }
  }

  fn queue(&self, state: &mut State, pos: ChunkPos) {
    state.next_ticket += 1;
    let ticket = state.next_ticket;
    let entry = state.chunks.get_mut(&pos).unwrap();
    entry.job = Job::Queued(ticket);
    state.ready.push(Reverse((entry.priority, ticket, pos.x, pos.z)));
    self.work_ready.notify_one();
  }

  fn work(&self, ctx: &Context, generator: &impl Generator) {
    let mut state = self.state.lock();
    loop {
      let Some(Reverse((_, ticket, x, z))) = state.ready.pop() else {
        self.work_ready.wait(&mut state);
        continue;
      };

      let pos = ChunkPos::new(x, z);
      if state.chunks.get(&pos).is_some_and(|e| e.job == Job::Queued(ticket)) {
        self.advance(&mut state, ctx, generator, pos);
      }
    }
  }

  /// Runs one stage of the chunk at `pos`, or parks it if it has to wait.
  fn advance(
    &self,
    state: &mut MutexGuard<State>,
    ctx: &Context,
    generator: &impl Generator,
    pos: ChunkPos,
  ) {
    let entry = state.chunks.get_mut(&pos).unwrap();
    match entry.done {
      None => {
        entry.job = Job::Running;
        let mut chunk = Chunk::new();
        unlocked(state, || generator.generate_base(ctx, &mut chunk, pos));

        let entry = state.chunks.get_mut(&pos).unwrap();
        entry.cache = chunk.cache().cloned();
        entry.chunk = Some(Arc::new(chunk));
        self.finish(state, pos, Stage::Base);
      }

      Some(Stage::Base) => {
        if !self.ready_or_park(state, pos, Stage::Base, |_| true) {
          return;
        }

        state.chunks.get_mut(&pos).unwrap().job = Job::Running;
        let originals: [Arc<Chunk>; 9] = {
          let mut positions = neighborhood(pos);
          std::array::from_fn(|_| take(state, positions.next().unwrap()))
        };
        // A finished chunk must not change again, so the generator gets a copy
        // of it, and its edits are thrown away. There is only a finished chunk
        // here if the GC removed `pos` and it is being decorated a second time.
        let mut finished: [Option<Arc<Chunk>>; 9] = Default::default();
        for ((near, original), finished) in neighborhood(pos).zip(&originals).zip(&mut finished) {
          if state.chunks[&near].done == Some(Stage::NeighborDecorated) {
            *finished = Some(original.clone());
          }
        }
        let mut area = Neighborhood { center: pos, chunks: originals.map(Arc::unwrap_or_clone) };

        unlocked(state, || generator.decorate(&mut PartialWorld::new(&ctx.blocks, &mut area), pos));

        for ((near, chunk), finished) in neighborhood(pos).zip(area.chunks).zip(finished) {
          let chunk = finished.unwrap_or_else(|| Arc::new(chunk));
          state.chunks.get_mut(&near).unwrap().chunk = Some(chunk);
        }
        self.finish(state, pos, Stage::Decorated);
        for near in neighborhood(pos) {
          self.wake(state, near);
        }
      }

      Some(Stage::Decorated) => {
        // Once all 8 neighbors are decorated, nothing else can write to this
        // chunk, so icing only needs this one.
        if !self.ready_or_park(state, pos, Stage::Decorated, |near| near == pos) {
          return;
        }

        state.chunks.get_mut(&pos).unwrap().job = Job::Running;
        let mut chunk = Arc::unwrap_or_clone(take(state, pos));

        unlocked(state, || generator.ice(ctx, &mut chunk, pos));

        let entry = state.chunks.get_mut(&pos).unwrap();
        entry.cache = chunk.cache().cloned();
        entry.chunk = Some(Arc::new(chunk));
        self.finish(state, pos, Stage::NeighborDecorated);
      }

      Some(Stage::NeighborDecorated) => entry.job = Job::Idle,
    }
  }

  /// Checks that every chunk around `pos` has finished `stage`, and that the
  /// ones `takes` picks are not in use. If not, this requests whatever is
  /// missing, parks the job for `pos`, and returns false.
  fn ready_or_park(
    &self,
    state: &mut State,
    pos: ChunkPos,
    stage: Stage,
    takes: impl Fn(ChunkPos) -> bool,
  ) -> bool {
    let priority = state.chunks[&pos].priority;

    // Request everything before parking, so that it is all generated in
    // parallel.
    let mut blocker = None;
    for near in neighborhood(pos) {
      self.want(state, near, stage, priority);

      let entry = &state.chunks[&near];
      if entry.done < Some(stage) || (takes(near) && entry.chunk.is_none()) {
        blocker = Some(near);
      }
    }

    let Some(blocker) = blocker else { return true };

    state.chunks.get_mut(&pos).unwrap().job = Job::Blocked;
    let waiters = &mut state.chunks.get_mut(&blocker).unwrap().waiters;
    if !waiters.contains(&pos) {
      waiters.push(pos);
    }
    false
  }

  fn finish(&self, state: &mut State, pos: ChunkPos, stage: Stage) {
    let entry = state.chunks.get_mut(&pos).unwrap();
    entry.done = Some(stage);
    entry.job = Job::Idle;
    if stage < entry.wanted {
      self.queue(state, pos);
    } else {
      entry.priority = Priority::IDLE;
    }
    self.wake(state, pos);
  }

  /// Called when a chunk has finished a stage, or is no longer in use.
  fn wake(&self, state: &mut State, pos: ChunkPos) {
    let entry = state.chunks.get_mut(&pos).unwrap();
    if entry.callers > 0 && entry.done == Some(Stage::NeighborDecorated) {
      self.chunk_done.notify_all();
    }

    for waiter in std::mem::take(&mut entry.waiters) {
      if state.chunks.get(&waiter).is_some_and(|e| e.job == Job::Blocked) {
        self.queue(state, waiter);
      }
    }
  }
}

fn take(state: &mut State, pos: ChunkPos) -> Arc<Chunk> {
  state.chunks.get_mut(&pos).unwrap().chunk.take().unwrap()
}

/// Runs the generator without the lock. A panic is caught, so that the chunks
/// that were taken still get put back, and nothing waits on them forever.
fn unlocked(state: &mut MutexGuard<State>, f: impl FnOnce()) {
  MutexGuard::unlocked(state, || {
    // The panic hook has already reported it.
    let _ = catch_unwind(AssertUnwindSafe(f));
  });
}
