//! Waiting until typing pauses. Time is passed in, so tests need no clock.

use rivet_files::time::{Duration, Instant};

/// Fires once, `delay` after the last change.
#[derive(Debug)]
pub struct Debounce {
    delay: Duration,
    due: Option<Instant>,
}

impl Debounce {
    /// Waits `delay` after a change.
    pub fn new(delay: Duration) -> Debounce {
        Debounce { delay, due: None }
    }

    /// Something changed at `now`.
    pub fn touch(&mut self, now: Instant) {
        self.due = Some(now + self.delay);
    }

    /// Whether the pause is over; true once per burst of changes.
    pub fn fire(&mut self, now: Instant) -> bool {
        let due = self.due.is_some_and(|due| now >= due);
        if due {
            self.due = None;
        }
        due
    }

    /// Whether a change is still waiting.
    pub fn pending(&self) -> bool {
        self.due.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fires_once_after_the_last_change() {
        let start = Instant::now();
        let ms = Duration::from_millis;
        let mut wait = Debounce::new(ms(300));
        wait.touch(start);
        wait.touch(start + ms(200));
        assert!(!wait.fire(start + ms(400)));
        assert!(wait.pending());
        assert!(wait.fire(start + ms(500)));
        assert!(!wait.fire(start + ms(900)));
    }
}
