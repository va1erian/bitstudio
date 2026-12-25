//! A thread for work that only matters while it is new.

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

struct Slot<T> {
    next: Option<T>,
    quit: bool,
}

struct Shared<T> {
    slot: Mutex<Slot<T>>,
    wake: Condvar,
}

impl<T> Shared<T> {
    fn lock(&self) -> MutexGuard<'_, Slot<T>> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for a request; none when the thread should end.
    fn next(&self) -> Option<T> {
        let mut slot = self.lock();
        while slot.next.is_none() && !slot.quit {
            let woken = self.wake.wait(slot);
            slot = woken.unwrap_or_else(PoisonError::into_inner);
        }
        if slot.quit { None } else { slot.next.take() }
    }
}

/// One thread that keeps only the newest request. Dropping it waits for the
/// work in progress.
pub struct Worker<T> {
    shared: Arc<Shared<T>>,
    thread: Option<JoinHandle<()>>,
}

impl<T: Send + 'static> Worker<T> {
    /// Starts the thread; `work` is called on it with the requests.
    pub fn new(work: impl Fn(T) + Send + 'static) -> Worker<T> {
        let slot = Mutex::new(Slot {
            next: None,
            quit: false,
        });
        let wake = Condvar::new();
        let shared = Arc::new(Shared { slot, wake });
        let requests = Arc::clone(&shared);
        let thread = std::thread::spawn(move || {
            while let Some(request) = requests.next() {
                work(request);
            }
        });
        Worker {
            shared,
            thread: Some(thread),
        }
    }

    /// Does `request` next, in place of any that is still waiting.
    pub fn request(&self, request: T) {
        self.shared.lock().next = Some(request);
        self.shared.wake.notify_one();
    }
}

impl<T> Drop for Worker<T> {
    fn drop(&mut self) {
        self.shared.lock().quit = true;
        self.shared.wake.notify_one();
        if let Some(thread) = self.thread.take() {
            // The thread only panics if the work does.
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn a_waiting_request_gives_way_to_a_newer_one() {
        let (started, starts) = mpsc::channel();
        let (go, gate) = mpsc::channel::<()>();
        let wait = Duration::from_secs(20);
        let worker = Worker::new(move |n: u32| {
            started.send(n).unwrap();
            gate.recv_timeout(wait).unwrap();
        });
        worker.request(1);
        assert_eq!(starts.recv_timeout(wait), Ok(1));
        worker.request(2);
        worker.request(3);
        go.send(()).unwrap();
        assert_eq!(starts.recv_timeout(wait), Ok(3));
        go.send(()).unwrap();
        drop(worker);
        assert!(starts.try_recv().is_err());
    }
}
