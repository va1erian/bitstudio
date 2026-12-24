//! Carrying sound from the game loop to the audio callback without locks.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// A fixed ring of stereo samples for one producer and one consumer.
pub(super) struct Queue {
    /// Each slot holds the bits of a left and a right sample.
    slots: Box<[AtomicU64]>,
    /// Samples ever taken.
    head: AtomicUsize,
    /// Samples ever put in.
    tail: AtomicUsize,
    /// How many samples should be waiting.
    target: AtomicUsize,
    /// How often there was none when one was wanted.
    missing: AtomicUsize,
}

impl Queue {
    pub(super) fn new(capacity: usize, target: usize) -> Self {
        Queue {
            slots: (0..capacity).map(|_| AtomicU64::new(0)).collect(),
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            target: AtomicUsize::new(target.max(1)),
            missing: AtomicUsize::new(0),
        }
    }

    /// The samples waiting.
    pub(super) fn len(&self) -> usize {
        let head = self.head.load(Ordering::Acquire);
        self.tail.load(Ordering::Acquire).wrapping_sub(head)
    }

    pub(super) fn target(&self) -> usize {
        self.target.load(Ordering::Relaxed)
    }

    pub(super) fn set_target(&self, target: usize) {
        self.target.store(target.max(1), Ordering::Relaxed);
    }

    pub(super) fn missing(&self) -> usize {
        self.missing.load(Ordering::Relaxed)
    }

    /// Adds what fits and drops the rest. Only the producer may call this.
    pub(super) fn push(&self, samples: &[[f32; 2]]) {
        let tail = self.tail.load(Ordering::Relaxed);
        let free = self.slots.len() - tail.wrapping_sub(self.head.load(Ordering::Acquire));
        let count = samples.len().min(free);
        for (offset, &[left, right]) in samples[..count].iter().enumerate() {
            let bits = u64::from(left.to_bits()) << 32 | u64::from(right.to_bits());
            self.slot(tail.wrapping_add(offset))
                .store(bits, Ordering::Relaxed);
        }
        self.tail.store(tail.wrapping_add(count), Ordering::Release);
    }

    /// Takes the oldest sample. Only the consumer may call this.
    pub(super) fn pop(&self) -> Option<[f32; 2]> {
        let head = self.head.load(Ordering::Relaxed);
        if head == self.tail.load(Ordering::Acquire) {
            self.missing.fetch_add(1, Ordering::Relaxed);
            return None;
        }
        let bits = self.slot(head).load(Ordering::Relaxed);
        self.head.store(head.wrapping_add(1), Ordering::Release);
        Some([
            f32::from_bits((bits >> 32) as u32),
            f32::from_bits(bits as u32),
        ])
    }

    fn slot(&self, index: usize) -> &AtomicU64 {
        &self.slots[index % self.slots.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_order_and_drops_the_excess() {
        let queue = Queue::new(3, 1);
        queue.push(&[[1.0, -1.0], [2.0, -2.0]]);
        assert_eq!(queue.pop(), Some([1.0, -1.0]));
        queue.push(&[[3.0, 0.0], [4.0, 0.0], [5.0, 0.0]]);
        assert_eq!(queue.len(), 3);
        for left in [2.0, 3.0, 4.0] {
            assert_eq!(queue.pop().map(|s| s[0]), Some(left));
        }
        assert_eq!((queue.pop(), queue.missing()), (None, 1));
    }

    #[test]
    fn crosses_threads_intact() {
        let queue = Queue::new(64, 32);
        std::thread::scope(|scope| {
            scope.spawn(|| {
                for i in 0..10_000 {
                    while queue.len() == 64 {
                        std::thread::yield_now();
                    }
                    queue.push(&[[i as f32, -(i as f32)]]);
                }
            });
            for i in 0..10_000 {
                let sample = loop {
                    if let Some(sample) = queue.pop() {
                        break sample;
                    }
                    std::thread::yield_now();
                };
                assert_eq!(sample, [i as f32, -(i as f32)]);
            }
        });
    }
}
