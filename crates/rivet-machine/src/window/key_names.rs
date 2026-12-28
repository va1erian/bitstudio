//! The keys that can be bound, and what they are called on the screen and in the
//! file of the settings. The names are those of a US keyboard.

use winit::keyboard::KeyCode;

/// Escape and the function keys are the window's own. No name is longer than ten
/// characters, for which the settings have room.
const NAMES: [(KeyCode, &str); 78] = [
    (KeyCode::ArrowUp, "Up"),
    (KeyCode::ArrowDown, "Down"),
    (KeyCode::ArrowLeft, "Left"),
    (KeyCode::ArrowRight, "Right"),
    (KeyCode::KeyA, "A"),
    (KeyCode::KeyB, "B"),
    (KeyCode::KeyC, "C"),
    (KeyCode::KeyD, "D"),
    (KeyCode::KeyE, "E"),
    (KeyCode::KeyF, "F"),
    (KeyCode::KeyG, "G"),
    (KeyCode::KeyH, "H"),
    (KeyCode::KeyI, "I"),
    (KeyCode::KeyJ, "J"),
    (KeyCode::KeyK, "K"),
    (KeyCode::KeyL, "L"),
    (KeyCode::KeyM, "M"),
    (KeyCode::KeyN, "N"),
    (KeyCode::KeyO, "O"),
    (KeyCode::KeyP, "P"),
    (KeyCode::KeyQ, "Q"),
    (KeyCode::KeyR, "R"),
    (KeyCode::KeyS, "S"),
    (KeyCode::KeyT, "T"),
    (KeyCode::KeyU, "U"),
    (KeyCode::KeyV, "V"),
    (KeyCode::KeyW, "W"),
    (KeyCode::KeyX, "X"),
    (KeyCode::KeyY, "Y"),
    (KeyCode::KeyZ, "Z"),
    (KeyCode::Digit0, "0"),
    (KeyCode::Digit1, "1"),
    (KeyCode::Digit2, "2"),
    (KeyCode::Digit3, "3"),
    (KeyCode::Digit4, "4"),
    (KeyCode::Digit5, "5"),
    (KeyCode::Digit6, "6"),
    (KeyCode::Digit7, "7"),
    (KeyCode::Digit8, "8"),
    (KeyCode::Digit9, "9"),
    (KeyCode::Space, "Space"),
    (KeyCode::Enter, "Enter"),
    (KeyCode::Backspace, "Backspace"),
    (KeyCode::Tab, "Tab"),
    (KeyCode::ShiftLeft, "Shift L"),
    (KeyCode::ShiftRight, "Shift R"),
    (KeyCode::ControlLeft, "Ctrl L"),
    (KeyCode::ControlRight, "Ctrl R"),
    (KeyCode::AltLeft, "Alt L"),
    (KeyCode::AltRight, "Alt R"),
    (KeyCode::Minus, "Minus"),
    (KeyCode::Equal, "Equal"),
    (KeyCode::BracketLeft, "Bracket L"),
    (KeyCode::BracketRight, "Bracket R"),
    (KeyCode::Backslash, "Backslash"),
    (KeyCode::IntlBackslash, "Angle"),
    (KeyCode::Semicolon, "Semicolon"),
    (KeyCode::Quote, "Quote"),
    (KeyCode::Backquote, "Backquote"),
    (KeyCode::Comma, "Comma"),
    (KeyCode::Period, "Period"),
    (KeyCode::Slash, "Slash"),
    (KeyCode::Numpad0, "Pad 0"),
    (KeyCode::Numpad1, "Pad 1"),
    (KeyCode::Numpad2, "Pad 2"),
    (KeyCode::Numpad3, "Pad 3"),
    (KeyCode::Numpad4, "Pad 4"),
    (KeyCode::Numpad5, "Pad 5"),
    (KeyCode::Numpad6, "Pad 6"),
    (KeyCode::Numpad7, "Pad 7"),
    (KeyCode::Numpad8, "Pad 8"),
    (KeyCode::Numpad9, "Pad 9"),
    (KeyCode::NumpadAdd, "Pad plus"),
    (KeyCode::NumpadSubtract, "Pad minus"),
    (KeyCode::NumpadMultiply, "Pad times"),
    (KeyCode::NumpadDivide, "Pad slash"),
    (KeyCode::NumpadDecimal, "Pad point"),
    (KeyCode::NumpadEnter, "Pad Enter"),
];

/// What `key` is called, if it can be bound.
pub(super) fn name(key: KeyCode) -> Option<&'static str> {
    let named = NAMES.iter().find(|(code, _)| *code == key);
    named.map(|&(_, name)| name)
}

/// The key called `name`.
pub(super) fn named(name: &str) -> Option<KeyCode> {
    let key = NAMES.iter().find(|(_, known)| *known == name);
    key.map(|&(code, _)| code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_name_is_short_and_leads_back_to_its_key() {
        for (key, text) in NAMES {
            assert!(text.len() <= 10, "{text}");
            assert_eq!(named(text), Some(key));
            assert_eq!(name(key), Some(text));
        }
        assert_eq!(name(KeyCode::Escape), None);
    }
}
