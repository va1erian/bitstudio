//! What a project's manifest tells the compiler.

use rivet_mir::Target;
use serde::{Deserialize, Serialize};

/// Settings from the project's manifest.
#[derive(Clone, Debug)]
pub struct Options {
    /// The machine to compile for.
    pub target: Target,
    /// The game's title.
    pub title: String,
    /// How many entities can exist at once, at most [`MAX_ENTITIES`](crate::MAX_ENTITIES).
    pub entities: u16,
    /// The letters.
    pub font: Font,
    /// The bitmap to draw into, if the program has one.
    pub canvas: Option<Canvas>,
    /// How often a 3D project shows a picture on a console.
    pub rate: Rate,
    /// Whether the consoles of a 2D project keep its pictures packed, and take longer to
    /// load a stage.
    pub pack_pictures: bool,
}

impl Options {
    /// How many vertical blanks a picture lasts on the target. The PC has time for each.
    pub(crate) const fn blanks(&self) -> u8 {
        match self.target {
            Target::Ps1 | Target::Nintendo64 => self.rate.blanks(),
            _ => 1,
        }
    }
}

/// `rate` of a manifest: the pictures of a second on a console.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum Rate {
    /// As many as the machines have.
    #[default]
    Full,
    /// Half of them, with twice the time for each.
    Half,
}

impl Rate {
    /// How many vertical blanks a picture lasts.
    const fn blanks(self) -> u8 {
        match self {
            Rate::Full => 1,
            Rate::Half => 2,
        }
    }
}

impl TryFrom<u8> for Rate {
    type Error = String;

    fn try_from(rate: u8) -> Result<Rate, String> {
        match rate {
            60 => Ok(Rate::Full),
            30 => Ok(Rate::Half),
            _ => Err("`rate` is 30 or 60".into()),
        }
    }
}

impl From<Rate> for u8 {
    fn from(rate: Rate) -> u8 {
        60 / rate.blanks()
    }
}

/// `[font]` of a manifest.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Font {
    /// Its picture, from the project's folder; without one, the built-in font.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// How many tiles there are to draw letters of their own width into.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub letters: Option<u32>,
}

/// `[canvas]` of a manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Canvas {
    /// Its width in pixels.
    pub width: u32,
    /// Its height in pixels.
    pub height: u32,
    /// Its colours.
    pub inks: Vec<Ink>,
}

/// The red, green and blue of a colour, written `#rrggbb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Ink(pub [u8; 3]);

impl TryFrom<String> for Ink {
    type Error = String;

    fn try_from(text: String) -> Result<Ink, String> {
        let digits = text.strip_prefix('#').filter(|digits| {
            // All ASCII, so that pairs of bytes are pairs of digits.
            digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit())
        });
        let part = |digits: &str, at: usize| u8::from_str_radix(&digits[at..at + 2], 16);
        match digits.map(|d| (part(d, 0), part(d, 2), part(d, 4))) {
            Some((Ok(red), Ok(green), Ok(blue))) => Ok(Ink([red, green, blue])),
            _ => Err(format!("a colour is written `#rrggbb`, not `{text}`")),
        }
    }
}

impl From<Ink> for String {
    fn from(Ink([red, green, blue]): Ink) -> String {
        format!("#{red:02x}{green:02x}{blue:02x}")
    }
}
