//! Whether whatever an area has can be walked to at every stage of the story: past whoever
//! stands there at that time, and what is still shut.

use std::collections::{BTreeMap, HashSet};

use rivet_machine::Pad;
use rivet_project::Target;

use super::maps::{self, COUNTER, Cell, ICE, Map};
use super::opens_with;
use super::stages::{Stage, arrivals, stages};

/// Scripts of cells that let whoever steps on them go on, if they want or have won.
const PASSING: [&str; 11] = [
    "sentry",
    "auction",
    "see_the_beds",
    "last_hall",
    "down_from_the_hall",
    "long_table",
    "floor_of_ice",
    "floor_of_mirror",
    "floor_of_lift",
    "floor_of_beds",
    "floor_of_brooms",
];

const SOLID: i32 = 0;
const TALK: i32 = 1;
const TREAD: i32 = 2;

type Rect = (i32, i32, i32, i32);

/// What stands in an area at one stage.
#[derive(Default)]
struct Scene {
    solid: HashSet<Cell>,
    talks: HashSet<Rect>,
    treads: HashSet<Rect>,
    /// Where a journey that was saved here goes on.
    beside_crystal: Option<Cell>,
}

/// An area by its number, and which house it is.
type Inside = (usize, i32);

/// All areas at each stage, as the game places them.
fn scenes(stages: &[Stage], maps: &[Map]) -> Vec<BTreeMap<Inside, Scene>> {
    let steps: String = stages
        .iter()
        .map(|(_, script)| format!("{script} tell_world();"))
        .collect();
    let areas: String = maps
        .iter()
        .map(|map| format!("Area::{},", camel(&map.name)))
        .collect();
    let count = maps.len();
    let declarations = format!(
        "let ALL_AREAS: [Area; {count}] = [{areas}];\n{}",
        include_str!("reach.rv")
    );
    let opening = format!("enter_area(Area::Village, 21, 17, Dir::Up); {steps} log(-200);");
    let mut machine = opens_with(Target::Pc, &opening, &declarations);
    let mut told: Vec<i32> = Vec::new();
    for _ in 0..60_000 {
        machine.step_unseen([Pad(0), Pad(0)]).expect("it runs");
        let lines = machine.take_log().into_iter();
        told.extend(lines.map(|line| line.parse::<i32>().expect("a number")));
        if told.last() == Some(&-200) {
            return told.split(|n| *n == -100).skip(1).map(read_stage).collect();
        }
    }
    panic!("not all areas were seen");
}

fn camel(name: &str) -> String {
    let words = name.split('_');
    words
        .map(|word| word[..1].to_uppercase() + &word[1..])
        .collect()
}

fn read_stage(numbers: &[i32]) -> BTreeMap<Inside, Scene> {
    let mut areas: BTreeMap<Inside, Scene> = BTreeMap::new();
    let mut here = (0, 0);
    let mut numbers = numbers.iter();
    while let Some(&number) = numbers.next() {
        if number == -200 {
            break;
        }
        if number < 0 {
            here = ((-1 - number) as usize, *numbers.next().expect("a house"));
            continue;
        }
        let scene = areas.entry(here).or_default();
        let part = |shift: i32, bits: i32| number >> shift & ((1 << bits) - 1);
        let rect = (part(20, 8), part(12, 8), part(6, 6), part(0, 6));
        match number >> 28 {
            SOLID => {
                scene.solid.insert((rect.0, rect.1));
            }
            TALK => {
                scene.talks.insert(rect);
            }
            TREAD => {
                scene.treads.insert(rect);
            }
            _ => scene.beside_crystal = Some((rect.0, rect.1)),
        }
    }
    areas
}

const STEPS: [Cell; 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

fn covers((x, y, wide, high): Rect, cell: Cell) -> bool {
    (x..x + wide).contains(&cell.0) && (y..y + high).contains(&cell.1)
}

/// An area at one stage, to walk in.
struct Walk<'a> {
    map: &'a Map,
    scene: &'a Scene,
    ends: HashSet<Cell>,
}

impl<'a> Walk<'a> {
    fn new(map: &'a Map, scene: &'a Scene) -> Self {
        let passing = |rect: &Rect| {
            let way = map
                .things
                .iter()
                .find(|thing| thing.name == "way" && thing.at == (rect.0, rect.1));
            way.is_some_and(|way| PASSING.contains(&way.runs.as_str()))
        };
        let ends = scene.treads.iter().filter(|rect| !passing(rect));
        let ends = ends.flat_map(|&(x, y, wide, high)| {
            (0..high).flat_map(move |down| (0..wide).map(move |along| (x + along, y + down)))
        });
        Walk {
            map,
            scene,
            ends: ends.collect(),
        }
    }

    fn free(&self, cell: Cell) -> bool {
        self.map.open.contains(&cell) && !self.scene.solid.contains(&cell)
    }

    /// Where a step ends: on ice only before something that is in the way.
    fn step(&self, (x, y): Cell, (dx, dy): Cell) -> Option<Cell> {
        let mut cell = (x + dx, y + dy);
        if !self.free(cell) {
            return None;
        }
        while self.map.kinds[&cell] == ICE && self.free((cell.0 + dx, cell.1 + dy)) {
            cell = (cell.0 + dx, cell.1 + dy);
        }
        Some(cell)
    }

    /// Every cell where one can stop, and those that lead out of the area.
    fn stops(&self, start: Cell) -> HashSet<Cell> {
        let mut seen = HashSet::from([start]);
        let mut next = vec![start];
        while let Some(cell) = next.pop() {
            for way in STEPS {
                let Some(to) = self.step(cell, way) else {
                    continue;
                };
                if seen.insert(to) && !self.ends.contains(&to) {
                    next.push(to);
                }
            }
        }
        seen
    }

    /// Whether somebody who can stop at `stops` can look at something, over a counter too.
    fn can_talk(&self, stops: &HashSet<Cell>, rect: Rect) -> bool {
        let from = stops.iter().filter(|cell| !self.ends.contains(cell));
        from.into_iter().any(|&(x, y)| {
            STEPS.iter().any(|&(dx, dy)| {
                let mut at = (x + dx, y + dy);
                if self.map.kinds.get(&at) == Some(&COUNTER) {
                    at = (at.0 + dx, at.1 + dy);
                }
                covers(rect, at)
            })
        })
    }

    /// What nobody can get to from a cell.
    fn missing(&self, start: Cell) -> Vec<Rect> {
        let stops = self.stops(start);
        let treads = self
            .scene
            .treads
            .iter()
            .filter(|rect| !stops.iter().any(|cell| covers(**rect, *cell)));
        let talks = self
            .scene
            .talks
            .iter()
            .filter(|rect| !self.can_talk(&stops, **rect));
        let crystal = self
            .scene
            .beside_crystal
            .filter(|cell| !stops.contains(cell));
        let crystal = crystal.map(|(x, y)| (x, y, 1, 1));
        treads.chain(talks).copied().chain(crystal).collect()
    }
}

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
        &[(23, 12), (29, 12), (30, 12), (31, 7), (41, 13)],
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
/// Who stands beyond the river has been past the toll.
const BEYOND_THE_TOLL: Cell = (34, 9);
/// The first row of the tower below the lift, which is the only way between its two parts.
const BELOW_THE_LIFT: i32 = 42;

/// Whatever cannot be reached from each place where the party can come in.
fn out_of_reach(map: &Map, scene: &Scene, from: &[Cell], stage: &str) -> HashSet<Cell> {
    let walk = Walk::new(map, scene);
    let mut missing = HashSet::new();
    for start in from {
        assert!(
            walk.free(*start),
            "{}, {stage}: something is at {start:?}",
            map.name
        );
        let mut found = walk.missing(*start);
        found.retain(|(_, row, ..)| {
            map.name != "tower" || (*row < BELOW_THE_LIFT) == (start.1 < BELOW_THE_LIFT)
        });
        missing.extend(found.into_iter().map(|(x, y, ..)| (x, y)));
    }
    missing
}

/// What has to be shut in a map at a stage, if it is there at all.
fn shut(map: &Map, scene: &Scene, at: usize, stages: &[Stage]) -> HashSet<Cell> {
    let still = |until: &str| {
        let opens = stages.iter().position(|(name, _)| *name == until);
        at < opens.unwrap_or_else(|| panic!("no stage is called {until}"))
    };
    let listed = SHUT
        .iter()
        .filter(|(name, until, _)| *name == map.name && still(until));
    let cells = listed.flat_map(|(.., cells)| *cells).copied();
    let dry = (map.name == AT_LOW_WATER.0).then_some(AT_LOW_WATER.1);
    let there = |cell: &Cell| {
        let mut rects = scene.treads.iter().chain(&scene.talks);
        rects.any(|&(x, y, ..)| (x, y) == *cell) || scene.beside_crystal == Some(*cell)
    };
    cells.chain(dry).filter(there).collect()
}

fn everything_can_be_reached(oster_first: bool) {
    let maps = maps::maps();
    let stages = stages(oster_first);
    let toll = stages.iter().position(|(name, _)| *name == "past the toll");
    for (at, areas) in scenes(&stages, &maps).iter().enumerate() {
        for ((area, house), scene) in areas {
            let (map, name) = (&maps[*area], stages[at].0);
            // One hero alone goes nowhere else, and at the ball that means other guests.
            if name == "Finn follows the trail" && map.name != "mountains" {
                continue;
            }
            let from = arrivals(&map.name).iter().copied();
            let from = from.filter(|cell| {
                Some(at) >= toll || map.name != "toll_bridge" || *cell != BEYOND_THE_TOLL
            });
            let missing = out_of_reach(map, scene, &from.collect::<Vec<_>>(), name);
            let shut = shut(map, scene, at, &stages);
            let caught: Vec<_> = missing.difference(&shut).collect();
            assert!(
                caught.is_empty(),
                "{} {house}, {name}: no way to {caught:?}",
                map.name
            );
            let open: Vec<_> = shut.difference(&missing).collect();
            assert!(
                open.is_empty(),
                "{} {house}, {name}: a way to {open:?}",
                map.name
            );
        }
    }
}

#[test]
fn everything_can_be_reached_with_brightholm_first() {
    everything_can_be_reached(false);
}

#[test]
fn everything_can_be_reached_with_oster_first() {
    everything_can_be_reached(true);
}
