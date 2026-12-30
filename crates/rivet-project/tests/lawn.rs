//! Races in `examples/lawn`, from the title to the results. What a car can do has tests in
//! Rivet, in `examples/lawn/tests`.

use rivet_machine::script::Script;
use rivet_project::{Game, Project, Target, Unsaved};

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/lawn");
/// Leaves the title, and the choice of a track. A PlayStation may still load it, so it presses more than once.
fn starts() -> String {
    (4..20)
        .map(|n| format!("{} 1 a\n{} 1 none\n", n * 20, n * 20 + 5))
        .collect()
}

fn source(name: &str) -> String {
    std::fs::read_to_string(format!("{FOLDER}/src/{name}")).expect("a source")
}

/// The game on one of its tracks with somebody who drives, and with `probe` behind it.
fn driven(track: u16, probe: &str) -> Unsaved {
    let hands = [
        (
            "fn drive_player() {",
            "fn drive_player() {\n    move_hands();",
        ),
        ("pad.stick.x", "hand_x"),
        ("pad.b || pad.r || pad.l", "hand_slides"),
        ("pad.b", "hand_slides"),
        ("pad.a", "hand_gas"),
    ];
    let player = hands.iter().fold(source("player.rv"), |code, (from, to)| {
        assert!(code.contains(from), "{from}");
        code.replace(from, to)
    });
    let main = source("main.rv");
    assert!(main.contains("open_track(0);"));
    let main = main.replace("open_track(0);", &format!("open_track({track});"))
        + "\n"
        + include_str!("lawn/driver.rv")
        + "\n"
        + probe;
    Unsaved::from([
        ("src/player.rv".into(), player.into()),
        ("src/main.rv".into(), main.into()),
    ])
}

/// What the game logs in so many frames, and what it last logged before each picture that had no room for a face.
fn played(files: &Unsaved, frames: u32, target: Target) -> (Vec<i32>, Vec<i32>) {
    let project = Project::open(FOLDER).expect("the example");
    let program = project.check(target, files).expect("it is right");
    let mut machine = Game::build(&program)
        .expect("it fits")
        .machine()
        .expect("it loads");
    let script = Script::parse(&starts()).expect("a script");
    let (mut lines, mut left_out) = (Vec::<i32>::new(), Vec::new());
    for frame in 0..frames {
        machine.step(script.pads(frame)).expect("it runs");
        let log = machine.take_log();
        lines.extend(
            log.iter()
                .map(|line| line.parse::<i32>().expect("a number")),
        );
        if machine.lacks().faces {
            left_out.push(lines.last().copied().unwrap_or(-1));
        }
    }
    (lines, left_out)
}

/// Logs the time of each car, once all have one, and then the place of the player.
const TELLS_TIMES: &str = "let mut told: bool = false;
    system tell_times if mode == Mode::Results && arrived == CARS && !told {
        told = true;
        for i in 0..CARS { log(done[i]); }
        log(place_of(ADA) as i32 + 1);
    }";

/// The place of the player in a whole race, once everybody has arrived about when they should.
fn place_in_race(track: u16, probe: &str) -> i32 {
    let (lines, _) = played(&driven(track, probe), 6800, Target::Pc3d);
    let (place, times) = lines.split_last().expect("they arrive");
    assert_eq!(times.len(), 6);
    // Three laps take more than a minute, and nobody is far behind.
    assert!(
        times.iter().all(|time| (3600..6500).contains(time)),
        "{times:?}"
    );
    *place
}

/// Whoever drifts is among the first, and everybody arrives.
fn race_on(track: u16) {
    // Without items, as they bring luck into it.
    let probe = format!(
        "{TELLS_TIMES}
        system take_parcels {{ for (parcel: mut Parcel) {{ parcel.away = 9; }} }}"
    );
    let place = place_in_race(track, &probe);
    assert!(place <= 3, "{place}");
}

#[test]
fn everybody_arrives_in_a_race_with_items() {
    for track in 0..4 {
        place_in_race(track, TELLS_TIMES);
    }
}

#[test]
fn a_race_in_the_garden() {
    race_on(0);
}

#[test]
fn a_race_in_the_office() {
    race_on(1);
}

#[test]
fn a_race_in_the_street() {
    race_on(2);
}

#[test]
fn a_race_at_the_airport() {
    race_on(3);
}

/// The race goes on as fast on a console that is late with its pictures.
fn is_as_fast(track: u16, target: Target, frames: u32) {
    // The clock of the race, and how far the player and the last car are, twice.
    let probe = "let mut asked: i32 = 200;
        system tell_way if mode == Mode::Race && clock >= asked {
            asked += 250;
            log(screen.ticks as i32);
            log(clock);
            log(passed[ADA] as i32);
            log(passed[order[CARS - 1]] as i32);
        }";
    let (lines, _) = played(&driven(track, probe), frames, target);
    let [
        ticks,
        clock,
        player,
        last,
        later,
        clock_later,
        player_later,
        last_later,
        ..,
    ] = lines[..]
    else {
        panic!("too few lines: {lines:?}");
    };
    // A console may be late with its pictures, but not with the race.
    let (passed, raced) = (later - ticks, clock_later - clock);
    assert!(
        (passed - raced).abs() <= 8,
        "{target:?}: {raced} of {passed} frames"
    );
    assert!(player_later - player > 18, "{target:?}: {lines:?}");
    assert!(last_later - last > 18, "{target:?}: {lines:?}");
}

#[test]
fn the_race_is_as_fast_on_a_playstation() {
    for track in [0, 2] {
        is_as_fast(track, Target::Ps1, 1300);
    }
}

#[test]
fn the_race_is_as_fast_inside_on_a_playstation() {
    for track in [1, 3] {
        is_as_fast(track, Target::Ps1, 1300);
    }
}

#[test]
fn the_race_is_as_fast_on_a_nintendo_64() {
    for track in [0, 2] {
        is_as_fast(track, Target::Nintendo64, 800);
    }
}

#[test]
fn the_race_is_as_fast_inside_on_a_nintendo_64() {
    for track in [1, 3] {
        is_as_fast(track, Target::Nintendo64, 800);
    }
}

/// Every way one can look on a track has room for all faces.
fn has_room_for_all_faces(track: u16) {
    // From each stop in eight directions, with the player and two others before the camera. `drive_rival` and the
    // player are left out, so that they stay there.
    let probe = "let mut view: u16 = 0;
        system look_around {
            mode = Mode::Grid;
            let stop = (view >> 4) % stops;
            let way = way_at(stop) + (view >> 1 & 7) * 8192;
            if view & 1 == 0 {
                for i in 0..CARS {
                    let aside = ahead(way + 16384) * (i as fix * 2.2);
                    let row = ahead(way) * (if i < 3 { 0.0 } else { -20.0 });
                    put_car(i, stop_at(stop) + aside + row, way);
                    next_stop[i] = after(stop, 1);
                    wound[i] = WOUND;
                }
                // Also with all that items bring onto the road.
                for n in 0..BALLS {
                    ball_left[n] = ROLLS_FOR;
                    ball_at[n] = at[n] + ahead(way) * 6.0 + vec(0.0, BALL_RADIUS, 0.0);
                }
                jump_camera();
            }
            log(view as i32);
            view += 1;
        }";
    let looks = 190 * 16;
    // The PC has room for more, and says what a console would leave out. So it sees as far as one here.
    let mut files = driven(track, probe);
    files.insert("src/sight.pc.rv".into(), source("sight.rv").into());
    let (lines, left_out) = played(&files, looks, Target::Pc3d);
    assert!(lines.last() >= Some(&(looks as i32 - 20)));
    assert_eq!(left_out, [0; 0], "these views have no room for all faces");
}

#[test]
fn every_way_one_can_look_in_the_garden_has_room() {
    has_room_for_all_faces(0);
}

#[test]
fn every_way_one_can_look_in_the_office_has_room() {
    has_room_for_all_faces(1);
}

#[test]
fn every_way_one_can_look_in_the_street_has_room() {
    has_room_for_all_faces(2);
}

#[test]
fn every_way_one_can_look_at_the_airport_has_room() {
    has_room_for_all_faces(3);
}
