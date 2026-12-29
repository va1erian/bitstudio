//! What stands in the areas is written in their maps, where the map editor shows it.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::read_to_string;

use super::ROOT;

pub type Cell = (i32, i32);

/// Kinds of ground in `GROUND_TILES` on which one can walk, as in `OPEN` of `src/walk.rv`.
const OPEN: [usize; 6] = [0, 1, 2, 3, 4, 8];
/// The kinds over which one can talk, and on which one slides.
pub const COUNTER: usize = 7;
pub const ICE: usize = 8;
/// How many kinds there are.
const KINDS: usize = 9;

const LANDS: [&str; 15] = [
    "gate_road",
    "toll_bridge",
    "east_road",
    "old_shrine",
    "landing",
    "landing_low",
    "frozen_pier",
    "lake",
    "watchtower",
    "cellar",
    "haven",
    "slag_road",
    "oster",
    "low_harbour",
    "hearthrow",
];

/// A line that places something.
pub struct Thing {
    pub name: String,
    /// The script that it runs.
    pub runs: String,
    pub at: Cell,
    pub wide: i32,
    pub high: i32,
}

/// A map of the game: the cells one can walk on, and what stands in it.
pub struct Map {
    pub name: String,
    /// The area that it is for: behind a door, the same for many maps.
    pub area: String,
    size: Cell,
    /// The kind of ground in each cell that has one.
    pub kinds: HashMap<Cell, usize>,
    pub open: HashSet<Cell>,
    pub things: Vec<Thing>,
}

/// The names of the maps behind the doors, by the number of the house.
fn room_names() -> Vec<String> {
    let rooms = read_to_string(format!("{ROOT}/src/rooms.rv")).expect("the rooms");
    let table = rooms.split("ROOM_MAPS").nth(1).expect("the maps");
    let table = table.split_once("= [").expect("a table").1;
    let table = table.split_once(']').expect("its end").0;
    let names = table
        .split([',', '\n'])
        .filter_map(|it| it.trim().strip_suffix("_MAP"));
    names.map(str::to_lowercase).collect()
}

/// The names of the maps in the order of `Area`. The table can have another.
fn names() -> Vec<String> {
    let world = read_to_string(format!("{ROOT}/src/world.rv")).expect("the areas");
    let table = world.split("AREA_MAPS").nth(1).expect("the maps");
    let table = table.split_once("= [").expect("a table").1;
    let table = table.split_once(']').expect("its end").0;
    let map_of = |area: String| {
        let mut entries = table
            .split([',', '\n'])
            .filter_map(|it| it.split_once(": "));
        let map = entries.find(|(name, _)| name.trim() == area);
        let (_, map) = map.unwrap_or_else(|| panic!("no map for {area}"));
        map.trim_end_matches("_MAP").to_lowercase()
    };
    let areas = super::console::members("world.rv", "Area");
    areas.into_iter().map(map_of).collect()
}

/// The first tile of each kind of ground in each area.
fn grounds() -> Vec<Vec<i32>> {
    let source = read_to_string(format!("{ROOT}/src/ground.rv")).expect("the grounds");
    let table = source.split("= [").nth(1).expect("a table");
    let table = table.split_once(']').expect("its end").0;
    let numbers = table
        .split([',', '\n'])
        .filter_map(|n| n.trim().parse().ok());
    let numbers: Vec<i32> = numbers.collect();
    numbers.chunks(KINDS).map(<[i32]>::to_vec).collect()
}

fn read(name: &str, ground: &[i32]) -> Map {
    let source = read_to_string(format!("{ROOT}/maps/{name}.map")).expect("a map");
    let mut lines = source.lines().filter(|line| !line.starts_with('#'));
    let head: Vec<&str> = lines.next().expect("a size").split(' ').collect();
    let size = |at: usize| head[at].parse::<i32>().expect("a number") / 2;
    let (wide, high) = (size(1), size(2));
    let rows: Vec<Vec<&str>> = (0..high * 2)
        .map(|_| lines.next().expect("a row").split_whitespace().collect())
        .collect();
    let kind_of = |(x, y): Cell| {
        let tile = rows[y as usize * 2][x as usize * 2].parse::<i32>().ok()?;
        Some(((x, y), ground.iter().rposition(|first| tile >= *first)?))
    };
    let cells = (0..high).flat_map(|y| (0..wide).map(move |x| (x, y)));
    let kinds: HashMap<Cell, usize> = cells.filter_map(kind_of).collect();
    let open = kinds.iter().filter(|(_, kind)| OPEN.contains(kind));
    Map {
        name: name.to_owned(),
        area: name.to_owned(),
        size: (wide, high),
        open: open.map(|(cell, _)| *cell).collect(),
        kinds,
        things: lines.filter_map(thing).collect(),
    }
}

fn thing(line: &str) -> Option<Thing> {
    let words = rivet_assets::words(line.strip_prefix("thing ")?);
    let cell = |at: usize| words[at].parse::<i32>().expect("a place") / 16;
    let of = |key: &str| {
        let value = words.iter().find_map(|word| word.strip_prefix(key));
        value.map_or(1, |value| value.parse().expect("a size"))
    };
    // Of a call, the function.
    let script = |key: &str| {
        let value = words.iter().find_map(|word| word.strip_prefix(key))?;
        value.split('(').next()
    };
    Some(Thing {
        name: words[0].to_owned(),
        runs: script("to=").or(script("says=")).unwrap_or("").to_owned(),
        at: (cell(1), cell(2)),
        wide: of("wide="),
        high: of("high="),
    })
}

pub fn maps() -> Vec<Map> {
    let (names, grounds) = (names(), grounds());
    assert_eq!(names.len(), grounds.len());
    names
        .iter()
        .zip(&grounds)
        .map(|(name, ground)| read(name, ground))
        .collect()
}

/// What is behind the doors, by the number of the house.
pub fn rooms() -> Vec<Map> {
    let (names, grounds) = (names(), grounds());
    let room = |name: String| {
        let area = name.split('_').next().expect("a name").to_owned();
        let at = names.iter().position(|name| *name == area);
        Map {
            area,
            ..read(&name, &grounds[at.expect("an area")])
        }
    };
    room_names().into_iter().map(room).collect()
}

/// Every map once.
pub fn all() -> Vec<Map> {
    let mut maps = maps();
    for room in rooms() {
        if maps.iter().all(|map| map.name != room.name) {
            maps.push(room);
        }
    }
    maps
}

/// The one of an area by its number; behind a door, of that house.
pub fn of<'a>(maps: &'a [Map], rooms: &'a [Map], area: usize, house: i32) -> &'a Map {
    let map = &maps[area];
    if ["house", "parlour", "cabin"].contains(&map.name.as_str()) {
        &rooms[house as usize]
    } else {
        map
    }
}

/// The maps of the open lands, which go on beyond their rim.
fn lands() -> impl Iterator<Item = Map> {
    maps()
        .into_iter()
        .filter(|map| LANDS.contains(&map.name.as_str()))
}

impl Map {
    /// The cells of all ways out.
    fn ways(&self) -> HashSet<Cell> {
        let ways = self.things.iter().filter(|thing| thing.name == "way");
        ways.flat_map(|way| {
            let (x, y) = way.at;
            (0..way.high)
                .flat_map(move |down| (0..way.wide).map(move |right| (x + right, y + down)))
        })
        .collect()
    }

    /// The open cells that can be reached from one.
    fn part_of(&self, start: Cell) -> HashSet<Cell> {
        let mut seen = HashSet::from([start]);
        let mut next = VecDeque::from([start]);
        while let Some((x, y)) = next.pop_front() {
            for cell in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if self.open.contains(&cell) && seen.insert(cell) {
                    next.push_back(cell);
                }
            }
        }
        seen
    }
}

#[test]
fn every_map_says_what_stands_in_it() {
    for map in all() {
        let things = map
            .things
            .iter()
            .filter(|thing| thing.name != "save_crystal");
        assert!(
            things.count() > 0,
            "{}: nothing is placed in the map",
            map.name
        );
    }
}

/// Whoever fills an area from code, cell by cell, hides it from the map editor.
#[test]
fn no_script_fills_an_area() {
    let files = std::fs::read_dir(format!("{ROOT}/src")).expect("the scripts");
    for file in files {
        let path = file.expect("a script").path();
        let source = read_to_string(&path).expect("text");
        assert!(!source.contains("fn fill_"), "{}", path.display());
    }
}

/// Nobody walks out of the picture: where a land is open at its rim, a way leads on.
#[test]
fn the_rim_of_a_land_is_closed_or_a_way() {
    for map in lands() {
        let ways = map.ways();
        for (x, y) in &map.open {
            let rim = *x == 0 || *y == 0 || x + 1 == map.size.0 || y + 1 == map.size.1;
            assert!(!rim || ways.contains(&(*x, *y)), "{}: {x}, {y}", map.name);
        }
    }
}

/// Whatever the maps of the lands place can be walked to from a way out.
#[test]
fn chests_and_ways_of_the_lands_can_be_reached() {
    // At high water, the chest at the landing is on the wrong side of it.
    for map in lands().filter(|map| map.name != "landing") {
        let first = map.things.iter().find(|thing| thing.name == "way");
        let part = map.part_of(first.expect("a way").at);
        for thing in &map.things {
            if ["way", "treasure", "someone"].contains(&thing.name.as_str()) {
                assert!(
                    part.contains(&thing.at),
                    "{}: {} at {:?}",
                    map.name,
                    thing.name,
                    thing.at
                );
            }
        }
    }
}

/// A chest in a wall is seen and never opened.
#[test]
fn every_chest_stands_on_open_ground() {
    let mut walled = Vec::new();
    for map in all() {
        let chests = map.things.iter().filter(|thing| thing.name == "treasure");
        for chest in chests.filter(|chest| !map.open.contains(&chest.at)) {
            walled.push(format!("{}: {:?}", map.name, chest.at));
        }
    }
    assert!(walled.is_empty(), "{walled:?}");
}
