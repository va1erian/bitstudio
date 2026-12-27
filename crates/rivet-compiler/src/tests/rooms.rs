//! Rooms: levels that are open at once, each at a place, turned and mirrored.

use rivet_mir::HalOp;

use super::levels::{GEM, HALL, calls, logs, problems, ran, try_compile};

const ONE: f64 = 65536.0;

/// Logs a number so that [`units`] gives it again.
const TOLD: &str = "fn told(x: fix) { log((x * 256.0) as i32); }";

fn units(told: i32) -> f64 {
    f64::from(told) / 256.0
}

/// Where a place of a level is in a room that is mirrored and turned to the right.
fn turned([x, y, z]: [f64; 3], quarters: u32, mirrored: bool) -> [f64; 3] {
    let mut at = [if mirrored { -x } else { x }, y, z];
    for _ in 0..quarters {
        // What was ahead is on the right.
        at = [at[2], at[1], -at[0]];
    }
    at
}

/// All ways that a room can be there.
pub(super) fn ways() -> impl Iterator<Item = (u32, bool)> {
    (0..8).map(|way| (way % 4, way > 3))
}

pub(super) fn written([x, y, z]: [f64; 3]) -> String {
    format!("vec({x:.4}, {y:.4}, {z:.4})")
}

/// Opens the level only as one more room, 20 units ahead and a little up and aside.
pub(super) fn added(quarters: u32, mirrored: bool) -> String {
    format!("space.close(); space.add(L, vec(2.5, 0.25, 20.0), {quarters}, {mirrored});")
}

const ROOM_AT: [f64; 3] = [2.5, 0.25, 20.0];

/// Where a place of the level is in the room of [`added`].
pub(super) fn in_room(at: [f64; 3], quarters: u32, mirrored: bool) -> [f64; 3] {
    let at = turned(at, quarters, mirrored);
    [0, 1, 2].map(|axis| at[axis] + ROOM_AT[axis])
}

#[test]
fn meshes_are_mirrored_and_turned_with_their_room() {
    let level = format!("{HALL}put crate 3 0.5 5 yaw=3000 pitch=500");
    let drawn = |start: &str| {
        let recorder = ran(&level, &format!("on start {{ {start} }}"), 1);
        let turns = calls(&recorder, HalOp::Transform);
        let meshes = calls(&recorder, HalOp::Mesh);
        assert_eq!((turns.len(), meshes.len()), (1, 1), "{start}");
        (turns[0].to_vec(), meshes[0][3])
    };
    let (alone, is_mirrored) = drawn("space.open(L);");
    assert_eq!(is_mirrored, 0);
    for (quarters, mirrored) in ways() {
        let (found, is_mirrored) = drawn(&added(quarters, mirrored));
        assert_eq!(is_mirrored, i32::from(mirrored));
        for column in 0..3 {
            // What the console calls down is up here.
            let way = [0, 3, 6].map(|row| f64::from(alone[row + column]));
            let expected = turned(way, quarters, mirrored);
            let is = [0, 3, 6].map(|row| f64::from(found[row + column]));
            assert_eq!(is, expected, "{quarters} {mirrored}");
        }
        let [x, y, z] = in_room([3.0, 0.5, 5.0], quarters, mirrored).map(|part| part * ONE);
        assert_eq!(found[9..], [x as i32, -y as i32, z as i32]);
    }
}

#[test]
fn one_goes_in_a_room_as_in_its_level() {
    let level = format!(
        "{HALL}put room 0 0 0\nput ramp -4 0 1 yaw=16384\nput crate 3 0 -2 yaw=5000\nput crate 5 0 3"
    );
    let steps = [
        ([-4.0, 3.0, 0.5], [3.0, 0.0, 0.5]),
        ([-3.1, 3.0, 1.2], [-9.0, 0.0, -2.0]),
        ([0.0, 0.5, 0.0], [6.0, 0.0, -4.0]),
        ([3.0, 3.0, 2.2], [4.0, 0.0, 9.0]),
        ([7.0, 0.5, -5.0], [3.0, 0.0, -3.0]),
    ];
    let walk =
        |open: &str, of: &dyn Fn([f64; 3]) -> [f64; 3], way: &dyn Fn([f64; 3]) -> [f64; 3]| {
            let mut body = open.to_owned();
            for (from, step) in steps {
                let (from, step) = (written(of(from)), written(way(step)));
                body += &format!(
                    "told(space.floor({from})); let to = space.slide({from}, {step}, 0.6, 1.0);
                 told(to.x); told(to.y); told(to.z);"
                );
            }
            // Each step needs a name of its own.
            let mut count = 0;
            while body.contains("let to =") {
                count += 1;
                let from = body.find("let to =").expect("there is one");
                let to = body[from + 8..]
                    .find("let to =")
                    .map_or(body.len(), |at| from + 8 + at);
                let part = body[from..to].replace("to.", &format!("to{count}."));
                let part = part.replacen("let to =", &format!("let to{count} ="), 1);
                body.replace_range(from..to, &part);
            }
            logs(&level, TOLD, &body)
        };
    let alone = walk("", &|at| at, &|way| way);
    for (quarters, mirrored) in ways() {
        let found = walk(
            &added(quarters, mirrored),
            &|at| in_room(at, quarters, mirrored),
            &|way| turned(way, quarters, mirrored),
        );
        for (is, was) in found.chunks(4).zip(alone.chunks(4)) {
            let to = in_room(
                [units(was[1]), units(was[2]), units(was[3])],
                quarters,
                mirrored,
            );
            let expected = [units(was[0]) + ROOM_AT[1], to[0], to[1], to[2]];
            for (is, expected) in is.iter().zip(expected) {
                let far = (units(*is) - expected).abs();
                assert!(
                    far < 0.01,
                    "{quarters} {mirrored}: {} for {expected}",
                    units(*is)
                );
            }
        }
    }
}

#[test]
fn rooms_are_apart_and_things_go_with_theirs() {
    let level = format!("{HALL}near 50\nput room 0 0 0\nthing gem 1 0 2 n=5");
    let body = "
        let first = space.add(L, vec(20.0, 0.0, 1.0), 1, false);
        let second = space.add(L, vec(0.0, 2.0, 30.0), 0, true);
        log(first as i32); log(second as i32); gems();
        space.remove(first); space.remove(first); space.remove(77); space.remove(0);
        gems(); log(things.count(L, gem));
        log(space.floor(vec(20.0, 1.0, 0.0)) as i32);
        log(space.floor(vec(0.0, 3.0, 30.0)) as i32);
        log(space.add(L, vec(0.0, 0.0, 0.0), 0, false) as i32);
        space.close(); gems(); log(space.floor(vec(0.0, 3.0, 0.0)) as i32);";
    let level = level.replace("thing gem", "thing always_gem");
    let gem = GEM.replace("@place fn gem", "@place(always) fn always_gem");
    let body = body.replace("L, gem", "L, always_gem");
    let gem = gem + " fn gems() { let mut n = 0; for (g: Gem) { n += 1; } log(n as i32); }";
    let found = logs(&level, &gem, &body);
    let expected = [
        [5, 1000, 2].as_slice(),
        &[5, 22000, 0],
        &[5, -1000, 32],
        &[2, 3, 3, 2, 1, -1000, 2],
        &[5, 1000, 2],
        &[2, 0, -1000],
    ];
    assert_eq!(found, expected.concat());
}

#[test]
fn nothing_is_left_of_a_room_that_its_own_things_closed() {
    let level = "thing trap 1 0 2\nthing trap 2 0 2";
    for close in ["space.close();", "space.remove(1);"] {
        let source = format!(
            "struct Trap {{}}
             @place(always) fn trap(at: vec) -> Entity {{
                 {close}
                 spawn(Pos {{ at: at }}, Trap {{}})
             }}
             fn traps() {{ let mut n = 0; for (t: Trap) {{ n += 1; }} log(n as i32); }}"
        );
        let body = "traps(); space.close(); traps();";
        assert_eq!(logs(level, &source, body), [0, 0], "{close}");
    }
}

#[test]
fn a_yaw_of_a_thing_is_turned_with_its_room() {
    let level = "thing post 1 0 2 yaw=1000";
    let post = "struct Post {} @place(always) fn post(at: vec, yaw: u16) { log(yaw as i32); }";
    for (quarters, mirrored) in ways() {
        let body = added(quarters, mirrored);
        let own = if mirrored { 64536 } else { 1000 };
        let expected = (own + quarters * 16384) % 65536;
        assert_eq!(logs(level, post, &body), [1000, expected as i32]);
    }
}

#[test]
fn things_of_the_same_level_come_back_each_in_its_room() {
    let level = "near 6\nthing gem 0 0 0";
    let source = format!(
        "{GEM} on start {{ space.open(L); space.add(L, vec(30.0, 0.0, 0.0), 2, true); }}
         system walk {{
            if screen.ticks < 40 {{ camera.at.x += 1.0; }} else {{ camera.at.x -= 1.0; }}
         }}"
    );
    let places: Vec<i32> = ran(level, &source, 90).logs;
    let made: Vec<i32> = places.chunks(3).map(|made| made[1]).collect();
    assert_eq!(made, [0, 30000, 30000, 0]);
}

#[test]
fn there_are_eight_rooms_and_free_ones_are_used_again() {
    let body = "let mut last = 0 as u8;
        for n in 0..8 { last = space.add(L, vec(0.0, 0.0, 0.0), 0, false); }
        log(last as i32); space.remove(3); space.remove(8);
        for n in 0..3 { log(space.add(L, vec(0.0, 0.0, 0.0), 0, false) as i32); }";
    assert_eq!(logs("near 4", "", body), [0, 3, 8, 0]);
}

/// A room with a crate that has a name and one that has none.
fn doors() -> String {
    format!(
        "{HALL}put room 0 0 0\nput crate 3 0 0 name=door\nput crate 3 2 0 name=lamp\nput crate -3 0 0"
    )
}

const TOP_OF: &str = "fn top(x: fix) { log(space.floor(vec(x, 9.0, 0.0)) as i32);
    told(space.slide(vec(x - 2.0, 0.5, 0.0), vec(1.0, 0.0, 0.0), 0.5, 1.0).x); }";

#[test]
fn a_mesh_with_a_name_is_switched_with_its_floors_and_walls() {
    let body = "top(3.0); space.switch(1, \"lamp\", false); top(3.0);
        space.switch(1, \"door\", false); top(3.0); top(-3.0);
        space.switch(1, \"door\", true); top(3.0);
        space.switch(0, \"door\", false); space.switch(2, \"door\", false);
        space.switch(9, \"door\", false); top(3.0);
        space.switch(1, \"door\", false); space.open(L); top(3.0);";
    let found = logs(&doors(), &format!("{TOLD} {TOP_OF}"), body);
    let (shut, open, left) = (384, 512, -1152);
    let expected = [
        4, shut, 2, shut, 0, open, 2, left, 2, shut, 2, shut, 4, shut,
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_mesh_that_is_switched_off_is_only_gone_in_its_room() {
    let level =
        "mesh crate crate.mesh\nput crate 0 0 9 name=a\nput crate 2 0 9 name=b\nput crate 4 0 9";
    let source = "on start {
        space.open(L); let other = space.add(L, vec(0.0, 0.0, 1.0), 0, false);
        space.switch(other, \"b\", false); space.switch(1, \"a\", false); }";
    let recorder = ran(level, source, 1);
    let places = calls(&recorder, HalOp::Transform).into_iter();
    let places: Vec<_> = places.map(|turn| [turn[9] >> 16, turn[11] >> 16]).collect();
    assert_eq!(places, [[2, 9], [4, 9], [0, 10], [4, 10]]);
}

#[test]
fn walls_hold_off_what_is_up_to_six_units_large() {
    // Four squares and more from wall to wall.
    let level = format!("{HALL}put room -14 0 0 yaw=16384\nput room 14 0 0 yaw=16384");
    let pushed = |from: &str, way: &str, reach: &str| -> [f64; 2] {
        let body = format!(
            "let to = space.slide(vec({from}), vec({way}), {reach}, 1.0);
             told(to.x); told(to.z);"
        );
        let found = logs(&level, TOLD, &body);
        [0, 1].map(|n| units(found[n]))
    };
    for reach in [0.5_f64, 2.0, 2.5, 4.0, 5.5] {
        // The walls are at 20 and 8.
        let [x, z] = pushed("14.0, 0.5, 0.0", "5.9, 0.0, 0.0", &format!("{reach:.1}"));
        assert!(
            (x - (20.0 - reach).min(19.9)).abs() < 0.01 && z.abs() < 0.01,
            "{reach}: {x} {z}"
        );
        let [x, z] = pushed("14.0, 0.5, 0.0", "0.0, 0.0, 7.5", &format!("{reach:.1}"));
        assert!(
            (z - (8.0 - reach).min(7.5)).abs() < 0.01 && (x - 14.0).abs() < 0.01,
            "{reach}: {x} {z}"
        );
    }
    // Whoever wants more gets six.
    let [x, _] = pushed("14.0, 0.5, 0.0", "0.5, 0.0, 0.0", "9.0");
    assert!((x - 14.0).abs() < 0.01, "{x}");
}

#[test]
fn mistakes_with_names_are_reported() {
    let switch = |name: &str| format!("on start {{ space.switch(space.open(L), {name}, true); }}");
    let is = "no level has a mesh with the name `gate`";
    assert_eq!(problems(&doors(), &switch("\"gate\"")), [is]);
    let is = "expected the name of a mesh in a level, like `\"door\"`";
    assert_eq!(problems(&doors(), &switch("3")), [is]);
    // What is wrong with the level is enough to know.
    let found = problems("put\nput crate 0 0 0 name=gate", &switch("\"gate\""));
    assert_eq!(found.len(), 1, "{found:?}");
    let start = "on start { space.open(L); }";
    let level = "mesh crate crate.mesh\nput crate 0 0 0 name=a-b";
    let is = "l.level:2: `a-b` is no name of letters, digits and `_`";
    assert_eq!(problems(level, start), [is]);
    let mut level = "mesh crate crate.mesh\n".to_owned();
    for name in 0..256 {
        level += &format!("put crate 0 0 0 name=n{name}\n");
    }
    let is = "l.level:257: the levels of a program have at most 255 names of meshes";
    assert_eq!(problems(&level, start), [is]);
}

#[test]
fn tables_of_levels_go_beyond_what_a_console_for_2d_has_room_for() {
    let level = "mesh many many.mesh\n".to_owned() + &"put many 0 0 0\n".repeat(2);
    let source = "on start { space.open(L); log(space.floor(vec(1.0, 1.0, 1.0)) as i32); }";
    let program = try_compile(&level, source).expect("there is room");
    let squares = program
        .tables
        .iter()
        .find(|table| table.name == "__SQUARE_HAS");
    // Each of the floors is in twelve squares.
    assert_eq!(squares.expect("there are floors").data.len(), 2 * 12 * 2048);
}
