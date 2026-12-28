//! From the text of a figure to its parts and movements.

use super::{Figure, Held, MAX_MOVES, MAX_PARTS, MAX_POSES, Move, Part, Pose};
use crate::Error;
use crate::text::{Read, length, name, number, split_comment};

const PART: &str = "a part is written `part head models/head.mesh 0 1.5 0 on=body`, or without \
                    a file if it is only a place";
const MOVE: &str = "a movement is written `move walk`, or `move fall once`";

pub(super) fn figure(text: &str) -> Result<Figure, Error> {
    let mut figure = Figure::default();
    let mut last = 0;
    for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        last = index + 1;
        let read = figure.line(last, split_comment(line).0);
        read.map_err(|message| Error {
            line: last,
            message,
        })?;
    }
    let empty = figure.moves.iter().find(|one| one.poses.is_empty());
    let missing = match empty {
        Some(one) => Some((one.line, format!("`{}` has no pose", one.name))),
        None if figure.parts.is_empty() => Some((last, "a figure has at least one part".into())),
        None if figure.moves.is_empty() && figure.others.is_empty() => {
            let message = "a figure has at least one movement, if only `move stand` and `pose 60`";
            Some((last, message.into()))
        }
        None => None,
    };
    match missing {
        Some((line, message)) => Err(Error { line, message }),
        None => Ok(figure),
    }
}

impl Figure {
    fn line(&mut self, number: usize, line: &str) -> Read<()> {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [] => Ok(()),
            ["part", rest @ ..] => self.part(number, rest),
            ["move", rest @ ..] => self.movement(number, rest),
            ["pose", rest @ ..] => self.pose(rest),
            ["moves", path] => {
                self.others.push(((*path).to_owned(), number));
                Ok(())
            }
            ["moves", ..] => {
                Err("movements of another file are written `moves models/other.figure`".into())
            }
            [other, ..] => Err(format!(
                "`{other}` is unknown; a line begins with `part`, `move`, `pose` or `moves`"
            )),
        }
    }

    fn part(&mut self, line: usize, words: &[&str]) -> Read<()> {
        let (on, words) = match words {
            [words @ .., last] if last.starts_with("on=") => (last.strip_prefix("on="), words),
            _ => (None, words),
        };
        let (name, mesh, at) = match words {
            [name, x, y, z] => (name, None, [x, y, z]),
            [name, mesh, x, y, z] => (name, Some((*mesh).to_owned()), [x, y, z]),
            _ => return Err(PART.into()),
        };
        let name = self::name(name)?;
        let [x, y, z] = at.map(|word| length(word));
        let at = [x?, y?, z?];
        if self.find(&name).is_ok() {
            return Err(format!("there are two parts `{name}`"));
        }
        if self.parts.len() == MAX_PARTS {
            return Err(format!("a figure has at most {MAX_PARTS} parts"));
        }
        self.parts.push(Part {
            name,
            mesh,
            at,
            on: on.map(|on| self.find(on)).transpose()?,
            line,
        });
        Ok(())
    }

    fn find(&self, name: &str) -> Read<usize> {
        let found = self.parts.iter().position(|part| part.name == name);
        found.ok_or_else(|| format!("there is no part `{name}` above"))
    }

    fn movement(&mut self, line: usize, words: &[&str]) -> Read<()> {
        let (name, once) = match words {
            [name] => (name, false),
            [name, "once"] => (name, true),
            _ => return Err(MOVE.into()),
        };
        let name = self::name(name)?;
        if self.moves.iter().any(|one| one.name == name) {
            return Err(format!("there are two movements `{name}`"));
        }
        if self.moves.len() == MAX_MOVES {
            return Err(format!("a figure has at most {MAX_MOVES} movements"));
        }
        self.moves.push(Move {
            name,
            once,
            poses: Vec::new(),
            line,
        });
        Ok(())
    }

    fn pose(&mut self, words: &[&str]) -> Read<()> {
        let [ticks, words @ ..] = words else {
            return Err("a pose is written `pose 4 arm=0,30,0`".into());
        };
        let held = ticks.parse().ok().filter(|ticks| *ticks > 0);
        let ticks = held.ok_or_else(|| {
            format!("`{ticks}` is no time for a pose, which is 1 to 255 ticks of a 60th second")
        })?;
        let mut parts: Vec<(usize, Held)> = Vec::new();
        for word in words {
            let (name, how) = word.split_once('=').ok_or_else(|| {
                format!("`{word}` is unknown; a pose has parts, like `arm=0,30,0` or `lamp=off`")
            })?;
            let part = self.find(name)?;
            if parts.iter().any(|(known, _)| *known == part) {
                return Err(format!("the pose has `{name}` twice"));
            }
            parts.push((part, self::held(how)?));
        }
        let one = self.moves.last_mut();
        let one = one.ok_or("a pose belongs to a movement; write `move stand` above")?;
        if one.poses.len() == MAX_POSES {
            return Err(format!("a movement has at most {MAX_POSES} poses"));
        }
        one.poses.push(Pose { ticks, parts });
        Ok(())
    }
}

fn held(text: &str) -> Read<Held> {
    if text == "off" {
        return Ok(Held::Off);
    }
    let words: Vec<&str> = text.split(',').collect();
    let (turn, by) = match words[..] {
        [yaw, pitch, roll] => ([yaw, pitch, roll], ["0"; 3]),
        [yaw, pitch, roll, x, y, z] => ([yaw, pitch, roll], [x, y, z]),
        _ => {
            return Err(format!(
                "`{text}` is no turn; it is `yaw,pitch,roll`, or `yaw,pitch,roll,x,y,z`"
            ));
        }
    };
    let [yaw, pitch, roll] = turn.map(degrees);
    let [x, y, z] = by.map(length);
    Ok(Held::Turned {
        turn: [yaw?, pitch?, roll?],
        by: [x?, y?, z?],
    })
}

/// An angle as `Turn` has it.
fn degrees(word: &str) -> Read<u16> {
    let value = number(word)?;
    if value.abs() <= 360.0 {
        return Ok((value / 360.0 * 65536.0).round() as i32 as u16);
    }
    Err(format!(
        "`{word}` is no turn of a part; they go from -360 to 360 degrees"
    ))
}
