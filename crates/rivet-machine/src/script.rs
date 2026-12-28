//! Input scripts: which buttons the two pads hold, frame by frame.
//!
//! One entry per line, `<frame> <player> <buttons>`: from that frame on, the
//! player (1 or 2) holds exactly those buttons, joined by `+`, or `none`.
//! `#` starts a comment.
//!
//! ```
//! use rivet_machine::{Button, script::Script};
//!
//! let script = Script::parse("30 1 right+a # run\n90 1 none").unwrap();
//! assert!(script.pads(45)[0].held(Button::A));
//! assert!(!script.pads(90)[0].held(Button::Right));
//! ```

use crate::{Button, Pad};

/// What the pads hold over time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Script {
    /// Per player, `(frame, pad)` changes in frame order.
    changes: [Vec<(u32, Pad)>; 2],
}

/// Why a script could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptError {
    /// The line, counting from 1.
    pub line: usize,
    /// What is wrong with it.
    pub message: String,
}

impl std::fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ScriptError {}

impl Script {
    /// Reads a script. Entries may be in any order; of two entries for the
    /// same frame and player the later line wins.
    ///
    /// # Errors
    ///
    /// The first line that is not a valid entry.
    pub fn parse(text: &str) -> Result<Script, ScriptError> {
        let mut script = Script::default();
        for (index, line) in text.lines().enumerate() {
            let entry = line.split('#').next().unwrap_or_default().trim();
            if entry.is_empty() {
                continue;
            }
            let (frame, player, pad) = parse_entry(entry).map_err(|message| ScriptError {
                line: index + 1,
                message,
            })?;
            script.changes[player].push((frame, pad));
        }
        for changes in &mut script.changes {
            changes.sort_by_key(|&(frame, _)| frame);
        }
        Ok(script)
    }

    /// The pads during `frame`. Nothing is held before the first entry.
    pub fn pads(&self, frame: u32) -> [Pad; 2] {
        [0, 1].map(|player| {
            let changes = &self.changes[player];
            let after = changes.partition_point(|&(from, _)| from <= frame);
            after
                .checked_sub(1)
                .map_or_else(Pad::default, |i| changes[i].1)
        })
    }
}

/// The line that says that from `frame` on `player` (1 or 2) holds `pad`, as
/// [`Script::parse`] reads it.
pub fn entry(frame: u32, player: usize, pad: Pad) -> String {
    let held = Button::ALL.into_iter().filter(|&button| pad.held(button));
    let names: Vec<&str> = held.map(Button::name).collect();
    let buttons = if names.is_empty() {
        "none".to_owned()
    } else {
        names.join("+")
    };
    format!("{frame} {player} {buttons}")
}

/// An entry as `(frame, player index, pad)`.
fn parse_entry(entry: &str) -> Result<(u32, usize, Pad), String> {
    let mut words = entry.split_whitespace();
    let (Some(frame), Some(player), Some(buttons), None) =
        (words.next(), words.next(), words.next(), words.next())
    else {
        return Err("expected `<frame> <player> <buttons>`".into());
    };
    let frame = frame
        .parse()
        .map_err(|_| format!("`{frame}` is not a frame number"))?;
    let player = match player {
        "1" => 0,
        "2" => 1,
        _ => return Err(format!("`{player}` is not player 1 or 2")),
    };
    Ok((frame, player, parse_buttons(buttons)?))
}

fn parse_buttons(buttons: &str) -> Result<Pad, String> {
    let mut pad = Pad::default();
    if buttons != "none" {
        for name in buttons.split('+') {
            let button =
                Button::from_name(name).ok_or_else(|| format!("unknown button `{name}`"))?;
            pad.set(button, true);
        }
    }
    Ok(pad)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_hold_until_the_next_entry() {
        let script = Script::parse("# demo\n\n10 1 up+start\n5 2 b\n20 1 none\n").unwrap();
        assert_eq!(script.pads(4), [Pad::default(); 2]);
        assert_eq!(script.pads(5)[1], Pad(Button::B as u16));
        let both = Button::Up as u16 | Button::Start as u16;
        assert_eq!(script.pads(10)[0], Pad(both));
        assert_eq!(script.pads(19)[0], Pad(both));
        assert_eq!(script.pads(20)[0], Pad::default());
        assert_eq!(script.pads(u32::MAX)[1], Pad(Button::B as u16));
    }

    #[test]
    fn the_later_line_wins_a_frame() {
        let script = Script::parse("3 1 a\n3 1 c").unwrap();
        assert_eq!(script.pads(3)[0], Pad(Button::C as u16));
    }

    #[test]
    fn every_pad_can_be_written_and_read() {
        assert_eq!(entry(7, 1, Pad::default()), "7 1 none");
        for bits in 0..1 << Button::ALL.len() {
            let script = Script::parse(&entry(7, 2, Pad(bits))).unwrap();
            assert_eq!(script.pads(7), [Pad::default(), Pad(bits)]);
        }
    }

    #[test]
    fn errors_name_the_line() {
        for bad in [
            "x 1 a", "1 3 a", "1 1 z", "1 1", "1 1 a b", "1 1 a+", "-1 1 a",
        ] {
            let error = Script::parse(&format!("0 1 none\n{bad}")).unwrap_err();
            assert_eq!(error.line, 2, "{bad}");
            assert!(error.to_string().starts_with("line 2: "));
        }
    }
}
