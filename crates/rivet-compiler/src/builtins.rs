//! The names that come with the language and are not in the prelude.

use rivet_mir::{HalOp, Kind};

use crate::completions::COMPLETIONS;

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
    ("draw_over", "__sprite_over"),
    ("gradient", "__gradient"),
    ("bar", "__bar"),
    ("spotlight", "__spotlight"),
    ("spotlight_between", "__spotlight_between"),
    ("spotlight_off", "__spotlight_off"),
    ("stage", "__stage"),
    ("picture", "__picture"),
    ("end_picture", "__end_picture"),
    ("text", "__screen_text"),
    ("number", "__screen_number"),
    ("write", "__screen_write"),
    ("write_letter", "__screen_write_letter"),
    ("write_number", "__screen_write_number"),
];

const CAMERA_METHODS: &[(&str, &str)] = &[("look", "__camera_look")];

const SPACE_METHODS: &[(&str, &str)] = &[
    ("lens", "__space_lens"),
    ("light", "__space_light"),
    ("fog", "__space_fog"),
    ("lamp", "__space_lamp"),
    ("draw", "__space_draw"),
    ("board", "__space_board"),
    ("on_screen", "__space_on_screen"),
    ("open", "__space_open"),
    ("add", "__space_add"),
    ("remove", "__space_remove"),
    ("switch", "__space_switch"),
    ("close", "__space_close"),
    ("floor", "__space_floor"),
    ("slide", "__space_slide"),
    ("over", "__space_over"),
    ("part", "__space_part"),
    ("swap_part", "__space_swap_part"),
    ("hide_part", "__space_hide_part"),
    ("tint_part", "__space_tint_part"),
    ("reset_part", "__space_reset_part"),
    ("play", "__space_play"),
    ("play_from", "__space_play_from"),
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

/// Whether a prelude function takes an entity and the name of a part of its figure.
pub fn names_a_part(function: &str) -> bool {
    matches!(
        function,
        "__space_part"
            | "__space_swap_part"
            | "__space_hide_part"
            | "__space_tint_part"
            | "__space_reset_part"
    )
}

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

/// Whether a prelude function is one of those for a spotlight.
pub fn lights_a_spot(function: &str) -> bool {
    function.starts_with("__spotlight")
}

/// The operation without which a machine has no `owner.word`, though its kind of project does.
pub fn needed_for(owner: &str, word: &str) -> Option<HalOp> {
    let mut words = COMPLETIONS.iter();
    words.find(|c| c.owner == owner && c.word == word)?.needs
}

/// The buttons of a pad, from the lowest bit on. The last four are for 3D projects.
const BUTTONS: [&str; 12] = [
    "up", "down", "left", "right", "a", "b", "c", "start", "y", "l", "r", "select",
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

/// The buttons of a pad in a kind of project, from the lowest bit on.
pub fn buttons(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Flat => &BUTTONS[..8],
        Kind::Space => &BUTTONS,
    }
}

/// The bit of a pad button.
pub fn button(kind: Kind, name: &str) -> Option<u16> {
    let index = buttons(kind).iter().position(|b| *b == name)?;
    Some(1 << index)
}

/// The hardware operation the prelude writes as `hal::name`.
pub fn hal(name: &str) -> Option<HalOp> {
    Some(match name {
        "end_frame" => HalOp::EndFrame,
        "sprite" => HalOp::Sprite,
        "sprite_over" => HalOp::SpriteOver,
        "set_cell" => HalOp::SetCell,
        "get_cell" => HalOp::GetCell,
        "map_line" => HalOp::MapLine,
        "scroll" => HalOp::Scroll,
        "set_color" => HalOp::SetColor,
        "fade" => HalOp::Fade,
        "stage" => HalOp::Stage,
        "pad" => HalOp::Pad,
        "stick" => HalOp::Stick,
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
        "paint" => HalOp::Paint,
        "lamp" => HalOp::Lamp,
        "glow" => HalOp::Glow,
        "sides" => HalOp::Sides,
        "lack" => HalOp::Lack,
        "draw_letter" => HalOp::DrawLetter,
        "lines" => HalOp::Lines,
        "spans" => HalOp::Spans,
        "spotlight" => HalOp::Spotlight,
        "clear_canvas" => HalOp::ClearCanvas,
        "canvas_edge" => HalOp::CanvasEdge,
        "fill_canvas" => HalOp::FillCanvas,
        "flip_canvas" => HalOp::FlipCanvas,
        "show_canvas" => HalOp::ShowCanvas,
        "canvas_left" => HalOp::CanvasLeft,
        "read_save" => HalOp::ReadSave,
        "write_save" => HalOp::WriteSave,
        "card" => HalOp::Card,
        "test_turn" => HalOp::TestTurn,
        "test_value" => HalOp::TestValue,
        _ => return None,
    })
}
