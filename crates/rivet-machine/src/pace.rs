//! Keeping to 60 frames a second.

use rivet_files::time::{Duration, Instant};

/// Frames per second.
const RATE: u64 = 60;

/// Lateness beyond which the missed frames are forgotten, not caught up.
const PATIENCE: Duration = Duration::from_millis(100);

/// Schedules frames on a clock. Deadlines are counted from the start, so
/// rounding and oversleeping do not accumulate.
pub struct Pacer {
    start: Instant,
    frames: u64,
}

impl Pacer {
    /// Starts counting frames at `start`.
    pub fn new(start: Instant) -> Self {
        Pacer { start, frames: 0 }
    }

    /// Called after a frame: how long to sleep before the next.
    pub fn wait(&mut self, now: Instant) -> Duration {
        self.frames += 1;
        let deadline = self.start + Duration::from_nanos(self.frames * 1_000_000_000 / RATE);
        if now.saturating_duration_since(deadline) > PATIENCE {
            *self = Pacer::new(now);
        }
        deadline.saturating_duration_since(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_holds_sixty_frames() {
        let start = Instant::now();
        let mut pacer = Pacer::new(start);
        let mut now = start;
        for _ in 0..600 {
            now += pacer.wait(now);
            now += Duration::from_millis(1); // the next frame's work
        }
        assert_eq!(now - start, Duration::from_millis(10_001));
    }

    #[test]
    fn a_long_stall_is_not_caught_up() {
        let start = Instant::now();
        let mut pacer = Pacer::new(start);
        let late = start + Duration::from_secs(5);
        assert_eq!(pacer.wait(late), Duration::ZERO);
        assert_eq!(pacer.wait(late), Duration::from_nanos(16_666_666));
    }
}
