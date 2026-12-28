//! The five rivals: that nobody is robbed by them, that each of them can win, and that they do
//! what one is told about them.

use super::*;

/// The cars, in the order of `tempers.rv`.
const BRUNO: usize = 1;
const CLARA: usize = 2;
const DIEGO: usize = 3;
const EMMA: usize = 4;
const FRANK: usize = 5;

/// A copy without waits between the races, which tells how each of them ended: the cars from
/// the first to the last.
fn races(name: &str, track: u16, spy: &str) -> PathBuf {
    let copy = with_spy(name, spy);
    choose_track(&copy, track);
    let patience = "let PATIENCE: u16 = ";
    replace(
        &copy,
        "main.rv",
        &format!("{patience}600;"),
        &format!("{patience}1;"),
    );
    let number = "front.number(left, y, i as i32 + 1, 1);";
    replace(&copy, "race.rv", number, "log(car as i32);");
    copy
}

/// What so many races without a player tell.
fn told(copy: &Path, races: usize) -> Vec<i32> {
    let mut machine = start(copy, Target::Pc);
    let mut told = Vec::new();
    // A race takes about 7000 frames, and 1000 of them are more than any track needs besides.
    for _ in 0..races * 9000 {
        machine.step_unseen([Pad(0); 2]).expect("it runs");
        told.extend(logged(&mut *machine));
        if told.iter().filter(|&&each| each < CARS).count() == races * 6 {
            return told;
        }
    }
    panic!("the races did not end");
}

/// Numbers below are cars; what spies tell besides is more.
const CARS: i32 = 6;

/// Of so many races on a track, how many each car has won.
fn wins(track: u16, count: usize) -> [usize; 6] {
    let places = told(&races(&format!("rally-wins-{track}"), track, ""), count);
    let mut wins = [0; 6];
    for race in places.as_chunks::<6>().0 {
        wins[race[0] as usize] += 1;
    }
    wins
}

#[test]
fn everybody_wins_some_of_a_hundred_races() {
    let tracks = [0, 1, 2].map(|track| wins(track, 34));
    let all = [0, 1, 2, 3, 4, 5].map(|car| tracks.iter().map(|wins| wins[car]).sum::<usize>());
    assert!(all.iter().all(|each| (3..=40).contains(each)), "{tracks:?}");
}

/// The table is the speed of the best lap that a player can drive. Nobody plans to be faster,
/// whatever the player does, and a spurt adds no more than one gives the player.
#[test]
fn nobody_is_faster_than_the_table() {
    let spy = "system spy if mode == Mode::Race {
        for (car: Car) {
            if car.number > 0 && frames & 3 == 0 {
                let table = SPEEDS[car.stop] as fix * 0.015625;
                if car.pace > table { log(100 + car.number as i32); }
                if car.speed > 3.1 + FASTER { log(200 + car.number as i32); }
            }
        }
    }";
    let copy = races("rally-table", 0, spy);
    replace(
        &copy,
        "main.rv",
        "player.drives = waited < PATIENCE;",
        "player.drives = true;",
    );
    // The player stands still, so everybody is ahead and waits.
    let mut machine = start(&copy, Target::Pc);
    for _ in 0..9000 {
        machine.step_unseen([Pad(0); 2]).expect("it runs");
        assert_eq!(logged(&mut *machine), []);
    }
}

/// For each car, how often in five races a spy has seen it do something.
fn seen(name: &str, spy: &str) -> [usize; 6] {
    let copy = races(name, 0, "");
    std::fs::write(copy.join("src/zz_spy.rv"), spy).expect("the spy");
    let mut seen = [0; 6];
    for each in told(&copy, 5) {
        if each >= 100 {
            seen[each as usize - 100] += 1;
        }
    }
    seen
}

/// To the wrong side it is a whole circle, and nobody gets around a sharp corner in time.
#[test]
fn whoever_misses_a_stop_turns_to_the_side_where_it_is() {
    let spy = "system spy if mode == Mode::Race && frames == 100 {
        // They go east, and it is behind them: to the south, and to the north.
        log(towards(0, track.first, 0, -30, 20) as i16 as i32);
        log(towards(0, track.first, 0, -30, -20) as i16 as i32);
    }";
    let copy = with_spy("rally-missed", spy);
    replace(&copy, "main.rv", "PATIENCE: u16 = 600", "PATIENCE: u16 = 1");
    let mut machine = start(&copy, Target::Pc);
    let mut told = Vec::new();
    for _ in 0..500 {
        step(&mut *machine, Pad(0));
        told.extend(logged(&mut *machine));
    }
    let [right, left] = told[..] else {
        panic!("{told:?}")
    };
    assert!(right > 0 && left == -right, "{told:?}");
}

#[test]
fn bruno_is_wide_in_half_circles_and_clara_inside() {
    // How far to the outside each car is there, if it is more than the width of a car.
    let spy = "system spy if mode == Mode::Race && frames & 7 == 0 {
        for (car: Car) {
            if car.bend.abs() == 2 {
                let right = beside_road(car.number, car.stop);
                if right * car.bend < -20 { log(100 + car.number as i32); }
            }
        }
    }";
    let wide = seen("rally-wide", spy);
    assert!(wide[BRUNO] > 5 * wide[CLARA], "{wide:?}");
}

#[test]
fn frank_gets_spurts_out_of_slipstreams_and_the_others_do_not() {
    // Without items, as Fire and a Roller give some too.
    let spy = "let mut before: [u8; 6] = [0; 6];
    system spy if mode == Mode::Race {
        for i in 0..CARS { holds[i] = Item::Nothing; }
        for i in 0..CARS {
            if spurt[i] > before[i] { log(100 + i as i32); }
            before[i] = spurt[i];
        }
    }";
    let spurts = seen("rally-spurts", spy);
    assert!(spurts[FRANK] > 5, "{spurts:?}");
    assert_eq!(spurts.iter().sum::<usize>(), spurts[FRANK], "{spurts:?}");
}

#[test]
fn moods_tell_what_somebody_is_like() {
    // The sign and whose it is, once for as long as it is shown.
    let spy = "let mut shown: [u8; 2] = [0; 2];
    system spy if mode == Mode::Race {
        for i in 0..2 {
            if mood_left[i] > shown[i] { log(100 + feeling[i] as i32 * 10 + mood[i] as i32); }
            shown[i] = mood_left[i];
        }
    }";
    let copy = races("rally-moods", 0, spy);
    let moods: Vec<i32> = told(&copy, 5)
        .into_iter()
        .filter(|&each| each >= 100)
        .collect();
    let feels = |car: usize, sign: i32| moods.contains(&(100 + car as i32 * 10 + sign));
    // Steam, a note, and a laugh. Drops are above whomever Frank is after.
    assert!(
        feels(BRUNO, 0) && feels(EMMA, 2) && feels(DIEGO, 6),
        "{moods:?}"
    );
    assert!((1..6).any(|car| feels(car, 4)), "{moods:?}");
    // Clara shows nothing of her own.
    assert!(
        ![0, 2, 6].iter().any(|&sign| feels(CLARA, sign)),
        "{moods:?}"
    );
}

#[test]
fn a_grudge_is_forgotten_after_ten_seconds() {
    // How long each one was borne, once it is over. A new hit begins it anew.
    let spy = "let mut left: [u8; 6] = [0; 6];
    let mut since: [u16; 6] = [0; 6];
    system spy if mode == Mode::Race {
        for i in 0..CARS {
            if left[i] > 0 && grudge_left[i] == 0 && frames > since[i] {
                log(1000 + (frames - since[i]) as i32);
            }
            left[i] = grudge_left[i];
        }
    }";
    let copy = races("rally-grudges", 0, spy);
    let hit = "grudge_left[victim] = REMEMBERS;";
    let noted = format!("{hit} since[victim] = frames;");
    replace(&copy, "moods.rv", hit, &noted);
    let mut borne: Vec<i32> = told(&copy, 2);
    borne.retain(|&each| each >= 1000);
    assert!(borne.len() > 10, "{borne:?}");
    // A look around is every 16th step, but nobody looks in the air: a jump takes up to two.
    assert!(
        borne.iter().all(|each| (1576..=1632).contains(each)),
        "{borne:?}"
    );
}
