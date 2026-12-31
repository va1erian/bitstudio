//! Reads the lines of a level.

use rivet_assets::{ThingSpec, words};

use super::{
    Far, Level, Light, Line, MAX_BEHIND, MAX_PLACE, MAX_PLACED, MAX_SIGHT, MeshFile, PARTS, Piece,
    Placed, Presence, Setting, What,
};
use crate::Error;
use crate::note::Note;
use crate::text::{self, Read, color, name, split_comment};

/// The most meshes with names in a level: as many as a program has.
const MAX_MESHES: usize = rivet_mir::space::MAX_COUNT;

/// What a line of a level says.
#[derive(PartialEq)]
pub(super) enum Said {
    Setting(Setting),
    Mesh(MeshFile),
    Placed(Placed),
}

impl Level {
    /// Reads the text of a `.level` file.
    ///
    /// # Errors
    ///
    /// The first line that is wrong.
    pub fn parse(text: &str) -> Result<Level, Error> {
        let mut level = Level::default();
        // Comments and blank lines that wait for the line they stand above.
        let mut above = Vec::new();
        for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let number = index + 1;
            let content = split_comment(line).0;
            if content.is_empty() {
                above.push(line.to_owned());
                continue;
            }
            let note = Note {
                above: std::mem::take(&mut above),
                written: line.to_owned(),
                number,
            };
            let read = said(content, &level.meshes).and_then(|said| level.add(said, note));
            read.map_err(|message| Error {
                line: number,
                message,
            })?;
        }
        level.end = above;
        Ok(level)
    }

    /// Adds a line that was read.
    fn add(&mut self, said: Said, note: Note) -> Read<()> {
        match said {
            Said::Setting(what) => {
                let kind = std::mem::discriminant(&what);
                let mut known = self.settings.iter();
                if known.any(|line| std::mem::discriminant(&line.what) == kind) {
                    return Err("this is there twice".into());
                }
                self.settings.push(Line { what, note });
            }
            Said::Mesh(what) => {
                if self.meshes.iter().any(|line| line.what.name == what.name) {
                    return Err(format!("there are two meshes `{}`", what.name));
                }
                if self.meshes.len() == MAX_MESHES {
                    return Err(format!("a level has at most {MAX_MESHES} meshes"));
                }
                self.meshes.push(Line { what, note });
            }
            Said::Placed(what) => {
                let (count, kind) = match what.what {
                    What::Piece(_) => (self.pieces().count(), "`put`"),
                    What::Thing(_) => (self.things().count(), "`thing`"),
                };
                if count == MAX_PLACED {
                    return Err(format!(
                        "a level has at most {MAX_PLACED} lines with {kind}"
                    ));
                }
                self.placed.push(Line { what, note });
            }
        }
        Ok(())
    }
}

/// Reads a line without its comment, in a level that has `meshes`.
pub(super) fn said(line: &str, meshes: &[Line<MeshFile>]) -> Read<Said> {
    let words = words(line);
    match words.as_slice() {
        ["light", rest @ ..] => light(rest).map(Said::Setting),
        ["fog", rest @ ..] => fog(rest).map(Said::Setting),
        ["backdrop", rest @ ..] => backdrop(rest).map(Said::Setting),
        ["near", rest @ ..] => near(rest).map(Said::Setting),
        ["mesh", rest @ ..] => mesh(rest).map(Said::Mesh),
        ["put", rest @ ..] => put(rest, meshes).map(Said::Placed),
        ["thing", rest @ ..] => thing(rest).map(Said::Placed),
        [other, ..] => Err(format!(
            "`{other}` is unknown; a line begins with `mesh`, `put`, `thing`, `light`, `fog`, \
             `backdrop` or `near`"
        )),
        [] => Err("there is nothing on the line".into()),
    }
}

fn light(words: &[&str]) -> Read<Setting> {
    let [x, y, z, light, shade] = words else {
        return Err("light is written `light 0.5 -1 0.5 #ffffff #404060`".into());
    };
    let way = [towards(x)?, towards(y)?, towards(z)?];
    if way == [0; 3] {
        return Err("light goes some way; all three numbers are 0".into());
    }
    let (color, shade) = (color(light)?, color(shade)?);
    Ok(Setting::Light(Light { way, color, shade }))
}

fn fog(words: &[&str]) -> Read<Setting> {
    let [from, to] = words else {
        return Err("fog is written `fog 5 20`: where it begins, and where nothing is seen".into());
    };
    let (from, to) = (sight(from)?, sight(to)?);
    if from > to {
        return Err("fog begins before nothing is seen: write the smaller number first".into());
    }
    Ok(Setting::Fog([from, to]))
}

fn backdrop(words: &[&str]) -> Read<Setting> {
    let [word] = words else {
        return Err("the backdrop is written `backdrop #203050`".into());
    };
    color(word).map(Setting::Backdrop)
}

fn near(words: &[&str]) -> Read<Setting> {
    let [word] = words else {
        return Err("how far things live is written `near 40`".into());
    };
    sight(word).map(Setting::Near)
}

fn mesh(words: &[&str]) -> Read<MeshFile> {
    let (name, path, far) = match words {
        [name, path] => (name, path, None),
        [name, path, "beyond", from, other] => {
            let far = Far {
                from: sight(from)?,
                path: (*other).to_owned(),
            };
            (name, path, Some(far))
        }
        _ => {
            return Err(
                "a mesh is written `mesh crate models/crate.mesh`, or with `beyond 20 \
                 models/crate_far.mesh` after it for one that is far away"
                    .into(),
            );
        }
    };
    let name = self::name(name)?;
    let path = (*path).to_owned();
    Ok(MeshFile { name, path, far })
}

fn put(words: &[&str], meshes: &[Line<MeshFile>]) -> Read<Placed> {
    let [name, x, y, z, rest @ ..] = words else {
        return Err("a mesh is put somewhere with `put crate 1 0 -2.5`".into());
    };
    let at = [place(x)?, place(y)?, place(z)?];
    let found = meshes.iter().position(|line| line.what.name == *name);
    let mesh = found.ok_or_else(|| format!("there is no mesh `{name}` above"))?;
    let mut piece = Piece::new(mesh);
    let mut known = Vec::new();
    for word in rest {
        let name = word.split_once('=').map_or(*word, |(name, _)| name);
        if known.contains(&name) {
            return Err(format!("`{name}` is there twice"));
        }
        known.push(name);
        surface(&mut piece, word)?;
    }
    let what = What::Piece(piece);
    Ok(Placed { what, at })
}

/// One of the words behind the place of a mesh.
fn surface(piece: &mut Piece, word: &str) -> Read<()> {
    match word.split_once('=') {
        Some(("yaw", value)) => piece.turn[0] = angle(value)?,
        Some(("pitch", value)) => piece.turn[1] = angle(value)?,
        Some(("roll", value)) => piece.turn[2] = angle(value)?,
        Some(("tint", value)) => piece.tint = color(value)?,
        Some(("name", value)) => piece.name = Some(name(value)?),
        Some(("behind", value)) => {
            let behind = part(value)?;
            if !(0..=MAX_BEHIND).contains(&behind) {
                return Err(format!("`behind` goes from 0 to {}", MAX_BEHIND / PARTS));
            }
            piece.behind = behind;
        }
        None if let Some(presence) = presence(word) => {
            if piece.presence != Presence::Solid {
                return Err("a mesh is a `ghost` or `hidden`, and not both".into());
            }
            piece.presence = presence;
        }
        _ => {
            return Err(format!(
                "`{word}` is unknown; a mesh has `yaw=`, `pitch=`, `roll=`, `tint=`, `behind=`, \
                 `name=`, `ghost` and `hidden`"
            ));
        }
    }
    Ok(())
}

fn presence(word: &str) -> Option<Presence> {
    let all = [Presence::Ghost, Presence::Hidden];
    all.into_iter().find(|kind| kind.word() == Some(word))
}

fn thing(words: &[&str]) -> Read<Placed> {
    let [kind, x, y, z, rest @ ..] = words else {
        return Err("a thing is written `thing gem 1 0.5 -2`".into());
    };
    let at = [place(x)?, place(y)?, place(z)?];
    let what = What::Thing(ThingSpec::parse(kind, rest)?);
    Ok(Placed { what, at })
}

fn angle(word: &str) -> Read<u16> {
    let message = || format!("`{word}` is no turn; they go from 0 to 65535, a quarter being 16384");
    word.parse().map_err(|_| message())
}

fn place(word: &str) -> Read<i32> {
    let value = part(word)?;
    let inside = (-MAX_PLACE..=MAX_PLACE).contains(&value);
    inside.then_some(value).ok_or_else(|| {
        let most = MAX_PLACE / PARTS;
        format!("`{word}` is too far; a level goes from -{most} to {most}")
    })
}

/// One of the three numbers of a way. Only how they compare counts, but a program has to count
/// so far.
fn towards(word: &str) -> Read<i32> {
    let value = part(word)?;
    let inside = (-MAX_PLACE..=MAX_PLACE).contains(&value);
    inside.then_some(value).ok_or_else(|| {
        let most = MAX_PLACE / PARTS;
        format!("`{word}` is too much; the way of light has numbers from -{most} to {most}")
    })
}

fn sight(word: &str) -> Read<i32> {
    let value = part(word)?;
    let inside = (0..=MAX_SIGHT).contains(&value);
    let most = MAX_SIGHT / PARTS;
    let message = || format!("`{word}` is no distance from 0 to {most}");
    inside.then_some(value).ok_or_else(message)
}

/// A number, in [`PARTS`]. A very large one is the largest there is, which every limit is
/// far below.
fn part(word: &str) -> Read<i32> {
    let value = text::number(word)?;
    if value.is_nan() {
        return Err(format!("`{word}` is not a number"));
    }
    Ok((value * f64::from(PARTS)).round() as i32)
}
