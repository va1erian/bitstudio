//! Writes a level as a person would have.

use super::read::{Said, said};
use super::{Level, Line, MeshFile, PARTS, Piece, Placed, Setting, What};
use crate::note::{Note, push};
use crate::text::{WHITE, hex, short};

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
            let new = || mesh(&line.what);
            self.line(&mut text, &line.note, Said::Mesh(line.what.clone()), new);
        }
        for line in &self.placed {
            let new = || self.placed(line);
            self.line(&mut text, &line.note, Said::Placed(line.what.clone()), new);
        }
        push(&mut text, &self.end);
        text
    }

    fn line(&self, text: &mut String, note: &Note, says: Said, new: impl FnOnce() -> String) {
        let the_same = |line: &str| said(line, &self.meshes).is_ok_and(|said| said == says);
        note.write(text, the_same, new);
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

fn mesh(MeshFile { name, path, far }: &MeshFile) -> String {
    match far {
        None => format!("mesh {name} {path}"),
        Some(far) => format!(
            "mesh {name} {path} beyond {} {}",
            number(far.from),
            far.path
        ),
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
    short(&format!("{sign}{whole}.{rest:03}"))
}
