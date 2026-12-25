//! The names that come with the language and are not in the prelude.

use rivet_mir::HalOp;

/// A suggestion for tools that complete code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completion {
    /// What is before the dot; empty for free-standing words.
    pub owner: &'static str,
    /// The word.
    pub word: &'static str,
    /// A signature or a short explanation.
    pub detail: &'static str,
}

const fn word(owner: &'static str, word: &'static str, detail: &'static str) -> Completion {
    Completion {
        owner,
        word,
        detail,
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
];

/// Whether a prelude function gives lines of the picture a colour.
pub fn colors_lines(function: &str) -> bool {
    matches!(function, "__gradient" | "__bar")
}

/// Whether a prelude function gives lines of a playfield a scroll.
pub fn scrolls_lines(function: &str) -> bool {
    matches!(function, "__scroll_lines" | "__wave")
}

const BUTTONS: [&str; 8] = ["up", "down", "left", "right", "a", "b", "c", "start"];

/// What tools offer besides the program's own names.
pub const COMPLETIONS: &[Completion] = &[
    word("front", "put", "(x, y, tile)"),
    word("front", "get", "(x, y) -> tile"),
    word("front", "fill", "(x, y, w, h, tile)"),
    word("front", "clear", "()"),
    word("front", "text", "(x, y, text)"),
    word("front", "write", "(x in pixels, y, text) -> i16"),
    word("front", "write_letter", "(x in pixels, y, code: u8) -> i16"),
    word(
        "front",
        "write_number",
        "(x in pixels, y, value: i32) -> i16",
    ),
    word("front", "number", "(x, y, value: i32, digits)"),
    word("front", "map", "(x, y, map, tiles)"),
    word("front", "scroll", "(x, y)"),
    word("front", "scroll_lines", "(y, h, x), for this frame"),
    word("front", "wave", "(y, h, wave, phase: u16), for this frame"),
    word("front", "canvas", "(x, y)"),
    word("canvas", "width", "i16"),
    word("canvas", "height", "i16"),
    word("canvas", "clear", "()"),
    word("canvas", "ready", "() -> bool"),
    word("canvas", "edge", "(x0, y0, x1, y1)"),
    word("canvas", "fill", "(ink: u8)"),
    word("canvas", "swap", "(ink: u8, other: u8)"),
    word("canvas", "rect", "(x, y, w, h, ink: u8)"),
    word("canvas", "line", "(x0, y0, x1, y1, ink: u8)"),
    word("canvas", "triangle", "(x0, y0, x1, y1, x2, y2, ink: u8)"),
    word("canvas", "quad", "(x0, y0, .., x3, y3, ink: u8)"),
    word("canvas", "camera", "(turn: u8, tilt: u8, distance: fix)"),
    word("canvas", "point", "(n: u8, x: fix, y: fix, z: fix)"),
    word("canvas", "row", "(n: u8, count: u8, x, y, z, dx, dy, dz)"),
    word("canvas", "x", "(n: u8) -> i16"),
    word("canvas", "y", "(n: u8) -> i16"),
    word("canvas", "depth", "(n: u8) -> fix"),
    word("canvas", "face", "(a: u8, b: u8, c: u8, d: u8, ink: u8)"),
    word(
        "canvas",
        "swap_face",
        "(a: u8, b: u8, c: u8, d: u8, ink: u8, other: u8)",
    ),
    word("canvas", "wire", "(a: u8, b: u8, ink: u8)"),
    word("screen", "width", "i16"),
    word("screen", "height", "i16"),
    word("screen", "ticks", "u16"),
    word("screen", "fade", "(level: u8)"),
    word("screen", "backdrop", "(color)"),
    word("screen", "gradient", "(gradient, from: i16)"),
    word("screen", "bar", "(gradient, y), for this frame"),
    word("screen", "draw", "(image, frame: u8, x, y, flip: u8)"),
    word("screen", "stage", "(stage)"),
    word("script", "running", "bool"),
    word("target", "pc", "bool"),
    word("target", "megadrive", "bool"),
    word("target", "snes", "bool"),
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
    word("", "touching", "(a: Entity, b: Entity) -> bool"),
    word("", "run", "(script)"),
    word("", "wait", "(frames: u16), not in a system"),
    word("", "letter", "(code: u8) -> tile"),
    word("", "letter_width", "(code: u8) -> i16"),
    word("", "play", "(sound)"),
    word("", "play_music", "(music)"),
    word("", "stop_music", "()"),
    word("", "log", "(value: i32)"),
    word("", "color", "(r, g, b) -> color"),
    word(
        "",
        "image",
        "(path, width, height), as the value of a `let`",
    ),
    word("", "tiles", "(path), as the value of a `let`"),
    word("", "map", "(path), as the value of a `let`"),
    word("", "stage", "(IMAGE, TILES, ..), as the value of a `let`"),
    word("", "gradient", "(line, color, line, color, ..) -> gradient"),
    word("", "wave", "(size, period) -> wave"),
    word("", "blank", "tile"),
    word("", "Pos", "{ x: fix, y: fix }"),
    word("", "Sprite", "{ image, frame: u8, flip: u8 }"),
    word("", "Hitbox", "{ w: fix, h: fix }"),
    word("", "Depth", "{ feet: i16 }"),
    word("", "front", "the playfield in front"),
    word("", "back", "the playfield behind"),
    word("", "canvas", "the bitmap to draw into"),
    word("", "screen", "the picture"),
    word("", "script", "the running script"),
    word("", "pad", "the first pad"),
    word("", "pad2", "the second pad"),
    word("", "target", "the machine compiled for"),
];

/// Whether `name` is an object such as `screen`.
pub fn is_object(name: &str) -> bool {
    matches!(
        name,
        "front" | "back" | "canvas" | "screen" | "script" | "pad" | "pad2" | "target"
    )
}

/// Whether programs may not declare `name`, although the prelude does not.
pub fn is_reserved(name: &str) -> bool {
    is_object(name)
        || matches!(name, "blank" | "spawn")
        || crate::types::Type::named(name).is_some()
}

/// The prelude function behind `object.name(..)`, and the playfield it is for.
pub fn object_method(object: &str, name: &str) -> Option<(&'static str, Option<u8>)> {
    let (methods, layer) = match object {
        "back" => (LAYER_METHODS, Some(0)),
        "front" => (LAYER_METHODS, Some(1)),
        "screen" => (SCREEN_METHODS, None),
        "canvas" => (CANVAS_METHODS, None),
        _ => return None,
    };
    let (_, function) = methods.iter().find(|(method, _)| *method == name)?;
    Some((function, layer))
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
        "scroll" => HalOp::Scroll,
        "set_color" => HalOp::SetColor,
        "fade" => HalOp::Fade,
        "stage" => HalOp::Stage,
        "pad" => HalOp::Pad,
        "voice" => HalOp::Voice,
        "effect" => HalOp::Effect,
        "song" => HalOp::Song,
        "log" => HalOp::Log,
        "draw_letter" => HalOp::DrawLetter,
        "lines" => HalOp::Lines,
        "clear_canvas" => HalOp::ClearCanvas,
        "canvas_edge" => HalOp::CanvasEdge,
        "fill_canvas" => HalOp::FillCanvas,
        "flip_canvas" => HalOp::FlipCanvas,
        "show_canvas" => HalOp::ShowCanvas,
        "canvas_left" => HalOp::CanvasLeft,
        _ => return None,
    })
}
