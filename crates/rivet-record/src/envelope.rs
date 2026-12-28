//! The envelope of a chip that comes nearest to how the loudness of a note develops.

/// What is this much quieter than the loudest is as good as silent, in decibels.
const FLOOR: f64 = -48.0;
/// How much louder a recording may be than its note, in decibels.
pub(crate) const ROOM: f64 = 3.0;

/// The settings of a voice's envelope. Notes start at once: how they swell is
/// part of the recording.
pub trait Envelope: Copy {
    /// Always as loud.
    const HELD: Self;

    /// The level some seconds after the start of a note, 0 to 1.
    fn level(self, seconds: f64) -> f64;

    /// Every envelope there is.
    fn all() -> impl Iterator<Item = Self>;
}

/// A level in decibels, of which 0 is that of 1.
pub fn decibels(level: f64) -> f64 {
    20.0 * level.max(1e-9).log10()
}

/// The envelope nearest to `loudness`, pairs of a time and a level. Up to
/// `free` the recording makes up for what it lacks, if that is not too much,
/// and from there on it is as loud as it was then.
pub(crate) fn nearest<E: Envelope>(loudness: &[(f64, f64)], free: f64) -> E {
    let wanted = below_loudest(loudness);
    let start = (E::HELD, f64::INFINITY);
    let (best, _) = E::all().fold(start, |best, envelope| {
        let nearer = distance(envelope, &wanted, free, best.1);
        nearer.map_or(best, |distance| (envelope, distance))
    });
    best
}

/// How far an envelope is from `wanted`, or nothing once that is no less than `limit`:
/// most are so from the first times on.
fn distance(envelope: impl Envelope, wanted: &[(f64, f64)], free: f64, limit: f64) -> Option<f64> {
    let own = |time| decibels(envelope.level(time)).max(FLOOR);
    let turn = wanted.partition_point(|w| w.0 < free).min(wanted.len() - 1);
    let gain = wanted[turn].1 - own(wanted[turn].0);
    let error = |(at, (time, level)): (usize, &(f64, f64))| {
        let lacks = level - own(*time);
        let off = if at < turn {
            (lacks - ROOM).max(0.0)
        } else {
            lacks - gain
        };
        // What is quiet matters less.
        off * off * 10f64.powf(level / 40.0)
    };
    let mut errors = wanted.iter().enumerate().map(error);
    let sum = errors.try_fold(0.0, |sum, error| {
        let sum = sum + error;
        (sum < limit).then_some(sum)
    })?;
    let distance = sum + 100.0 * (gain - ROOM).max(0.0).powi(2);
    (distance < limit).then_some(distance)
}

/// Times and levels with the levels in decibels, of which 0 is the loudest.
fn below_loudest(loudness: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let loudest = loudness.iter().fold(1e-9, |max: f64, l| max.max(l.1));
    let below = |(time, level): &(f64, f64)| (*time, decibels(level / loudest).max(FLOOR));
    loudness.iter().map(below).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Falls by so many decibels a second, until it is that much quieter.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Falling {
        speed: u32,
        depth: u32,
    }

    impl Envelope for Falling {
        const HELD: Falling = Falling { speed: 0, depth: 0 };

        fn level(self, seconds: f64) -> f64 {
            let fall = (f64::from(self.speed) * seconds).min(self.depth.into());
            10f64.powf(-fall / 20.0)
        }

        fn all() -> impl Iterator<Item = Falling> {
            (0..60).flat_map(|speed| (0..40).map(move |depth| Falling { speed, depth }))
        }
    }

    #[test]
    fn an_envelope_is_nearest_to_itself() {
        let own = Falling {
            speed: 20,
            depth: 18,
        };
        let times = (0..200).map(|i| f64::from(i) * 0.01);
        let loudness: Vec<(f64, f64)> = times.map(|t| (t, 500.0 * own.level(t))).collect();
        assert_eq!(nearest::<Falling>(&loudness, 0.1), own);
    }

    #[test]
    fn giving_up_early_finds_the_same_envelope() {
        // Swelling, falling in two parts, and one that no envelope has.
        let shapes: [fn(f64) -> f64; 3] = [
            |t| (-0.5 * t).exp() * (8.0 * t).min(1.0),
            |t| 0.7 * (-9.0 * t).exp() + 0.3 * (-0.4 * t).exp(),
            |t| 0.6 + 0.4 * (7.0 * t).sin(),
        ];
        for (shape, free) in shapes.iter().flat_map(|s| [(s, 0.03), (s, 0.3)]) {
            let times = (0..100).map(|i| f64::from(i) * 0.015);
            let loudness: Vec<(f64, f64)> = times.map(|t| (t, shape(t))).collect();
            let wanted = below_loudest(&loudness);
            let distance = |e: &Falling| distance(*e, &wanted, free, f64::INFINITY);
            let best = Falling::all().min_by(|a, b| {
                let [a, b] = [a, b].map(|e| distance(e).expect("no limit"));
                a.total_cmp(&b)
            });
            assert_eq!(Some(nearest(&loudness, free)), best);
        }
    }
}
