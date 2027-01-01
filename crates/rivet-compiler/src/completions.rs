//! The words that tools offer when they complete code, and in which kind of project each is.

use rivet_mir::{HalOp, Kind};

/// A suggestion for tools that complete code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completion {
    /// What is before the dot; empty for free-standing words.
    pub owner: &'static str,
    /// The word.
    pub word: &'static str,
    /// A signature or a short explanation.
    pub detail: &'static str,
    /// The kind of project it is in, unless it is in both.
    pub kind: Option<Kind>,
    /// The operation that a machine needs for it, if not all in that kind of project have it.
    pub needs: Option<HalOp>,
}

impl Completion {
    /// Whether it is written with values behind it.
    pub fn is_called(&self) -> bool {
        self.detail.starts_with('(')
    }
}

/// What `owner` has in a kind of project, or the free-standing words if it is empty.
pub fn words(kind: Kind, owner: &str) -> impl Iterator<Item = &'static Completion> {
    // `back` has all that `front` has, and one pad what the other has.
    let owner = match owner {
        "back" => "front",
        "pad2" => "pad",
        other => other,
    };
    let of_owner = COMPLETIONS.iter().filter(move |c| c.owner == owner);
    of_owner.filter(move |c| c.kind.is_none_or(|only| only == kind))
}

const fn word(owner: &'static str, word: &'static str, detail: &'static str) -> Completion {
    Completion {
        owner,
        word,
        detail,
        kind: None,
        needs: None,
    }
}

/// A word of 2D projects.
const fn flat(owner: &'static str, word: &'static str, detail: &'static str) -> Completion {
    Completion {
        owner,
        word,
        detail,
        kind: Some(Kind::Flat),
        needs: None,
    }
}

/// A word of 2D projects for machines that can hide all but a part of the picture.
const fn lit(word: &'static str, detail: &'static str) -> Completion {
    Completion {
        owner: "screen",
        word,
        detail,
        kind: Some(Kind::Flat),
        needs: Some(HalOp::Spotlight),
    }
}

/// A word of 3D projects.
const fn space(owner: &'static str, word: &'static str, detail: &'static str) -> Completion {
    Completion {
        owner,
        word,
        detail,
        kind: Some(Kind::Space),
        needs: None,
    }
}

/// What tools offer besides the program's own names.
pub const COMPLETIONS: &[Completion] = &[
    flat("front", "put", "(x, y, tile)"),
    flat("front", "get", "(x, y) -> tile"),
    flat("front", "fill", "(x, y, w, h, tile)"),
    flat("front", "clear", "()"),
    flat("front", "text", "(x, y, text)"),
    flat("front", "write", "(x in pixels, y, text) -> i16"),
    flat("front", "write_letter", "(x in pixels, y, code: u8) -> i16"),
    flat(
        "front",
        "write_number",
        "(x in pixels, y, value: i32) -> i16",
    ),
    flat("front", "number", "(x, y, value: i32, digits)"),
    flat("front", "map", "(x, y, map, tiles)"),
    flat("front", "part", "(x, y, w, h, map, tiles)"),
    flat("front", "part_over", "(x, y, w, h, map, tiles)"),
    flat("front", "scroll", "(x, y)"),
    flat("front", "scroll_lines", "(y, h, x), for this frame"),
    flat("front", "wave", "(y, h, wave, phase: u16), for this frame"),
    flat("front", "canvas", "(x, y)"),
    flat("canvas", "width", "i16"),
    flat("canvas", "height", "i16"),
    flat("canvas", "clear", "()"),
    flat("canvas", "ready", "() -> bool"),
    flat("canvas", "edge", "(x0, y0, x1, y1)"),
    flat("canvas", "fill", "(ink: u8)"),
    flat("canvas", "swap", "(ink: u8, other: u8)"),
    flat("canvas", "rect", "(x, y, w, h, ink: u8)"),
    flat("canvas", "line", "(x0, y0, x1, y1, ink: u8)"),
    flat("canvas", "triangle", "(x0, y0, x1, y1, x2, y2, ink: u8)"),
    flat("canvas", "quad", "(x0, y0, .., x3, y3, ink: u8)"),
    flat("canvas", "camera", "(turn: u8, tilt: u8, distance: fix)"),
    flat("canvas", "point", "(n: u8, x: fix, y: fix, z: fix)"),
    flat("canvas", "row", "(n: u8, count: u8, x, y, z, dx, dy, dz)"),
    flat("canvas", "x", "(n: u8) -> i16"),
    flat("canvas", "y", "(n: u8) -> i16"),
    flat("canvas", "depth", "(n: u8) -> fix"),
    flat("canvas", "face", "(a: u8, b: u8, c: u8, d: u8, ink: u8)"),
    flat(
        "canvas",
        "swap_face",
        "(a: u8, b: u8, c: u8, d: u8, ink: u8, other: u8)",
    ),
    flat("canvas", "wire", "(a: u8, b: u8, ink: u8)"),
    word("screen", "width", "i16"),
    word("screen", "height", "i16"),
    word("screen", "ticks", "u16"),
    flat("screen", "fade", "(level: u8)"),
    word("screen", "backdrop", "(color)"),
    flat("screen", "gradient", "(gradient, from: i16)"),
    flat("screen", "bar", "(gradient, y), for this frame"),
    flat("screen", "draw", "(image, frame: u8, x, y, flip: u8)"),
    flat(
        "screen",
        "draw_over",
        "(image, frame: u8, x, y, flip: u8), over tiles that are over()",
    ),
    lit(
        "spotlight",
        "(spotlight, x, y), for this frame; not on a Mega Drive",
    ),
    lit(
        "spotlight_between",
        "(y, h, from, to), all of front beside it; not on a Mega Drive",
    ),
    lit(
        "spotlight_off",
        "(y, h), lines without it; not on a Mega Drive",
    ),
    word("screen", "stage", "(stage)"),
    flat(
        "screen",
        "picture",
        "(picture), and nothing else but text below it",
    ),
    flat("screen", "end_picture", "(), back to the stage before"),
    space(
        "screen",
        "draw",
        "(texture, frame: u8, x, y, tint: color), for this frame",
    ),
    space("screen", "shows", "bool"),
    space("screen", "text", "(x, y, text), for this frame"),
    space(
        "screen",
        "number",
        "(x, y, value: i32, digits), for this frame",
    ),
    space("screen", "write", "(x, y, text) -> i16, for this frame"),
    space(
        "screen",
        "write_letter",
        "(x, y, code: u8) -> i16, for this frame",
    ),
    space(
        "screen",
        "write_number",
        "(x, y, value: i32) -> i16, for this frame",
    ),
    space("camera", "at", "vec"),
    space("camera", "yaw", "u16"),
    space("camera", "pitch", "u16"),
    space("camera", "look", "(at: vec)"),
    space("space", "lens", "(distance: u16)"),
    space("space", "light", "(way: vec, light: color, shade: color)"),
    space("space", "fog", "(from: fix, to: fix)"),
    space("space", "lamp", "(at: vec, reach: fix, light: color)"),
    space(
        "space",
        "draw",
        "(mesh, at: vec, yaw: u16, pitch: u16, roll: u16, tint: color), for this frame",
    ),
    space(
        "space",
        "board",
        "(texture, frame: u8, at: vec, size: fix, tint: color), for this frame",
    ),
    space(
        "space",
        "on_screen",
        "(at: vec) -> vec, the pixel and how deep it is, or 0",
    ),
    space("space", "open", "(level) -> u8, the room"),
    space(
        "space",
        "add",
        "(level, at: vec, quarters: u8, mirrored: bool) -> u8, one more room",
    ),
    space("space", "remove", "(room: u8)"),
    space("space", "switch", "(room: u8, name of a mesh, on: bool)"),
    space("space", "close", "()"),
    space("space", "floor", "(at: vec) -> fix, below it"),
    space(
        "space",
        "slide",
        "(from: vec, way: vec, reach: fix, high: fix) -> vec",
    ),
    space(
        "space",
        "over",
        "(who: Entity) -> bool, whether a movement that is `once` has ended",
    ),
    space("space", "part", "(who: Entity, name of a part) -> vec"),
    space(
        "space",
        "swap_part",
        "(who: Entity, name of a part, mesh), in place of its own",
    ),
    space("space", "hide_part", "(who: Entity, name of a part)"),
    space(
        "space",
        "tint_part",
        "(who: Entity, name of a part, tint: color)",
    ),
    space(
        "space",
        "reset_part",
        "(who: Entity, name of a part), as it is in the file",
    ),
    space("space", "play", "(sound, at: vec, reach: fix)"),
    space("space", "play_from", "(sound, who: Entity, reach: fix)"),
    word("save", "slots", "u8"),
    word("save", "keep", "(slot: u8) -> bool"),
    word("save", "load", "(slot: u8) -> bool"),
    word("save", "kept", "(slot: u8) -> bool"),
    word(
        "save",
        "peek",
        "(a `@saved` value) -> what it is in the slot",
    ),
    word("save", "found", "(slot: u8, version: u8) -> bool"),
    word("save", "begin", "(slot: u8, version: u8)"),
    word("save", "open", "(slot: u8, version: u8) -> bool"),
    word("save", "flag", "(value: bool) -> bool"),
    word("save", "byte", "(value: u8) -> u8"),
    word("save", "word", "(value: i16) -> i16"),
    word("save", "long", "(value: i32) -> i32"),
    word("save", "end", "() -> bool"),
    flat("things", "open", "(map)"),
    flat("things", "look", "(x, y), the corner of the screen"),
    flat("things", "clear", "()"),
    word("things", "count", "(map or level, thing) -> i32"),
    word("script", "running", "bool"),
    word("target", "pc", "bool"),
    word("target", "megadrive", "bool"),
    word("target", "snes", "bool"),
    word("target", "ps1", "bool"),
    word("target", "n64", "bool"),
    word("pad", "up", "bool"),
    word("pad", "down", "bool"),
    word("pad", "left", "bool"),
    word("pad", "right", "bool"),
    word("pad", "a", "bool"),
    word("pad", "b", "bool"),
    word("pad", "c", "bool"),
    word("pad", "start", "bool"),
    space("pad", "y", "bool"),
    space("pad", "l", "bool"),
    space("pad", "r", "bool"),
    space("pad", "select", "bool"),
    space("pad", "stick", "vec, 1 long at most"),
    word("pad", "pressed", "true for the first frame"),
    word("", "spawn", "(Component { .. }, Tag) -> Entity"),
    word("", "random", "(n: u16) -> u16"),
    word("", "seed_random", "(number: i32)"),
    word("", "seeded_random", "(n: u16) -> u16"),
    word("", "sin", "(angle: u8) -> fix"),
    word("", "cos", "(angle: u8) -> fix"),
    word("", "sin_times", "(angle: u8, size: i16) -> i16"),
    word("", "cos_times", "(angle: u8, size: i16) -> i16"),
    flat("", "touching", "(a: Entity, b: Entity) -> bool"),
    word("", "run", "(script)"),
    word("", "wait", "(frames: u16), not in a system"),
    flat("", "letter", "(code: u8) -> tile"),
    word("", "letter_width", "(code: u8) -> i16"),
    word("", "play", "(sound)"),
    word("", "play_music", "(music)"),
    word("", "stop_music", "()"),
    word("", "set_music_volume", "(volume: u8), 0 to 15"),
    word("", "set_effect_volume", "(volume: u8), 0 to 15"),
    space(
        "",
        "set_layer_volume",
        "(layer: u8, volume: u8), 0 to 15, of the tracks of songs with that `layer`",
    ),
    word("", "log", "(value: i32)"),
    word("", "color", "(r, g, b) -> color"),
    flat(
        "",
        "image",
        "(path, width, height) or (path, width, height, shown), as the value of a `let`",
    ),
    flat("", "tiles", "(path), as the value of a `let`"),
    flat("", "map", "(path), as the value of a `let`"),
    flat("", "picture", "(path), as the value of a `let`"),
    flat("", "stage", "(IMAGE, TILES, ..), as the value of a `let`"),
    space(
        "",
        "stage",
        "(LEVEL, FIGURE, MESH, ..), as the value of a `let`",
    ),
    space("", "mesh", "(path), as the value of a `let`"),
    space(
        "",
        "texture",
        "(path), (path, width, height), or with `half` or `add` behind them, as the value of a `let`",
    ),
    space("", "figure", "(path), as the value of a `let`"),
    space("", "movement", "(name of a movement) -> movement"),
    space("", "level", "(path), as the value of a `let`"),
    flat("", "gradient", "(line, color, line, color, ..) -> gradient"),
    flat("", "wave", "(size, period) -> wave"),
    flat("", "spotlight", "(bright, all) -> spotlight, two radii"),
    flat("", "blank", "tile"),
    flat("", "Pos", "{ x: fix, y: fix }"),
    flat("", "Sprite", "{ image, frame: u8, flip: u8 }"),
    flat("", "Hitbox", "{ w: fix, h: fix }"),
    flat("", "Depth", "{ feet: i16 }"),
    flat("", "front", "the playfield in front"),
    flat("", "back", "the playfield behind"),
    flat("", "canvas", "the bitmap to draw into"),
    word("", "screen", "the picture"),
    space("", "vec", "(x: fix, y: fix, z: fix) -> vec"),
    space("", "Turn", "{ yaw: u16, pitch: u16, roll: u16 }"),
    space("", "Model", "{ mesh, tint: color, behind: fix, size: vec }"),
    space(
        "",
        "Figure",
        "{ figure, plays: movement, tick: u16, still: bool, tint: color, size: vec }",
    ),
    space(
        "",
        "Board",
        "{ texture, frame: u8, size: fix, tint: color }",
    ),
    space("", "camera", "where the picture is seen from"),
    space("", "space", "levels, light, the lens and meshes"),
    word("", "save", "the saved games"),
    word("", "things", "what is placed in the level"),
    word("", "script", "the running script"),
    word("", "pad", "the first pad"),
    word("", "pad2", "the second pad"),
    word("", "target", "the machine compiled for"),
];
