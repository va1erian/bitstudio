//! What the story keeps out of reach, and until when.

use super::maps::Cell;
use super::stages::Stage;

/// What is out of reach until a stage of the story, by its cell in the map. Everything else can
/// be walked to at any time, from wherever the party can come in.
const SHUT: &[(&str, &str, &[Cell])] = &[
    ("village", "the captain opens the castle", &[(21, 6)]),
    (
        "castle",
        "the king asks for the flame",
        &[(21, 24), (23, 24), (24, 23), (25, 24), (27, 24)],
    ),
    (
        "mountains",
        "past the bridge of the bandits",
        &[
            (11, 20),
            (12, 20),
            (14, 20),
            (18, 13),
            (18, 14),
            (19, 13),
            (24, 15),
            (39, 6),
            (41, 20),
        ],
    ),
    (
        "mountains",
        "past the sentries",
        &[
            (4, 6),
            (13, 8),
            (15, 9),
            (18, 7),
            (18, 9),
            (21, 4),
            (22, 9),
            (24, 5),
            (27, 6),
            (28, 4),
            (28, 8),
        ],
    ),
    (
        "cave",
        "the gate in the cave is open",
        &[
            (23, 12),
            (28, 11),
            (29, 12),
            (30, 12),
            (31, 7),
            (32, 11),
            (41, 13),
        ],
    ),
    ("cave", "the wyrm is beaten", &[(27, 4)]),
    (
        "lamp_house",
        "the lamp, first floor",
        &[(4, 49), (4, 54), (4, 56), (5, 56), (7, 47), (12, 54)],
    ),
    (
        "lamp_house",
        "the lamp, second floor",
        &[
            (2, 39),
            (2, 43),
            (7, 39),
            (7, 43),
            (10, 35),
            (12, 39),
            (12, 43),
        ],
    ),
    (
        "lamp_house",
        "the lamp, third floor",
        &[(1, 26), (1, 31), (3, 26), (8, 23), (13, 26), (13, 31)],
    ),
    (
        "lamp_house",
        "the lamp, fourth floor",
        &[
            (1, 8),
            (1, 11),
            (4, 18),
            (5, 18),
            (7, 8),
            (7, 11),
            (8, 5),
            (10, 16),
            (13, 8),
            (13, 11),
        ],
    ),
    ("toll_bridge", "past the toll", &[(22, 10), (35, 7)]),
    ("mine", "the valve", &[(28, 30), (40, 32)]),
];
/// The chest at the landing is on the wrong side of the water while that is high.
const AT_LOW_WATER: (&str, Cell) = ("landing", (2, 12));

/// The cells of a map to which nobody gets at a stage.
pub fn still_shut(map: &str, at: usize, stages: &[Stage]) -> impl Iterator<Item = Cell> {
    let still = |until: &str| {
        let opens = stages.iter().position(|(name, _)| *name == until);
        at < opens.unwrap_or_else(|| panic!("no stage is called {until}"))
    };
    let listed = SHUT
        .iter()
        .filter(|(name, until, _)| *name == map && still(until));
    let cells: Vec<Cell> = listed.flat_map(|(.., cells)| *cells).copied().collect();
    let dry = (map == AT_LOW_WATER.0).then_some(AT_LOW_WATER.1);
    cells.into_iter().chain(dry)
}
