//! The names that come with the language and are not in the prelude.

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
    }
}

/// A word of 2D projects.
const fn flat(owner: &'static str, word: &'static str, detail: &'static str) -> Completion {
    Completion {
        owner,
        word,
        detail,
        kind: Some(Kind::Flat),
    }
}

/// A word of 3D projects.
const fn space(owner: &'static str, word: &'static str, detail: &'static str) -> Completion {
    Completion {
        owner,
        word,
        detail,
        kind: Some(Kind::Space),
    }
}

/// Methods of `front` and `back`, and the prelude functions behind them.
const LAYER_METHODS: &[(&str, &str)] = &[
    ("put", "__put"),
    ("get", "__get"),
    ("fill", "__fill"),
    ("clear", "__clear"),
    ("text", "__text"),
    ("write", "__write"),
    ("write_letter", "__write_letter"),
    ("write_number", "__write_number"),
    ("number", "__number"),
    ("map", "__map"),
    ("part", "__part"),
    ("part_over", "__part"),
    ("scroll", "__scroll"),
    ("scroll_lines", "__scroll_lines"),
    ("wave", "__wave"),
    ("canvas", "__show_canvas"),
];

const CANVAS_METHODS: &[(&str, &str)] = &[
    ("clear", "__canvas_clear"),
    ("ready", "__canvas_ready"),
    ("edge", "__canvas_edge"),
    ("fill", "__canvas_fill"),
    ("swap", "__canvas_swap"),
    ("rect", "__canvas_rect"),
    ("line", "__canvas_line"),
    ("triangle", "__canvas_triangle"),
    ("quad", "__canvas_quad"),
    ("camera", "__canvas_camera"),
    ("point", "__canvas_point"),
    ("row", "__canvas_row"),
    ("x", "__canvas_x"),
    ("y", "__canvas_y"),
    ("depth", "__canvas_depth"),
    ("face", "__canvas_face"),
    ("swap_face", "__canvas_swap_face"),
    ("wire", "__canvas_wire"),
];

const SCREEN_METHODS: &[(&str, &str)] = &[
    ("fade", "__fade"),
    ("backdrop", "__backdrop"),
    ("draw", "__sprite"),
    ("gradient", "__gradient"),
    ("bar", "__bar"),
    ("stage", "__stage"),
    ("text", "__screen_text"),
    ("number", "__screen_number"),
];

const CAMERA_METHODS: &[(&str, &str)] = &[("look", "__camera_look")];

const SPACE_METHODS: &[(&str, &str)] = &[
    ("lens", "__space_lens"),
    ("light", "__space_light"),
    ("fog", "__space_fog"),
    ("lamp", "__space_lamp"),
    ("draw", "__space_draw"),
    ("board", "__space_board"),
    ("open", "__space_open"),
    ("add", "__space_add"),
    ("remove", "__space_remove"),
    ("switch", "__space_switch"),
    ("close", "__space_close"),
    ("floor", "__space_floor"),
    ("slide", "__space_slide"),
];

const SAVE_METHODS: &[(&str, &str)] = &[
    ("keep", "__saved_keep"),
    ("load", "__saved_load"),
    ("kept", "__saved_kept"),
    // With one of the others for the value itself.
    ("peek", "__saved_seek"),
    ("found", "__save_found"),
    ("begin", "__save_begin"),
    ("open", "__save_open"),
    ("end", "__save_finish"),
    ("flag", "__save_flag"),
    ("byte", "__save_byte"),
    ("word", "__save_word"),
    ("long", "__save_long"),
];

/// Whether a prelude function gives lines of the picture a colour.
pub fn colors_lines(function: &str) -> bool {
    matches!(function, "__gradient" | "__bar")
}

const THINGS_METHODS: &[(&str, &str)] = &[
    ("open", "__things_open"),
    ("look", "__things_look"),
    ("clear", "__things_clear"),
    ("count", "__things_count"),
];

/// Whether a prelude function gives lines of a playfield a scroll.
pub fn scrolls_lines(function: &str) -> bool {
    matches!(function, "__scroll_lines" | "__wave")
}

const BUTTONS: [&str; 8] = ["up", "down", "left", "right", "a", "b", "c", "start"];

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
    flat("screen", "stage", "(stage)"),
    space(
        "screen",
        "draw",
        "(texture, frame: u8, x, y, tint: color), for this frame",
    ),
    space("screen", "text", "(x, y, text), for this frame"),
    space(
        "screen",
        "number",
        "(x, y, value: i32, digits), for this frame",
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
    flat("save", "slots", "u8"),
    flat("save", "keep", "(slot: u8) -> bool"),
    flat("save", "load", "(slot: u8) -> bool"),
    flat("save", "kept", "(slot: u8) -> bool"),
    flat(
        "save",
        "peek",
        "(a `@saved` value) -> what it is in the slot",
    ),
    flat("save", "found", "(slot: u8, version: u8) -> bool"),
    flat("save", "begin", "(slot: u8, version: u8)"),
    flat("save", "open", "(slot: u8, version: u8) -> bool"),
    flat("save", "flag", "(value: bool) -> bool"),
    flat("save", "byte", "(value: u8) -> u8"),
    flat("save", "word", "(value: i16) -> i16"),
    flat("save", "long", "(value: i32) -> i32"),
    flat("save", "end", "() -> bool"),
    flat("things", "open", "(map)"),
    flat("things", "look", "(x, y), the corner of the screen"),
    flat("things", "clear", "()"),
    word("things", "count", "(map or level, thing) -> i32"),
    word("script", "running", "bool"),
    word("target", "pc", "bool"),
    word("target", "megadrive", "bool"),
    word("target", "snes", "bool"),
    word("target", "ps1", "bool"),
    word("pad", "up", "bool"),
    word("pad", "down", "bool"),
    word("pad", "left", "bool"),
    word("pad", "right", "bool"),
    word("pad", "a", "bool"),
    word("pad", "b", "bool"),
    word("pad", "c", "bool"),
    word("pad", "start", "bool"),
    word("pad", "pressed", "true for the first frame"),
    word("", "spawn", "(Component { .. }, Tag) -> Entity"),
    word("", "random", "(n: u16) -> u16"),
    word("", "sin", "(angle: u8) -> fix"),
    word("", "cos", "(angle: u8) -> fix"),
    flat("", "touching", "(a: Entity, b: Entity) -> bool"),
    word("", "run", "(script)"),
    word("", "wait", "(frames: u16), not in a system"),
    flat("", "letter", "(code: u8) -> tile"),
    flat("", "letter_width", "(code: u8) -> i16"),
    flat("", "play", "(sound)"),
    flat("", "play_music", "(music)"),
    flat("", "stop_music", "()"),
    flat("", "set_music_volume", "(volume: u8), 0 to 15"),
    flat("", "set_effect_volume", "(volume: u8), 0 to 15"),
    word("", "log", "(value: i32)"),
    word("", "color", "(r, g, b) -> color"),
    flat(
        "",
        "image",
        "(path, width, height) or (path, width, height, shown), as the value of a `let`",
    ),
    flat("", "tiles", "(path), as the value of a `let`"),
    flat("", "map", "(path), as the value of a `let`"),
    flat("", "stage", "(IMAGE, TILES, ..), as the value of a `let`"),
    space("", "mesh", "(path), as the value of a `let`"),
    space(
        "",
        "texture",
        "(path, width, height), as the value of a `let`",
    ),
    space("", "level", "(path), as the value of a `let`"),
    flat("", "gradient", "(line, color, line, color, ..) -> gradient"),
    flat("", "wave", "(size, period) -> wave"),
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
    space("", "Model", "{ mesh, tint: color, behind: fix }"),
    space(
        "",
        "Board",
        "{ texture, frame: u8, size: fix, tint: color }",
    ),
    space("", "camera", "where the picture is seen from"),
    space("", "space", "levels, light, the lens and meshes"),
    flat("", "save", "the saved games"),
    word("", "things", "what is placed in the level"),
    word("", "script", "the running script"),
    word("", "pad", "the first pad"),
    word("", "pad2", "the second pad"),
    word("", "target", "the machine compiled for"),
];

/// The kind of project that `owner.word`, or `word` alone if `owner` is empty, is in,
/// if it is not in both.
pub fn kind_of(owner: &str, word: &str) -> Option<Kind> {
    // `back` has all that `front` has.
    let owner = if owner == "back" { "front" } else { owner };
    let mut words = COMPLETIONS.iter();
    let kind = words.find(|c| c.owner == owner && c.word == word)?.kind;
    // Both may have it, each in its own way.
    let is_shared = words.any(|c| c.owner == owner && c.word == word);
    kind.filter(|_| !is_shared)
}

/// Whether `name` is an object such as `screen`. Of those that only one kind of project
/// has, the newer ones, which are of 3D projects, are free names in the other.
pub fn is_object(kind: Kind, name: &str) -> bool {
    let object = matches!(
        name,
        "front"
            | "back"
            | "canvas"
            | "screen"
            | "save"
            | "things"
            | "script"
            | "pad"
            | "pad2"
            | "target"
    );
    object || kind == Kind::Space && matches!(name, "space" | "camera")
}

/// Whether programs may not declare `name`, although the prelude does not.
pub fn is_reserved(kind: Kind, name: &str) -> bool {
    is_object(kind, name)
        || matches!(name, "blank" | "spawn")
        || crate::types::Type::named(kind, name).is_some()
}

/// The prelude function behind `object.name(..)`, and the playfield it is for.
pub fn object_method(object: &str, name: &str) -> Option<(&'static str, Option<u8>)> {
    let (methods, layer) = match object {
        "back" => (LAYER_METHODS, Some(0)),
        "front" => (LAYER_METHODS, Some(1)),
        "screen" => (SCREEN_METHODS, None),
        "canvas" => (CANVAS_METHODS, None),
        "save" => (SAVE_METHODS, None),
        "things" => (THINGS_METHODS, None),
        "space" => (SPACE_METHODS, None),
        "camera" => (CAMERA_METHODS, None),
        _ => return None,
    };
    let (_, function) = methods.iter().find(|(method, _)| *method == name)?;
    Some((function, layer))
}

/// The variable of the prelude that `object.name` is, where programs may change it.
pub fn object_variable(object: &str, name: &str) -> Option<&'static str> {
    Some(match (object, name) {
        ("camera", "at") => "__camera_at",
        ("camera", "yaw") => "__camera_yaw",
        ("camera", "pitch") => "__camera_pitch",
        _ => return None,
    })
}

/// The bit of a pad button.
pub fn button(name: &str) -> Option<u16> {
    BUTTONS
        .iter()
        .position(|b| *b == name)
        .map(|index| 1 << index)
}

/// The hardware operation the prelude writes as `hal::name`.
pub fn hal(name: &str) -> Option<HalOp> {
    Some(match name {
        "end_frame" => HalOp::EndFrame,
        "sprite" => HalOp::Sprite,
        "set_cell" => HalOp::SetCell,
        "get_cell" => HalOp::GetCell,
        "map_line" => HalOp::MapLine,
        "scroll" => HalOp::Scroll,
        "set_color" => HalOp::SetColor,
        "fade" => HalOp::Fade,
        "stage" => HalOp::Stage,
        "pad" => HalOp::Pad,
        "voice" => HalOp::Voice,
        "effect" => HalOp::Effect,
        "song" => HalOp::Song,
        "volume" => HalOp::Volume,
        "log" => HalOp::Log,
        "letter" => HalOp::Letter,
        "transform" => HalOp::Transform,
        "mesh" => HalOp::Mesh,
        "lens" => HalOp::Lens,
        "light" => HalOp::Light,
        "backdrop" => HalOp::Backdrop,
        "fog" => HalOp::Fog,
        "picture" => HalOp::Picture,
        "lamp" => HalOp::Lamp,
        "glow" => HalOp::Glow,
        "draw_letter" => HalOp::DrawLetter,
        "lines" => HalOp::Lines,
        "clear_canvas" => HalOp::ClearCanvas,
        "canvas_edge" => HalOp::CanvasEdge,
        "fill_canvas" => HalOp::FillCanvas,
        "flip_canvas" => HalOp::FlipCanvas,
        "show_canvas" => HalOp::ShowCanvas,
        "canvas_left" => HalOp::CanvasLeft,
        "read_save" => HalOp::ReadSave,
        "write_save" => HalOp::WriteSave,
        "test_turn" => HalOp::TestTurn,
        _ => return None,
    })
}
