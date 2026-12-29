//! The pages of the guide about words that no source declares.

use super::Destination;
use crate::model::guide::pages;

const LANGUAGE: &str = "docs/language.md";
const KEYWORDS: &str = "docs/keywords.md";

/// The settings that only instruments have.
const INSTRUMENT_SETTINGS: [&str; 12] = [
    "algorithm",
    "attack",
    "detune",
    "fade",
    "feedback",
    "level",
    "multiple",
    "noise",
    "note",
    "release",
    "scaling",
    "sustain",
];

fn at(path: &str, heading: &str) -> Option<Destination> {
    let page = pages().find(|page| page.path == path)?;
    let heading = heading.to_owned();
    Some(Destination::Guide { page, heading })
}

/// The documentation of a keyword.
pub(super) fn keyword(word: &str) -> Option<Destination> {
    at(KEYWORDS, word)
}

/// The documentation of a type, an object or a function of the compiler.
pub(super) fn word(word: &str) -> Option<Destination> {
    let heading = match word {
        "bool" | "u8" | "u16" | "i16" | "i32" | "fix" | "text" | "tile" | "blank" | "color" => {
            "values"
        }
        "Entity" | "spawn" => "entities",
        "image" | "tiles" | "map" | "stage" | "picture" => "assets",
        "sound" | "music" => "sound",
        "gradient" | "wave" => "lines-with-a-colour-or-a-scroll-of-their-own",
        "spotlight" => "a-light-in-the-dark",
        "script" => "scripts",
        "front" | "back" | "screen" => "the-screen",
        "canvas" => "the-canvas",
        "save" => "saved-games",
        "pad" | "pad2" => "input",
        "things" | "near" | "again" | "always" => "things-in-a-level",
        "target" => "the-machine",
        "mesh" => "meshes",
        "figure" | "movement" => "figures",
        "texture" => "textures-and-boards",
        "space" | "camera" => "the-camera-and-the-light",
        "level" => "levels",
        "vec" => "places-and-ways",
        _ => return None,
    };
    at(LANGUAGE, heading)
}

/// The documentation of what every value of a type has after a dot. `of` is the
/// type, if it is known.
pub(super) fn member(of: Option<&str>, word: &str) -> Option<Destination> {
    let heading = match (of, word) {
        (Some("text"), "width") => "letters-of-their-own-width",
        (Some("text"), "len" | "at") => "the-screen",
        (Some("gradient"), "height") => "lines-with-a-colour-or-a-scroll-of-their-own",
        (_, "abs" | "min" | "max" | "clamp") => "values",
        (Some("vec"), "x" | "y" | "z")
        | (_, "dot" | "cross" | "length" | "normal" | "yaw" | "pitch" | "turned") => {
            "places-and-ways"
        }
        (_, "has" | "add" | "remove" | "alive" | "despawn") => "entities",
        (_, "over" | "flip_x" | "flip_y") => "the-screen",
        (_, "len") => "constants-and-variables",
        (_, "at" | "from" | "width" | "height" | "frames") => "assets",
        _ => return None,
    };
    at(LANGUAGE, heading)
}

/// The documentation of a setting of a sound file.
pub(super) fn setting(word: &str) -> Option<Destination> {
    if INSTRUMENT_SETTINGS.contains(&word) {
        at(LANGUAGE, "your-own-instruments")
    } else {
        at(LANGUAGE, "sound")
    }
}
