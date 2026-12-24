//! Where the user put the panels of the window, as the settings file has it.

use serde::{Deserialize, Serialize};

/// The arrangement of all panels. Lengths are in design units.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Panels {
    /// How wide the left side is, unless it follows its panels.
    pub left: Option<f32>,
    /// How wide the right side is.
    pub right: Option<f32>,
    /// How high the top side is.
    pub top: Option<f32>,
    /// How high the bottom side is.
    pub bottom: Option<f32>,
    /// Every panel; those at the same side follow one another in this order.
    pub places: Vec<PanelPlace>,
}

/// Where one panel is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PanelPlace {
    /// Which panel.
    pub key: String,
    /// Whether it is shown.
    pub open: bool,
    /// Whether it floats over the editors.
    pub floating: bool,
    /// The side it is docked at, or was before it floated.
    pub side: Side,
    /// How much of its side it takes.
    pub length: Length,
    /// Its x, y, width and height while it floats.
    pub float: [f32; 4],
}

/// A side of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    /// Left of the editors.
    Left,
    /// Right of the editors.
    Right,
    /// Above everything.
    Top,
    /// Below everything.
    Bottom,
}

/// How much of its side a panel takes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Length {
    /// What its content needs.
    Fit,
    /// This much.
    Fixed(f32),
    /// A share of what the others leave, by weight.
    Fill(f32),
}
