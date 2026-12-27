//! Writes a level as a person would have.

use super::read::{Said, said};
use super::{Level, Line, MeshFile, Note, PARTS, Piece, Placed, Setting, What};
use crate::text::{WHITE, split_comment};

impl Level {
    /// The text of the level's file. Lines that say what they said when they were read are as
    /// they were then.
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for line in &self.settings {
            let new = || setting(line.what);
            self.line(&mut text, &line.note, Said::Setting(line.what), new);
        }
        for line in &self.meshes {
            let MeshFile { name, path } = &line.what;
            let new = || format!("mesh {name} {path}");
            self.line(&mut text, &line.note, Said::Mesh(line.what.clone()), new);
        }
        for line in &self.placed {
            let new = || self.placed(line);
            self.line(&mut text, &line.note, Said::Placed(line.what.clone()), new);
        }
        push(&mut text, &self.end);
        text
    }

    /// Adds a line: the old one if it says the same, and otherwise a new one with the old
    /// comment.
    fn line(&self, text: &mut String, note: &Note, says: Said, new: impl FnOnce() -> String) {
        push(text, &note.above);
        let (content, comment) = split_comment(&note.written);
        if said(content, &self.meshes).is_ok_and(|said| said == says) {
            text.push_str(&note.written);
        } else {
            text.push_str(&new());
            text.push_str(comment);
        }
        text.push('\n');
    }

    fn placed(&self, line: &Line<Placed>) -> String {
        let [x, y, z] = line.what.at.map(number);
        match &line.what.what {
            What::Thing(spec) => format!("thing {} {x} {y} {z}{}", spec.kind, spec.rest()),
            What::Piece(piece) => {
                let mesh = self.meshes.get(piece.mesh);
                let name = mesh.map_or("", |mesh| &mesh.what.name);
                format!("put {name} {x} {y} {z}{}", surface(piece))
            }
        }
    }
}

fn push(text: &mut String, lines: &[String]) {
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
}

fn setting(setting: Setting) -> String {
    match setting {
        Setting::Light(light) => {
            let [x, y, z] = light.way.map(number);
            format!(
                "light {x} {y} {z} {} {}",
                hex(light.color),
                hex(light.shade)
            )
        }
        Setting::Fog([from, to]) => format!("fog {} {}", number(from), number(to)),
        Setting::Backdrop(color) => format!("backdrop {}", hex(color)),
        Setting::Near(near) => format!("near {}", number(near)),
    }
}

/// What stands behind the place of a mesh, with the space ahead of it.
fn surface(piece: &Piece) -> String {
    let mut text = String::new();
    for (name, angle) in ["yaw", "pitch", "roll"].iter().zip(piece.turn) {
        if angle != 0 {
            text.push_str(&format!(" {name}={angle}"));
        }
    }
    if piece.tint != WHITE {
        text.push_str(&format!(" tint={}", hex(piece.tint)));
    }
    if piece.behind != 0 {
        text.push_str(&format!(" behind={}", number(piece.behind)));
    }
    if let Some(name) = &piece.name {
        text.push_str(&format!(" name={name}"));
    }
    if let Some(word) = piece.presence.word() {
        text.push_str(&format!(" {word}"));
    }
    text
}

/// A number of [`PARTS`] as units, without a dot if it needs none.
fn number(parts: i32) -> String {
    let sign = if parts < 0 { "-" } else { "" };
    let (whole, rest) = (parts.abs() / PARTS, parts.abs() % PARTS);
    let digits = format!("{sign}{whole}.{rest:03}");
    digits
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}
