//! Turning the queued 48 kHz sound into the device's rate.

use super::queue::Queue;
use crate::SAMPLE_RATE;
use std::sync::Arc;

/// The samples the queue is steered towards: 50 ms.
pub(super) const TARGET: usize = SAMPLE_RATE as usize / 20;

/// The most the playback speed is bent to keep the queue at [`TARGET`]; the
/// game and the audio device run on different clocks.
const MAX_BEND: f64 = 0.005;

/// Reads the queue at the device's pace, interpolating linearly.
pub(super) struct Resampler {
    queue: Arc<Queue>,
    /// Source samples per device sample.
    step: f64,
    /// Position between `from` and `to`, 0..1.
    position: f64,
    from: [f32; 2],
    to: [f32; 2],
}

impl Resampler {
    pub(super) fn new(queue: Arc<Queue>, device_rate: u32) -> Self {
        Resampler {
            queue,
            step: f64::from(SAMPLE_RATE) / f64::from(device_rate.max(1)),
            position: 0.0,
            from: [0.0; 2],
            to: [0.0; 2],
        }
    }

    /// The next device sample; silence when the queue runs dry.
    pub(super) fn next_sample(&mut self) -> [f32; 2] {
        let error = (self.queue.len() as f64 - TARGET as f64) / TARGET as f64;
        self.position += self.step * (1.0 + MAX_BEND * error.clamp(-1.0, 1.0));
        while self.position >= 1.0 {
            self.position -= 1.0;
            self.from = self.to;
            self.to = self.queue.pop().unwrap_or_default();
        }
        let weight = self.position as f32;
        [0, 1].map(|c| self.from[c] + (self.to[c] - self.from[c]) * weight)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many source samples `outputs` device samples use up.
    fn consumed(device_rate: u32, queued: usize, outputs: usize) -> usize {
        let queue = Arc::new(Queue::new(queued));
        queue.push(&vec![[0.25; 2]; queued]);
        let mut resampler = Resampler::new(queue.clone(), device_rate);
        for _ in 0..outputs {
            resampler.next_sample();
        }
        queued - queue.len()
    }

    #[test]
    fn follows_the_device_rate() {
        let taken = consumed(24_000, TARGET * 2, 100);
        assert!((199..=202).contains(&taken), "{taken}");
    }

    #[test]
    fn speeds_up_when_full_and_slows_down_when_empty() {
        assert!(consumed(48_000, TARGET * 3, 1000) > 1000);
        assert!(consumed(48_000, TARGET / 2, 1000) < 1000);
    }

    #[test]
    fn an_empty_queue_is_silent() {
        let mut resampler = Resampler::new(Arc::new(Queue::new(4)), 44_100);
        assert_eq!(resampler.next_sample(), [0.0; 2]);
    }
}
