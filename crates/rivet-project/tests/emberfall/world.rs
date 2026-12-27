//! Emberfall's areas, the ways between them, and the places the story goes to.

use std::collections::{HashSet, VecDeque};

/// An area of `enum Area` in `src/world.rv`; a house also says which one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Area {
    #[default]
    Village,
    House(i32),
    Cave,
    Mountains,
    Castle,
    Haven,
    GateRoad,
    TollBridge,
    EastRoad,
    OldShrine,
    Landing,
    FrozenPier,
    Lake,
    Watchtower,
    Cellar,
    Brightholm,
    /// A house of Brightholm.
    Parlour(i32),
    GlassRoad,
    LampHouse,
    Deck,
    SlagRoad,
    Oster,
    Mine,
    LowHarbour,
    /// A house of Low Harbour.
    Cabin(i32),
    Saloon,
    Hearthrow,
    Tower,
    TowerGallery,
    TowerTop,
}

impl Area {
    /// The area that the game has this number for, in this house.
    pub fn logged(number: i32, house: i32) -> Area {
        match number {
            0 => Area::Village,
            1 => Area::House(house),
            2 => Area::Cave,
            3 => Area::Mountains,
            4 => Area::Castle,
            5 => Area::Haven,
            6 => Area::GateRoad,
            7 => Area::TollBridge,
            8 => Area::EastRoad,
            9 => Area::OldShrine,
            // At high and at low water.
            10 | 11 => Area::Landing,
            12 => Area::FrozenPier,
            13 => Area::Lake,
            14 => Area::Watchtower,
            15 => Area::Cellar,
            16 => Area::Brightholm,
            17 => Area::Parlour(house),
            18 => Area::GlassRoad,
            19 => Area::LampHouse,
            20 => Area::Deck,
            21 => Area::SlagRoad,
            22 => Area::Oster,
            23 => Area::Mine,
            24 => Area::LowHarbour,
            25 => Area::Cabin(house),
            26 => Area::Saloon,
            27 => Area::Hearthrow,
            28 => Area::Tower,
            29 => Area::TowerGallery,
            30 => Area::TowerTop,
            _ => panic!("there is no area {number}"),
        }
    }
}

/// A cell to stand on, in an area.
#[derive(Clone, Copy, Debug)]
pub struct Place(pub Area, pub i32, pub i32);

/// A way on foot: from an area, by stepping on a cell of it, to another.
struct Way(Area, (i32, i32), Area);

/// Every way on foot. Over the sea only a boat goes.
const WAYS: &[Way] = {
    use Area::{
        Brightholm, Cabin, Castle, Cave, Cellar, EastRoad, FrozenPier, GateRoad, GlassRoad, Haven,
        Hearthrow, House, Lake, LampHouse, Landing, LowHarbour, Mountains, OldShrine, Oster,
        Parlour, Saloon, SlagRoad, TollBridge, Tower, TowerGallery, Village, Watchtower,
    };
    &[
        Way(GateRoad, (10, 8), Village),
        Way(Village, (21, 37), GateRoad),
        Way(GateRoad, (29, 0), Mountains),
        Way(Mountains, (22, 43), GateRoad),
        Way(GateRoad, (39, 15), TollBridge),
        Way(TollBridge, (0, 11), GateRoad),
        Way(TollBridge, (35, 11), EastRoad),
        Way(EastRoad, (0, 17), TollBridge),
        Way(EastRoad, (26, 11), Cave),
        Way(Cave, (22, 39), EastRoad),
        Way(EastRoad, (22, 31), OldShrine),
        Way(OldShrine, (8, 0), EastRoad),
        Way(GateRoad, (17, 31), Landing),
        Way(Landing, (15, 0), GateRoad),
        Way(Village, (21, 6), Castle),
        Way(Castle, (14, 29), Village),
        Way(FrozenPier, (31, 11), Lake),
        Way(Lake, (0, 11), FrozenPier),
        Way(Lake, (13, 0), Haven),
        Way(Haven, (15, 25), Lake),
        Way(Lake, (39, 24), Watchtower),
        Way(Watchtower, (0, 24), Lake),
        Way(Watchtower, (22, 21), Cellar),
        Way(Cellar, (3, 3), Watchtower),
        // The houses of the city, and back through their one door.
        Way(Village, (5, 7), House(0)),
        Way(Village, (38, 7), House(1)),
        Way(Village, (5, 16), House(2)),
        Way(Village, (5, 30), House(3)),
        Way(Village, (38, 16), House(4)),
        Way(Village, (38, 30), House(5)),
        Way(House(0), (6, 11), Village),
        Way(House(1), (6, 11), Village),
        Way(House(2), (6, 11), Village),
        Way(House(3), (6, 11), Village),
        Way(House(4), (6, 11), Village),
        Way(House(5), (6, 11), Village),
        // Those of Haven, from `HAVEN_HOUSES` on.
        Way(Haven, (13, 7), House(8)),
        Way(Haven, (25, 18), House(9)),
        Way(Haven, (24, 7), House(10)),
        Way(House(8), (6, 11), Haven),
        Way(House(9), (6, 11), Haven),
        Way(House(10), (6, 11), Haven),
        // Brightholm, the house of its lamp, and its houses from `BRIGHT_HOUSES` on.
        Way(GlassRoad, (15, 0), Brightholm),
        Way(Brightholm, (19, 47), GlassRoad),
        Way(Brightholm, (19, 10), LampHouse),
        Way(LampHouse, (7, 69), Brightholm),
        Way(Brightholm, (6, 12), Parlour(16)),
        Way(Parlour(16), (6, 11), Brightholm),
        Way(Brightholm, (32, 12), Parlour(17)),
        Way(Parlour(17), (6, 11), Brightholm),
        Way(Brightholm, (6, 26), Parlour(18)),
        Way(Parlour(18), (6, 11), Brightholm),
        Way(Brightholm, (32, 26), Parlour(19)),
        Way(Parlour(19), (6, 11), Brightholm),
        Way(Brightholm, (6, 38), Parlour(20)),
        Way(Parlour(20), (6, 11), Brightholm),
        Way(Brightholm, (18, 38), Parlour(21)),
        Way(Parlour(21), (6, 11), Brightholm),
        Way(Brightholm, (32, 38), Parlour(22)),
        Way(Parlour(22), (6, 11), Brightholm),
        // The Slag Road, Oster, and its houses from `OSTER_HOUSES` on. No way leads into the mine.
        Way(SlagRoad, (15, 0), Oster),
        Way(Oster, (19, 39), SlagRoad),
        Way(Oster, (6, 9), House(23)),
        Way(House(23), (6, 11), Oster),
        Way(Oster, (19, 9), House(24)),
        Way(House(24), (6, 11), Oster),
        Way(Oster, (33, 9), House(25)),
        Way(House(25), (6, 11), Oster),
        Way(Oster, (7, 27), House(26)),
        Way(House(26), (6, 11), Oster),
        Way(Oster, (14, 27), House(27)),
        Way(House(27), (6, 11), Oster),
        Way(Oster, (26, 27), House(28)),
        Way(House(28), (6, 11), Oster),
        Way(Oster, (34, 27), House(29)),
        Way(House(29), (6, 11), Oster),
        // Low Harbour, its houses from `LOW_HOUSES` on, and that of the ball.
        Way(LowHarbour, (6, 25), Cabin(30)),
        Way(Cabin(30), (6, 11), LowHarbour),
        Way(LowHarbour, (14, 25), Cabin(31)),
        Way(Cabin(31), (6, 11), LowHarbour),
        Way(LowHarbour, (29, 25), Cabin(32)),
        Way(Cabin(32), (6, 11), LowHarbour),
        Way(LowHarbour, (21, 16), Saloon),
        Way(Saloon, (14, 23), LowHarbour),
        // Hearthrow and the tower, of which nobody comes back from the top.
        Way(Hearthrow, (21, 7), Tower),
        Way(Tower, (9, 95), Hearthrow),
        Way(Tower, (9, 1), TowerGallery),
        Way(TowerGallery, (9, 15), Tower),
    ]
};

/// The cell of `from` to step on for a shortest way to another area.
pub fn way_out(from: Area, to: Area) -> Option<(i32, i32)> {
    let mut seen = HashSet::from([from]);
    // Each area with the cell that its way starts with.
    let mut next = VecDeque::from([(from, None)]);
    while let Some((area, first)) = next.pop_front() {
        for &Way(_, cell, beyond) in WAYS.iter().filter(|way| way.0 == area) {
            let first = first.or(Some(cell));
            if beyond == to {
                return first;
            }
            if seen.insert(beyond) {
                next.push_back((beyond, first));
            }
        }
    }
    None
}

pub const ELDER: Place = Place(Area::House(0), 6, 7);
pub const RANGER: Place = Place(Area::House(3), 7, 9);
pub const CAPTAIN: Place = Place(Area::Village, 21, 8);
pub const BRAZIER: Place = Place(Area::Village, 21, 15);
pub const KING: Place = Place(Area::Castle, 14, 7);
pub const SHRINE: Place = Place(Area::GateRoad, 23, 12);
pub const MEADOW: Place = Place(Area::GateRoad, 25, 18);
pub const BANDIT: Place = Place(Area::TollBridge, 17, 12);
pub const PIER: Place = Place(Area::Landing, 16, 19);
pub const FROZEN_PIER: Place = Place(Area::FrozenPier, 9, 20);
pub const WATCH: Place = Place(Area::Mountains, 32, 23);
pub const HERMIT: Place = Place(Area::Mountains, 14, 21);
pub const SENTRIES: Place = Place(Area::Mountains, 18, 14);
pub const CHIEF: Place = Place(Area::Mountains, 18, 8);
pub const KEY: Place = Place(Area::Cave, 17, 12);
pub const GATE: Place = Place(Area::Cave, 24, 19);
pub const WYRM: Place = Place(Area::Cave, 31, 8);
/// At the pier of Saltmere, beside Jorun.
pub const JORUN: Place = Place(Area::Haven, 9, 13);
pub const KEEPER: Place = Place(Area::Haven, 17, 13);
/// Before Old Tam on the deck, who wants somebody to hold the rudder.
pub const RUDDER: Place = Place(Area::Deck, 6, 10);
/// Where the lake can be seen, and its chest on the ice.
pub const SHORE: Place = Place(Area::Lake, 14, 14);
pub const LAKE_CHEST: (i32, i32) = (22, 22);
