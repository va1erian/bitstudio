//! The story as a list of stages, for tests that look at each of them without playing up to it.

use super::maps::Cell;

/// A name, and the script that leads there from the stage before.
pub type Stage = (&'static str, &'static str);

/// What comes one after the other, by the script that makes it so.
const FIRST: &[Stage] = &[
    ("the start", ""),
    ("the ranger has joined", "party.size = 3; ready(2);"),
    (
        "the captain asks for a letter",
        "set(Flag::MetElder); set(Flag::MetCaptain);",
    ),
    ("past the bridge of the bandits", "set(Flag::WatchBeaten);"),
    ("past the sentries", "set(Flag::SentryBeaten);"),
    ("the chief is beaten", "set(Flag::ChiefBeaten);"),
    ("the captain opens the castle", "set(Flag::TrustWon);"),
    ("the king asks for the flame", "set(Flag::QuestGiven);"),
    ("past the toll", "set(Flag::BanditBeaten);"),
    ("the gate in the cave is open", "set(Flag::GateOpen);"),
    ("the wyrm is beaten", "set(Flag::WyrmBeaten);"),
    ("the flame is back", "set(Flag::FlameBack);"),
    ("a messenger comes", "set(Flag::NewsHeard); chapter = 2;"),
    (
        "the king lends his boat",
        "set(Flag::HasBoat); chapter = 3;",
    ),
    (
        "across the sea",
        "set(Flag::SeenFrostmark); set(Flag::SeenSaltmere);",
    ),
    ("the light of Saltmere", "set(Flag::MetKeeper);"),
    (
        "the boy is ashore",
        "set(Flag::BoyHome); set(Flag::HeardOfCities);",
    ),
];
const BRIGHTHOLM: &[Stage] = &[
    (
        "the Glass Road",
        "chapter += 1; set(Flag::RoadSeen); set(Flag::BrightSeen);",
    ),
    ("the guild", "set(Flag::MetOrsola);"),
    (
        "the lamp, first floor",
        "set(Flag::LampSeen); set(Flag::LampFloor1);",
    ),
    ("the lamp, second floor", "set(Flag::LampFloor2);"),
    ("the lamp, third floor", "set(Flag::LampFloor3);"),
    ("the lamp, fourth floor", "set(Flag::LampFloor4);"),
    ("the lamplighter is beaten", "set(Flag::LampBeaten);"),
    ("Orsola has come up", "set(Flag::OrsolaUp);"),
    ("the coat is off", "set(Flag::CoatOff);"),
    (
        "the light is chosen",
        "set(Flag::LightChosen); set(Flag::LightLower);",
    ),
];
const OSTER: &[Stage] = &[
    (
        "the Slag Road",
        "chapter += 1; set(Flag::SlagSeen); set(Flag::OsterSeen);",
    ),
    ("Grell", "set(Flag::MetGrell);"),
    (
        "Marn rides along",
        "set(Flag::MarnRides); trade_seats(); ready(GUEST_SEAT); marn_catches_up();",
    ),
    ("the valve", "set(Flag::ValveTurned);"),
    (
        "the engine is beaten",
        "set(Flag::EngineBeaten); guest_leaves();",
    ),
    ("Finn has his coat", "set(Flag::FinnDressed);"),
    (
        "Oster is done",
        "set(Flag::OsterDone); set(Flag::EngineLow);",
    ),
];
const LAST: &[Stage] = &[
    (
        "Low Harbour",
        "chapter = 6; set(Flag::LowSeen); set(Flag::WallKnown);",
    ),
    ("the ball", "set(Flag::Invited);"),
    ("the auction", "set(Flag::AuctionHeld);"),
    ("the safe is open", "set(Flag::SafeOpen);"),
    ("the Harbourmaster is beaten", "set(Flag::HarbourBeaten);"),
    ("the book", "set(Flag::LowDone); set(Flag::BookRead);"),
    (
        "Hearthrow",
        "chapter = 7; set(Flag::HearthSeen); set(Flag::MapSeen);",
    ),
    ("the letter", "set(Flag::RegretsRead);"),
    ("the tower", "set(Flag::TowerSeen);"),
    ("the mirror of ice", "set(Flag::MirrorLit);"),
    ("the lift", "set(Flag::LiftUp);"),
    ("the beds", "set(Flag::BedsSeen);"),
    ("the brooms", "set(Flag::BroomHeard);"),
    (
        "Vail is beaten",
        "set(Flag::GallerySeen); set(Flag::VailBeaten);",
    ),
    ("all fires are out", "chapter = 8; set(Flag::FiresOut);"),
    ("home by night", "set(Flag::CameHome);"),
    (
        "at the gate, for the first time",
        "alone = 0; begin_siege();",
    ),
    ("at the gate, with those who owe nothing", "siege.wave = 1;"),
    ("in the street behind it", "siege.place = 1;"),
    ("in the square", "siege.place = 2;"),
    ("the gate has held", "end_siege(); set(Flag::GateHeld);"),
    ("under the cloth", "set(Flag::ClothOff);"),
    ("Lyra turns a page", "alone = 1;"),
    ("Finn follows the trail", "alone = 2;"),
    ("the bench", "alone = -1; set(Flag::DoorOpened);"),
    (
        "the lantern",
        "set(Flag::PageTorn); lantern = LANTERN_FULL;",
    ),
    (
        "fires along the road",
        "set(Flag::KilnLit); set(Flag::BridgeLit); set(Flag::RoadLit); set(Flag::PierLit);",
    ),
    ("the brazier is lit again", "chapter = 9; set(Flag::Relit);"),
    ("the king goes along", "set(Flag::AldricComes);"),
    ("Halvard goes along", "set(Flag::HalvardComes);"),
    (
        "three cities",
        "set(Flag::OonaComes); set(Flag::OrsolaComes); set(Flag::GrellComes);",
    ),
    ("all six", "set(Flag::HarbourComes);"),
    ("the letter is read again", "set(Flag::LetterRegretted);"),
    ("Vail goes along", "set(Flag::VailComes);"),
    ("the tower is shut", "set(Flag::TowerShut); stays[0] = 1;"),
    ("two floors", "stays[1] = 6;"),
    ("three floors", "stays[2] = 2;"),
    ("four floors", "stays[3] = 3;"),
    ("five floors", "stays[4] = 7;"),
    ("six floors", "stays[5] = 4;"),
    ("the walk home", "set(Flag::StarHome);"),
];

/// All stages, with the two cities of chapters 4 and 5 in one order or the other.
pub fn stages(oster_first: bool) -> Vec<Stage> {
    let cities = if oster_first {
        [OSTER, BRIGHTHOLM]
    } else {
        [BRIGHTHOLM, OSTER]
    };
    [FIRST, cities[0], cities[1], LAST].concat()
}

/// Where the party can come into an area, by the name of its map.
const ARRIVALS: &[(&str, &[Cell])] = &[
    (
        "village",
        &[
            (21, 31),
            (21, 8),
            (21, 15),
            (21, 17),
            (21, 27),
            (21, 32),
            (5, 8),
            (38, 8),
            (5, 17),
            (5, 31),
            (38, 17),
            (38, 31),
        ],
    ),
    ("house", &[(6, 10)]),
    ("cave", &[(22, 38)]),
    ("mountains", &[(22, 42), (22, 40)]),
    ("castle", &[(14, 28), (3, 20)]),
    ("haven", &[(15, 24), (13, 8), (25, 19), (24, 8)]),
    (
        "gate_road",
        &[(11, 9), (10, 13), (23, 12), (29, 1), (38, 15), (18, 30)],
    ),
    ("toll_bridge", &[(1, 10), (34, 9), (22, 11)]),
    ("east_road", &[(1, 17), (37, 19), (26, 12), (23, 30)]),
    ("old_shrine", &[(7, 1), (16, 12)]),
    ("landing", &[(15, 1), (16, 19), (15, 18)]),
    ("landing_low", &[(15, 1), (16, 19), (15, 18)]),
    ("frozen_pier", &[(30, 12), (9, 20)]),
    ("lake", &[(1, 11), (13, 1), (38, 24)]),
    ("watchtower", &[(1, 24), (22, 22)]),
    ("cellar", &[(3, 5)]),
    (
        "brightholm",
        &[
            (19, 45),
            (19, 11),
            (6, 13),
            (32, 13),
            (6, 27),
            (32, 27),
            (6, 39),
            (18, 39),
            (32, 39),
        ],
    ),
    ("parlour", &[(6, 10)]),
    ("glass_road", &[(15, 1), (16, 25)]),
    ("lamp_house", &[(7, 68)]),
    ("deck", &[(11, 10)]),
    ("slag_road", &[(15, 1), (16, 22)]),
    (
        "oster",
        &[
            (19, 37),
            (6, 10),
            (19, 10),
            (33, 10),
            (7, 28),
            (14, 28),
            (26, 28),
            (34, 28),
        ],
    ),
    ("mine", &[(6, 9)]),
    (
        "low_harbour",
        &[(13, 4), (21, 17), (27, 16), (6, 26), (14, 26), (29, 26)],
    ),
    ("cabin", &[(6, 10)]),
    ("saloon", &[(14, 22), (26, 22), (4, 4)]),
    ("hearthrow", &[(21, 8), (22, 23), (29, 20), (22, 39)]),
    // Above the lift are those from the third on.
    (
        "tower",
        &[(9, 94), (4, 67), (14, 46), (14, 38), (15, 14), (9, 3)],
    ),
    ("tower_gallery", &[(9, 13)]),
    ("tower_top", &[(9, 15)]),
];

pub fn arrivals(map: &str) -> &'static [Cell] {
    let found = ARRIVALS.iter().find(|(name, _)| *name == map);
    found.unwrap_or_else(|| panic!("nobody comes to {map}")).1
}
