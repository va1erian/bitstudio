//! A thread for work that only matters while it is new.

use super::Job;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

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

/// One thread that keeps only the newest request. Dropping this does not wait for
/// the work in progress, which would keep a window from closing: the thread ends
/// after it.
pub struct Worker<T> {
    shared: Arc<Shared<T>>,
}

impl<T: Send + 'static> Worker<T> {
    /// Starts the thread; `work` is called on it with the requests.
    fn new(work: impl Fn(T) + Send + 'static) -> Worker<T> {
        let slot = Mutex::new(Slot {
            next: None,
            quit: false,
        });
        let wake = Condvar::new();
        let shared = Arc::new(Shared { slot, wake });
        let requests = Arc::clone(&shared);
        std::thread::spawn(move || {
            while let Some(request) = requests.next() {
                work(request);
            }
        });
        Worker { shared }
    }

    /// Does `request` next, in place of any that is still waiting.
    pub fn request(&self, request: T) {
        self.shared.lock().next = Some(request);
        self.shared.wake.notify_one();
    }
}

/// Starts a thread for one kind of job; `deliver` is called on it.
pub fn start<J: Job>(deliver: impl Fn(J::Outcome) + Send + 'static) -> Worker<J> {
    Worker::new(move |job: J| deliver(job.run()))
}

impl<T> Drop for Worker<T> {
    fn drop(&mut self) {
        self.shared.lock().quit = true;
        self.shared.wake.notify_one();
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
        let ended = starts.recv_timeout(wait);
        assert_eq!(ended, Err(mpsc::RecvTimeoutError::Disconnected));
    }

    #[test]
    fn dropping_it_does_not_wait_for_the_work() {
        let (started, starts) = mpsc::channel();
        let (go, gate) = mpsc::channel::<()>();
        let (finished, finish) = mpsc::channel();
        let wait = Duration::from_secs(20);
        let worker = Worker::new(move |()| {
            started.send(()).unwrap();
            finished.send(gate.recv_timeout(wait).is_ok()).unwrap();
        });
        worker.request(());
        starts.recv_timeout(wait).unwrap();
        drop(worker);
        // Had the drop waited, the work would have given up by now.
        go.send(()).unwrap();
        assert_eq!(finish.recv_timeout(wait), Ok(true));
    }
}
