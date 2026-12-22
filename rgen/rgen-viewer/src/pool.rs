//! Background threads that work through a list of jobs, so that sampling the
//! world never stalls the UI.
//!
//! The list is replaced as a whole whenever what is on screen changes, so work
//! that is no longer wanted is skipped. Dropping the pool stops its threads.

use std::{collections::HashSet, hash::Hash, sync::Arc};

use crossbeam_channel::{Receiver, Sender};
use eframe::egui;
use parking_lot::{Condvar, Mutex};

pub struct Pool<J, R> {
  shared:   Arc<Shared<J>>,
  finished: Receiver<(J, R)>,
}

struct Shared<J> {
  queue: Mutex<Queue<J>>,
  wake:  Condvar,
}

struct Queue<J> {
  /// The next job to run is at the end.
  pending:   Vec<J>,
  /// Jobs that a thread has taken, and that haven't been received yet.
  in_flight: HashSet<J>,
  stopped:   bool,
}

impl<J, R> Pool<J, R>
where
  J: Clone + Eq + Hash + Send + 'static,
  R: Send + 'static,
{
  /// Starts `threads` threads that run `work` on each job. A repaint is
  /// requested whenever one finishes.
  pub fn new(
    ctx: &egui::Context,
    threads: usize,
    work: impl Fn(&J) -> R + Send + Sync + 'static,
  ) -> Pool<J, R> {
    Pool::filtered(ctx, threads, |_, _| true, work)
  }

  /// Like [`Pool::new`], but thread `i` only takes the jobs for which
  /// `accepts(i, job)` is true. A thread runs the first job in the list that it
  /// accepts.
  pub fn filtered(
    ctx: &egui::Context,
    threads: usize,
    accepts: impl Fn(usize, &J) -> bool + Send + Sync + 'static,
    work: impl Fn(&J) -> R + Send + Sync + 'static,
  ) -> Pool<J, R> {
    let (sender, finished) = crossbeam_channel::bounded(64);
    let shared = Arc::new(Shared {
      queue: Mutex::new(Queue { pending: vec![], in_flight: HashSet::new(), stopped: false }),
      wake:  Condvar::new(),
    });
    let work = Arc::new(work);
    let accepts = Arc::new(accepts);

    for thread in 0..threads {
      let shared = shared.clone();
      let work = work.clone();
      let accepts = accepts.clone();
      let sender = sender.clone();
      let ctx = ctx.clone();
      std::thread::spawn(move || shared.run(|job| accepts(thread, job), &*work, &sender, &ctx));
    }

    Pool { shared, finished }
  }

  /// Replaces the list of jobs waiting to run, which are run in order. Jobs
  /// that are already running are left out.
  pub fn set(&self, jobs: impl IntoIterator<Item = J>) {
    let mut queue = self.shared.queue.lock();
    let mut pending: Vec<J> =
      jobs.into_iter().filter(|job| !queue.in_flight.contains(job)).collect();
    pending.reverse();
    queue.pending = pending;
    self.shared.wake.notify_all();
  }

  /// Takes the results of the jobs that have finished.
  pub fn finished(&self) -> Vec<(J, R)> {
    let finished: Vec<(J, R)> = self.finished.try_iter().collect();
    let mut queue = self.shared.queue.lock();
    for (job, _) in &finished {
      queue.in_flight.remove(job);
    }
    finished
  }
}

impl<J, R> Drop for Pool<J, R> {
  fn drop(&mut self) {
    self.shared.queue.lock().stopped = true;
    self.shared.wake.notify_all();
    // Threads blocked on a full channel are released when `finished` is dropped
    // after this. They aren't joined, so the UI doesn't wait for them.
  }
}

impl<J: Clone + Eq + Hash> Shared<J> {
  /// Waits for the next job that is accepted. Returns `None` when stopped.
  fn next(&self, accepts: &impl Fn(&J) -> bool) -> Option<J> {
    let mut queue = self.queue.lock();
    loop {
      if queue.stopped {
        return None;
      }
      // The next job is at the end.
      if let Some(index) = queue.pending.iter().rposition(accepts) {
        let job = queue.pending.remove(index);
        queue.in_flight.insert(job.clone());
        return Some(job);
      }
      self.wake.wait(&mut queue);
    }
  }

  fn run<R>(
    &self,
    accepts: impl Fn(&J) -> bool,
    work: &impl Fn(&J) -> R,
    sender: &Sender<(J, R)>,
    ctx: &egui::Context,
  ) {
    while let Some(job) = self.next(&accepts) {
      let result = work(&job);
      if sender.send((job, result)).is_err() {
        return;
      }
      ctx.request_repaint();
    }
  }
}
