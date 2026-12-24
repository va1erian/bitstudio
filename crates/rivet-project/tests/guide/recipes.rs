//! What each recipe promises, played on the PC, which also stops at any wrong
//! index. All of them are started on the consoles too.

use super::super::{Starter, play, play_everywhere, recipe};
use rivet_project::Target;

/// Plays a recipe with a probe that logs numbers. The first frame belongs to
/// `start`, so the numbers begin with the second.
fn probed(name: &str, probe: &str, frames: u32, script: &str) -> Vec<i32> {
    let starter = Starter::new();
    let source = recipe(name);
    play_everywhere(&starter, name, &source, frames.min(400), script);
    let mut machine = starter.machine(&source, probe, Target::Pc);
    play(machine.as_mut(), frames + 1, script)
}

#[test]
fn collisions_gather_coins_and_hurt_once_in_a_while() {
    let probe = "system probe { log(coins as i32 * 10 + lives as i32); }";
    // Up through the patrols, then along the coins.
    let moves = "5 1 up\n61 1 left\n130 1 right\n280 1 down";
    let log = probed("collisions", probe, 900, moves);
    assert_eq!(log[0], 3);
    assert_eq!(log[899] / 10, 6, "all coins");
    let hits: Vec<usize> = (1..log.len())
        .filter(|&i| log[i] % 10 < log[i - 1] % 10)
        .collect();
    assert!(!hits.is_empty());
    let apart = hits.windows(2).all(|pair| pair[1] - pair[0] > 90);
    assert!(apart, "{hits:?}");
}

/// Where the hero of the platformer is in each frame, in 1/16 pixels.
fn hero(script: &str) -> Vec<(i32, i32)> {
    let probe = "system probe { for (pos: Pos, Hero) {
        log((pos.x * 16.0) as i32); log((pos.y * 16.0) as i32); } }";
    let log = probed("platformer", probe, 400, script);
    log.chunks(2).map(|at| (at[0], at[1])).collect()
}

#[test]
fn the_hero_lands_on_floors_and_stops_at_walls() {
    let floor = (25 * 8 - 16) * 16;
    let path = hero("60 1 left\n140 1 right");
    assert_eq!(path[58], (40 * 16, floor));
    assert_eq!(path[130].0, 8 * 16, "beside the left wall");
    assert_eq!(path[399].0, (39 * 8 - 16) * 16, "beside the right wall");
    assert!(
        path[60..].iter().all(|at| at.1 == floor),
        "never in the air"
    );
}

#[test]
fn a_held_jump_is_higher_and_reaches_the_platform() {
    let highest = |script: &str| hero(script).iter().skip(60).map(|at| at.1).min();
    let (tap, held) = (highest("60 1 a\n62 1 none"), highest("60 1 a\n100 1 none"));
    assert!(held.unwrap() + 20 * 16 < tap.unwrap(), "{held:?} {tap:?}");
    let path = hero("60 1 a\n78 1 right+a\n94 1 none");
    assert_eq!(path[399].1, (20 * 8 - 16) * 16, "on the first platform");
}

#[test]
fn a_jump_just_after_the_edge_counts() {
    // On the first platform, then off its right end.
    let up = "60 1 a\n78 1 right+a\n94 1 none\n150 1 right";
    let path = hero(up);
    let on = (20 * 8 - 16) * 16;
    let edge = (150..400).find(|&i| path[i].1 > on).unwrap();
    let rises = |late: usize| {
        let path = hero(&format!("{up}\n{} 1 right+a", edge + late));
        path[edge + late..].iter().any(|at| at.1 < on)
    };
    assert!(rises(2));
    assert!(!rises(8));
}

#[test]
fn the_last_star_starts_a_round_and_sparks_go_out() {
    // Brings the ship to a star every 30 frames.
    let probe = "system probe {
        if screen.ticks % 30 == 0 {
            for (ship: mut Pos, Player) {
                for (star: Pos, Prize) { ship.x = star.x; ship.y = star.y; }
            }
        }
        let mut sparks: i32 = 0;
        for (Spark) { sparks += 1; }
        log(score); log(round as i32); log(sparks);
    }";
    let log = probed("events", probe, 900, "");
    let frames: Vec<&[i32]> = log.chunks(3).collect();
    let last = frames[899];
    assert!(last[1] >= 3, "{last:?}");
    assert!(last[0] >= 5 * 10 + 5 * 20, "{last:?}");
    assert!(frames.iter().any(|f| f[2] >= 8));
    assert!(frames[60..].iter().any(|f| f[2] == 0));
}

/// Where the friend is at the end of the talk, and the hero.
fn told(answer: &str) -> Vec<i32> {
    let probe = "system probe { if screen.ticks == 1190 {
        log(friend[Pos].x as i32); log(friend[Pos].y as i32); log(helped as i32);
        log(script.running as i32);
        for (pos: Pos, Hero) { log(pos.x as i32); }
    } }";
    // Right to the star and A; then through the talk, holding left as well,
    // which must not move the hero.
    let mut script = String::from("10 1 right\n68 1 none\n70 1 a\n72 1 left");
    script += &format!("\n150 1 left+a\n152 1 none\n{answer}");
    probed("scripts", probe, 1200, &script)
}

#[test]
fn a_story_waits_asks_and_moves_people() {
    let yes = told("200 1 a\n202 1 none\n300 1 a\n302 1 none\n700 1 a\n702 1 none");
    assert_eq!(yes, [220, 40, 1, 0, 147]);
    let no = told("190 1 right\n192 1 none\n200 1 a\n202 1 none\n300 1 a\n302 1 none");
    assert_eq!(no[..3], [160, 100, 0]);
}

#[test]
fn a_game_begins_ends_and_begins_again() {
    let probe = "system probe {
        log(match mode { Mode::Title => 0, Mode::Play => 1, Mode::Over => 2 });
        log(game.score); log(best);
    }";
    // Start whenever there is something to start.
    let mut script = String::new();
    for frame in (20..3600).step_by(50) {
        script += &format!("{frame} 1 start\n{} 1 none\n", frame + 2);
    }
    let log = probed("modes", probe, 3600, &script);
    let frames: Vec<&[i32]> = log.chunks(3).collect();
    let mut modes: Vec<i32> = frames.iter().map(|f| f[0]).collect();
    modes.dedup();
    assert!(modes.starts_with(&[0, 1, 2, 0, 1]), "{modes:?}");
    let over = frames.iter().position(|f| f[0] == 2).unwrap();
    assert!(frames[over][1] > 0 && frames[over][2] == frames[over][1]);
    let again = over + frames[over..].iter().position(|f| f[0] == 1).unwrap();
    assert!(frames[again][1] <= 1, "the score starts again");
}

#[test]
fn waves_follow_each_other_and_shots_do_not_pile_up() {
    // Keeps the ship under an enemy.
    let probe = "system probe {
        for (ship: mut Pos, Player) { for (enemy: Pos, Enemy) { ship.x = enemy.x; } }
        let mut shots: i32 = 0;
        for (Shot) { shots += 1; }
        log(level as i32); log(score); log(shots);
    }";
    let log = probed("shooting", probe, 6000, "5 1 a");
    let frames: Vec<&[i32]> = log.chunks(3).collect();
    let last = frames[5999];
    assert!(last[0] > 5, "past the end of the tables: {last:?}");
    assert!(last[1] >= 50 * (4 + 6 + 6 + 8), "{last:?}");
    assert!(frames.iter().all(|f| f[2] <= 6));
}

#[test]
fn the_landscape_is_complete_wherever_the_camera_goes() {
    let probe = "system probe {
        let mut wrong: i32 = 0;
        let left = (camera as i16) >> 3;
        for x in left..left + COLUMNS {
            if back.get(x, ground(x)) == blank { wrong += 1; }
            if back.get(x, ground(x) - 1) != blank { wrong += 1; }
        }
        log(wrong); log(camera as i32); log(coins as i32);
    }";
    let there_and_back = "5 1 right\n700 1 left";
    let log = probed("camera", probe, 1500, there_and_back);
    let frames: Vec<&[i32]> = log.chunks(3).collect();
    assert!(frames.iter().all(|f| f[0] == 0));
    assert_eq!(frames[699][1], 200 * 8 - 320, "the right end");
    assert_eq!(frames[1499][1], 0, "the left end");
    assert!(frames[1499][2] > 0, "coins on the way");
}
