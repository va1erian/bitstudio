//! That each of the six cars can win. What else one is told about the rivals has tests in
//! Rivet, which are too short for a hundred races.

use super::*;

/// A copy without waits between the races, which tells how each of them ended: the cars from
/// the first to the last.
fn races(name: &str, track: u16) -> PathBuf {
    let copy = with_spy(name, "");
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

/// The cars from the first to the last, in so many races without a player.
fn told(copy: &Path, races: usize) -> Vec<i32> {
    let mut machine = start(copy, Target::Pc);
    let mut told = Vec::new();
    // A race takes about 7000 frames, and 1000 of them are more than any track needs besides.
    for _ in 0..races * 9000 {
        machine.step_unseen([Pad(0); 2]).expect("it runs");
        told.extend(logged(&mut *machine));
        if told.len() == races * 6 {
            return told;
        }
    }
    panic!("the races did not end");
}

/// Of so many races on a track, how many each car has won.
fn wins(track: u16, count: usize) -> [usize; 6] {
    let places = told(&races(&format!("rally-wins-{track}"), track), count);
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
