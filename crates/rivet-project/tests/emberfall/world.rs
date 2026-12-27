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
    Coast,
    Haven,
    GateRoad,
    TollBridge,
    EastRoad,
    OldShrine,
    Landing,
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
            5 => Area::Coast,
            6 => Area::Haven,
            7 => Area::GateRoad,
            8 => Area::TollBridge,
            9 => Area::EastRoad,
            10 => Area::OldShrine,
            // At high and at low water.
            11 | 12 => Area::Landing,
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
        Castle, Cave, Coast, EastRoad, GateRoad, Haven, House, Landing, Mountains, OldShrine,
        TollBridge, Village,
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
        Way(Coast, (21, 13), Haven),
        Way(Haven, (15, 25), Coast),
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
pub const BEACH: Place = Place(Area::Coast, 9, 21);
pub const WATCH: Place = Place(Area::Mountains, 32, 23);
pub const HERMIT: Place = Place(Area::Mountains, 14, 21);
pub const SENTRIES: Place = Place(Area::Mountains, 18, 14);
pub const CHIEF: Place = Place(Area::Mountains, 18, 8);
pub const KEY: Place = Place(Area::Cave, 17, 12);
pub const GATE: Place = Place(Area::Cave, 24, 19);
pub const WYRM: Place = Place(Area::Cave, 31, 8);
pub const KEEPER: Place = Place(Area::Haven, 17, 13);
/// The gate of Saltmere, which a party that has landed can walk to.
pub const SALTMERE: (i32, i32) = (21, 13);
