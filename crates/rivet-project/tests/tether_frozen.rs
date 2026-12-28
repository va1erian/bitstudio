//! The movement of the robot of `examples/tether` stays as people have played it.

use std::fs;
use std::path::Path;

const SOURCES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/tether/src");
/// The numbers of the movement: the file, the name and the value of each. Every level was
/// built and measured with them, and every list of buttons and every par goes with them.
const FROZEN: [(&str, &str, &str); 25] = [
    ("robot", "RUN", "2.4"),
    ("robot", "PUSH", "0.3"),
    ("robot", "DRIFT", "0.16"),
    ("robot", "PUMP", "0.1"),
    ("robot", "GRAVITY", "0.22"),
    ("robot", "JUMP", "-4.7"),
    ("robot", "LEAP", "-2.6"),
    ("robot", "FASTEST", "6.5"),
    ("robot", "LATE", "6"),
    ("robot", "EARLY", "6"),
    ("robot", "ROUND", "5"),
    ("robot", "DAZED", "16"),
    ("robot", "HAND", "10.0"),
    ("cable", "REACH", "148.0"),
    ("cable", "STEP_LONG", "3.5"),
    ("cable", "GRAZE", "3"),
    ("cable", "SHORTEST", "10.0"),
    ("cable", "LONGEST", "160.0"),
    ("cable", "REEL_IN", "1.8"),
    ("cable", "REEL_OUT", "2.4"),
    ("cable", "YANK", "0.3"),
    ("cable", "YANKING", "3.0"),
    ("cable", "HASTE", "8"),
    ("cable", "CLAW", "7"),
    ("cable", "PART", "0.00390625"),
];

/// The constants of a source file that are a plain number.
fn numbers(file: &str) -> Vec<(String, String)> {
    let path = Path::new(SOURCES).join(file).with_extension("rv");
    let source = fs::read_to_string(path).expect("a source");
    let constants = source.lines().filter_map(|line| line.strip_prefix("let "));
    let parts = constants.filter_map(|line| line.strip_suffix(';')?.split_once(" = "));
    let plain = parts.filter(|(_, value)| value.parse::<f64>().is_ok());
    let name = |typed: &str| typed.split(':').next().unwrap_or(typed).to_owned();
    plain
        .map(|(typed, value)| (name(typed), value.to_owned()))
        .collect()
}

#[test]
fn the_movement_is_frozen() {
    for file in ["robot", "cable"] {
        let frozen = FROZEN.iter().filter(|(of, _, _)| *of == file);
        let frozen: Vec<_> = frozen
            .map(|(_, name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        assert_eq!(
            numbers(file),
            frozen,
            "a number of {file}.rv has changed: every level, list of buttons and par of the game goes with it"
        );
    }
}
