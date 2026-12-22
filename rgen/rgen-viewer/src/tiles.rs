//! The threads that render tiles, and the cache of the finished ones.
//!
//! A [`Tiles`] belongs to one world. Dropping it stops its threads, so a world
//! is changed by making a new one.

use std::{
  collections::{HashMap, HashSet},
  sync::Arc,
};

use crossbeam_channel::{Receiver, Sender};
use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use parking_lot::{Condvar, Mutex};

use crate::{
  region::RegionPos,
  render::{RenderMode, RenderOptions, RenderSettings, render_tile},
  world::World,
};

const POOL_SIZE: usize = 32;

/// The regions that are on screen, or nearly so.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Area {
  pub min: RegionPos,
  pub max: RegionPos,
}

pub struct Tiles {
  shared:   Arc<Shared>,
  finished: Receiver<Finished>,

  /// Tiles rendered with `options`, per mode, so that switching back to a mode
  /// is instant.
  cache:   HashMap<RenderMode, HashMap<RegionPos, TextureHandle>>,
  options: Option<RenderOptions>,
  /// What the queue was last built for.
  wanted:  Option<(RenderSettings, Area)>,
}

struct Shared {
  queue: Mutex<Queue>,
  wake:  Condvar,
}

struct Queue {
  settings:  Option<RenderSettings>,
  /// The next region to render is at the end.
  pending:   Vec<RegionPos>,
  /// Tiles that a thread has taken, and that haven't been received yet.
  in_flight: HashSet<(RenderSettings, RegionPos)>,
  stopped:   bool,
}

struct Finished {
  settings: RenderSettings,
  region:   RegionPos,
  image:    ColorImage,
}

impl Tiles {
  pub fn new(ctx: &egui::Context, world: &Arc<World>) -> Tiles {
    let (sender, finished) = crossbeam_channel::bounded(64);
    let shared = Arc::new(Shared {
      queue: Mutex::new(Queue {
        settings:  None,
        pending:   vec![],
        in_flight: HashSet::new(),
        stopped:   false,
      }),
      wake:  Condvar::new(),
    });

    for _ in 0..POOL_SIZE {
      let shared = shared.clone();
      let world = world.clone();
      let sender = sender.clone();
      let ctx = ctx.clone();
      std::thread::spawn(move || shared.render_loop(&world, &sender, &ctx));
    }

    Tiles { shared, finished, cache: HashMap::new(), options: None, wanted: None }
  }

  /// Takes the finished tiles, and queues the missing ones in `area`. This is
  /// called every frame.
  pub fn update(&mut self, ctx: &egui::Context, settings: RenderSettings, area: Area) {
    if self.options != Some(settings.options) {
      self.options = Some(settings.options);
      self.cache.clear();
    }

    let mut queue = self.shared.queue.lock();
    for tile in self.finished.try_iter() {
      queue.in_flight.remove(&(tile.settings, tile.region));
      // Tiles that were in flight while the options changed are stale.
      if Some(tile.settings.options) == self.options {
        let texture = ctx.load_texture("tile", tile.image, TextureOptions::NEAREST);
        self.cache.entry(tile.settings.mode).or_default().insert(tile.region, texture);
      }
    }

    if self.wanted == Some((settings, area)) {
      return;
    }
    self.wanted = Some((settings, area));

    let cached = self.cache.get(&settings.mode);
    let mut pending: Vec<RegionPos> = (area.min.x..=area.max.x)
      .flat_map(|x| (area.min.z..=area.max.z).map(move |z| RegionPos::new(x, z)))
      .filter(|region| !cached.is_some_and(|cached| cached.contains_key(region)))
      .filter(|&region| !queue.in_flight.contains(&(settings, region)))
      .collect();
    // Render from the center of the screen outwards.
    let center = (area.min + area.max) / 2;
    pending.sort_by_key(|&region| {
      let offset = region - center;
      std::cmp::Reverse(offset.x * offset.x + offset.z * offset.z)
    });

    queue.settings = Some(settings);
    queue.pending = pending;
    self.shared.wake.notify_all();
  }

  pub fn get(&self, mode: RenderMode, region: RegionPos) -> Option<&TextureHandle> {
    self.cache.get(&mode)?.get(&region)
  }
}

impl Drop for Tiles {
  fn drop(&mut self) {
    self.shared.queue.lock().stopped = true;
    self.shared.wake.notify_all();
    // Threads blocked on a full channel are released when `finished` is dropped
    // after this. They aren't joined, so the UI doesn't wait for them.
  }
}

impl Shared {
  /// Waits for the next tile to render. Returns `None` when stopped.
  fn next(&self) -> Option<(RenderSettings, RegionPos)> {
    let mut queue = self.queue.lock();
    loop {
      if queue.stopped {
        return None;
      }
      if let Some(settings) = queue.settings
        && let Some(region) = queue.pending.pop()
      {
        queue.in_flight.insert((settings, region));
        return Some((settings, region));
      }
      self.wake.wait(&mut queue);
    }
  }

  fn render_loop(&self, world: &World, sender: &Sender<Finished>, ctx: &egui::Context) {
    while let Some((settings, region)) = self.next() {
      let image = render_tile(world, settings, region);
      if sender.send(Finished { settings, region, image }).is_err() {
        return;
      }
      ctx.request_repaint();
    }
  }
}
