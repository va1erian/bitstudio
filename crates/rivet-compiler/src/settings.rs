//! The settings of sounds, songs and instruments that are whole numbers. The
//! compiler checks them with these tables, and tools offer them from the same.

/// A setting that is a whole number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    /// Its name in a program.
    pub name: &'static str,
    /// The lowest value.
    pub low: i16,
    /// The highest value.
    pub high: i16,
    /// What it is when a program does not say.
    pub default: i16,
}

const fn field(name: &'static str, low: i16, high: i16, default: i16) -> Field {
    Field {
        name,
        low,
        high,
        default,
    }
}

/// The frames a step of a song lasts. A track without its own has the song's,
/// and a sound is quicker: see [`SOUND_SPEED`](crate::SOUND_SPEED).
pub const SPEED: Field = field("speed", 1, 60, 6);

/// How loud a track is.
pub const VOLUME: Field = field("volume", 0, 15, 12);

/// How the notes of an instrument are played: `decay` is the volume lost per
/// frame in quarters of a step, `slide` what the pitch rises per frame and
/// `vibrato` how far it swings, in sixteenths of a semitone. A track without
/// its own has its instrument's.
pub const MANNER: [Field; 3] = [
    field("decay", 0, 60, 0),
    field("slide", -256, 256, 0),
    field("vibrato", 0, 15, 0),
];

/// The settings of `fm`.
pub const FM: [Field; 2] = [field("algorithm", 0, 7, 0), field("feedback", 0, 7, 0)];

/// The settings of an `operator` of `fm`.
pub const OPERATOR: [Field; 9] = [
    field("attack", 0, 31, 31),
    field("decay", 0, 31, 0),
    field("sustain", 0, 15, 0),
    field("fade", 0, 31, 0),
    field("release", 0, 15, 8),
    field("level", 0, 127, 0),
    field("multiple", 0, 15, 1),
    field("detune", -3, 3, 0),
    field("scaling", 0, 3, 0),
];

/// The settings of a `wave` that is noise.
pub const ENVELOPE: [Field; 5] = [
    field("attack", 0, 15, 15),
    field("decay", 0, 7, 7),
    field("sustain", 0, 7, 7),
    field("fade", 0, 31, 0),
    field("release", 1, 31, 20),
];

/// The settings of any other `wave`, which also has an [`ENVELOPE`]. `cycles`
/// cannot be 3, and `repeat` not more than there are waves.
pub const SWEEP: [Field; 3] = [
    field("cycles", 1, 4, 1),
    field("sweep", 1, 255, 4),
    field("repeat", 1, crate::instruments::MAX_SWEEP as i16, 1),
];
