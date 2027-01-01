//! Figures: how their parts are turned, and how their movements go on.

use rivet_mir::{HalOp, Program, Target};
use rivet_syntax::Diagnostic;

use super::levels::{Project, calls};
use super::{Recorder, options, run};
use crate::{Files, Source, compile};

const WALKER: &str = "
part body crate.mesh 0 1 0
part arm  ramp.mesh  0.5 0.5 0 on=body
part hand 0 -0.5 0 on=arm
move stand
pose 10
move walk
pose 2 arm=0,90,0
pose 3 arm=0,-90,0
move swing
pose 20
pose 20 arm=0,90,0
move fall once
pose 2 body=90,0,0
pose 2 body=90,0,0 arm=off
";

/// Whoever takes the movements of the other, with a second arm.
const GUARD: &str = "
part body crate.mesh 0 1 0
part arm  ramp.mesh  -1 0.5 0 on=body
part sword 0 0 1 on=arm
move guard
pose 7
move strike once
pose 7
moves walker.figure
";

pub(super) struct Figures;

impl Files for Figures {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        match path {
            "walker.figure" => Ok(WALKER.into()),
            "guard.figure" => Ok(GUARD.into()),
            "bad.figure" => Ok("part a 0 0 0\nmove run\npose x\n".into()),
            "lost.figure" => Ok("part a gone.mesh 0 0 0\nmove run\npose 1\n".into()),
            "far.mesh" => {
                Ok("point a -30 0 0\npoint b 0 30 0\npoint c 30 0 30\nface a b c\n".into())
            }
            "far.figure" => Ok("part a 40 0 0\npart b 40 0 0 on=a\nmove run\npose 1\n".into()),
            _ => Project("").read(path),
        }
    }
}

fn try_figures(source: &str, target: Target) -> Result<Program, Vec<Diagnostic>> {
    let source = format!(
        "let WALKER = figure(\"walker.figure\"); let GUARD = figure(\"guard.figure\");\n{source}"
    );
    let name = "main.rv".into();
    let sources = [Source { name, text: source }];
    compile(&sources, &Figures, &options(target))
}

fn ran(source: &str, frames: u32) -> Recorder {
    let program = try_figures(source, Target::Ps1);
    let program = program.unwrap_or_else(|problems| panic!("{problems:#?}"));
    run(&program, frames, &[])
}

/// The numbers of the meshes that were drawn, by frame, and the rows with the place of each.
fn drawn(recorder: &Recorder) -> Vec<(i32, Vec<i32>)> {
    let turns = calls(recorder, HalOp::Transform);
    let meshes = calls(recorder, HalOp::Mesh);
    assert_eq!(turns.len(), meshes.len());
    let pairs = meshes.iter().zip(turns);
    pairs.map(|(mesh, turn)| (mesh[0], turn.to_vec())).collect()
}

const HERO: &str = "let mut hero: Entity = none;
    fn figure_of(what: figure, plays: movement) {
        hero = spawn(Pos { at: vec(0.0, 0.0, 8.0) }, Figure { figure: what, plays: plays });
    }";

#[test]
fn parts_are_drawn_as_the_pose_has_them() {
    let start = "on start { figure_of(WALKER, movement(\"walk\")); }";
    let recorder = ran(&format!("{HERO}\n{start}"), 6);
    let drawn = drawn(&recorder);
    // Two parts have a mesh. Pitched down, `y` of the arm goes to the front, which `z` of
    // the camera is.
    assert_eq!(drawn.len(), 12);
    let one = 4096;
    let unit = 1 << 16;
    let body = (
        0,
        vec![one, 0, 0, 0, -one, 0, 0, 0, one, 0, -unit, 8 * unit],
    );
    let arm = |pitched: i32| {
        let place = [unit / 2, -unit * 3 / 2, 8 * unit];
        let turn = [one, 0, 0, 0, 0, pitched, 0, pitched, 0];
        (1, [&turn[..], &place[..]].concat())
    };
    // Two ticks, three ticks, and from the beginning.
    for (tick, both) in drawn.chunks(2).enumerate() {
        assert_eq!(both[0], body, "{tick}");
        let way = if (2..5).contains(&tick) { -one } else { one };
        assert_eq!(both[1], arm(way), "{tick}");
    }
}

#[test]
fn a_figure_glides_between_poses_and_into_movements() {
    let source = format!(
        "{HERO} on start {{ figure_of(WALKER, movement(\"walk\")); hero[Figure].glide = 3; }}
         system turns {{ if screen.ticks == 5 {{ hero[Figure].plays = movement(\"stand\"); }} }}"
    );
    let recorder = ran(&source, 10);
    let drawn = drawn(&recorder);
    // How far ahead the arm points: from there to behind and back, and then down.
    let ahead: Vec<i32> = drawn.chunks(2).map(|both| both[1].1[5]).collect();
    assert_eq!(ahead[..4], [4096, 0, -4096, -1366]);
    let down: Vec<i32> = drawn.chunks(2).map(|both| -both[1].1[4]).collect();
    assert_eq!(down[..4], [0; 4]);
    assert_eq!(down[down.len() - 1], 4096);
    let comes: Vec<i32> = down.into_iter().filter(|part| *part % 4096 != 0).collect();
    assert_eq!(comes, [1024, 2048, 3072]);
}

/// How far ahead the arm of a walker with a glide of 8 points, in each frame.
fn arms_of(start: &str, frames: u32) -> Vec<i32> {
    let source = format!(
        "{HERO} on start {{ {start} hero[Figure].glide = 8; }}
         system turns {{ if screen.ticks == 2 {{ hero[Figure].plays = movement(\"swing\"); }} }}"
    );
    let drawn = drawn(&ran(&source, frames));
    drawn.chunks(2).map(|both| both[1].1[5]).collect()
}

#[test]
fn a_figure_comes_over_into_a_movement_that_goes_on() {
    let ahead = arms_of("figure_of(WALKER, movement(\"stand\"));", 24);
    // It swings from 0 to 4096 in 20 ticks, and never by much more than that at once.
    let most = ahead.windows(2).map(|two| (two[1] - two[0]).abs()).max();
    assert!(most.is_some_and(|most| most < 400), "{ahead:?}");
    assert!(ahead.iter().any(|part| *part > 3800), "{ahead:?}");
}

#[test]
fn a_tick_that_the_movement_does_not_have_is_no_pose_of_its_own() {
    for tick in [45, 400, 65535] {
        let start = format!("figure_of(WALKER, movement(\"swing\")); hero[Figure].tick = {tick};");
        let ahead = arms_of(&start, 2);
        assert!(
            ahead.iter().all(|part| (0..=4096).contains(part)),
            "{tick}: {ahead:?}"
        );
    }
}

#[test]
fn nothing_glides_from_one_figure_to_another() {
    // The walker has two parts and the guard more, which has none of the stances of the walker.
    let change = |glide: u8| {
        let source = format!(
            "{HERO} on start {{ figure_of(WALKER, movement(\"walk\")); hero[Figure].glide = {glide}; }}
             system change {{
                 if screen.ticks == 2 {{ hero[Figure].plays = movement(\"stand\"); }}
                 if screen.ticks == 3 {{ hero[Figure].figure = GUARD; }}
             }}"
        );
        drawn(&ran(&source, 4))
    };
    let [glides, jumps] = [200, 0].map(change);
    assert_eq!(glides.last(), jumps.last());
}

#[test]
fn a_figure_is_turned_as_a_whole() {
    let source = format!(
        "{HERO}
         let BODY = mesh(\"crate.mesh\"); let ARM = mesh(\"ramp.mesh\");
         on start {{
             figure_of(WALKER, movement(\"stand\"));
             hero.add(Turn {{ yaw: 16384 }});
             spawn(Pos {{ at: vec(0.0, 1.0, 8.0) }}, Turn {{ yaw: 16384 }}, Model {{ mesh: BODY }});
             spawn(Pos {{ at: vec(0.0, 1.5, 7.5) }}, Turn {{ yaw: 16384 }}, Model {{ mesh: ARM }});
         }}"
    );
    let recorder = ran(&source, 1);
    let drawn = drawn(&recorder);
    assert_eq!(drawn.len(), 4);
    assert_eq!(drawn[..2], drawn[2..]);
}

#[test]
fn a_figure_without_a_movement_does_its_first() {
    let source = format!("{HERO} on start {{ figure_of(GUARD, movement(\"stand\")); }}");
    let guard = drawn(&ran(&source, 1));
    // It takes `stand` of the other, whose arm is where its own is.
    assert_eq!(guard[1].1[9], -65536);
    // The other one does not know how to guard.
    let source = format!("{HERO} on start {{ figure_of(WALKER, movement(\"guard\")); }}");
    let walker = drawn(&ran(&source, 1));
    let source = format!("{HERO} on start {{ figure_of(WALKER, movement(\"stand\")); }}");
    assert_eq!(walker, drawn(&ran(&source, 1)));
}

/// What a game logs that does `each` in every round.
fn logged(plays: &str, each: &str, frames: u32) -> Vec<i32> {
    let source = format!(
        "{HERO} on start {{ figure_of(WALKER, movement(\"{plays}\")); }}
         let mut round: i32 = 0;
         system each {{ {each} round += 1; }}"
    );
    ran(&source, frames).logs
}

#[test]
fn time_goes_on_by_itself() {
    let tick = "log(hero[Figure].tick as i32);";
    assert_eq!(logged("walk", tick, 7), [0, 1, 2, 3, 4, 0, 1]);
    // One that is `once` stays at its end.
    assert_eq!(logged("fall", tick, 7), [0, 1, 2, 3, 4, 4, 4]);
    let over = "log(space.over(hero) as i32);";
    assert_eq!(logged("fall", over, 7), [0, 0, 0, 0, 1, 1, 1]);
    assert_eq!(logged("walk", over, 7), [0; 7]);
    // A program holds it, and lets it go on.
    let held = format!("hero[Figure].still = round >= 2 && round < 4; {tick}");
    assert_eq!(logged("walk", &held, 7), [0, 1, 2, 2, 2, 3, 4]);
    // Another movement begins with its first tick, also in the middle of this one.
    let other = format!("if round == 3 {{ hero[Figure].plays = movement(\"fall\"); }} {tick}");
    assert_eq!(logged("walk", &other, 7), [0, 1, 2, 3, 1, 2, 3]);
    let again = format!("if round == 5 {{ hero[Figure].tick = 0; }} {tick}");
    assert_eq!(logged("fall", &again, 7), [0, 1, 2, 3, 4, 0, 1]);
}

#[test]
fn nobody_waits_for_a_movement_that_a_figure_lacks() {
    let over = "log(space.over(hero) as i32);";
    // It begins as others do, and is over then.
    assert_eq!(logged("strike", over, 4), [0, 1, 1, 1]);
    let later = format!("if round == 2 {{ hero[Figure].plays = movement(\"strike\"); }} {over}");
    assert_eq!(logged("walk", &later, 5), [0, 0, 0, 1, 1]);
    // One that starts again for those who have it is never over, also for who lacks it.
    assert_eq!(logged("guard", over, 4), [0; 4]);
}

#[test]
fn a_new_figure_can_begin_in_the_middle() {
    let source = "let mut hero: Entity = none;
        on start {
            hero = spawn(Pos { }, Figure { figure: WALKER, plays: movement(\"walk\"), tick: 3 });
        }
        system each { log(hero[Figure].tick as i32); }";
    assert_eq!(ran(source, 3).logs, [3, 4, 0]);
}

#[test]
fn a_program_can_ask_where_a_part_is() {
    let part = |of: &str| {
        format!(
            "let at = space.part(hero, \"{of}\") * 100.0;
             log(at.x as i32); log(at.y as i32); log(at.z as i32);"
        )
    };
    assert_eq!(logged("stand", &part("hand"), 1), [50, 100, 800]);
    // The arm is up in the back, and hangs from its shoulder.
    assert_eq!(logged("walk", &part("arm"), 1), [50, 150, 800]);
    assert_eq!(logged("walk", &part("hand"), 1), [50, 150, 750]);
    // Turned to the right with the body.
    assert_eq!(logged("fall", &part("arm"), 1), [0, 150, 750]);
    // What the figure does not have, or not now, is where it is itself.
    assert_eq!(logged("stand", &part("sword"), 1), [0, 0, 800]);
    let late = format!("if round == 3 {{ {} }}", part("arm"));
    assert_eq!(logged("fall", &late, 4), [0, 0, 800]);
    // Larger, and turned as a whole.
    let sized = format!(
        "hero[Figure].size = vec(2.0, 1.0, 4.0); hero.add(Turn {{ yaw: 32768 }}); {}",
        part("hand")
    );
    assert_eq!(logged("walk", &sized, 1), [-100, 150, 1000]);
    // Nobody is nowhere.
    let nobody = format!("hero = none; {}", part("hand"));
    assert_eq!(logged("walk", &nobody, 1), [0, 0, 0]);
}

/// The mesh and the tint of each part that is drawn in the last round, if a game does so
/// much in the first ones.
fn worn(rounds: &[&str]) -> Vec<(i32, i32)> {
    let each: String = (0..)
        .zip(rounds)
        .map(|(n, code)| format!("if round == {n} {{ {code} }} "))
        .collect();
    let source = format!(
        "{HERO} let CRATE = mesh(\"crate.mesh\"); let RAMP = mesh(\"ramp.mesh\");
         let FAR = mesh(\"far.mesh\");
         on start {{ figure_of(WALKER, movement(\"stand\")); }}
         let mut round: i32 = 0;
         system each {{ {each} round += 1; }}"
    );
    let recorder = ran(&source, rounds.len() as u32);
    let meshes = calls(&recorder, HalOp::Mesh);
    let last = calls(&ran(&source, rounds.len() as u32 - 1), HalOp::Mesh).len();
    meshes[last..]
        .iter()
        .map(|mesh| (mesh[0], mesh[1]))
        .collect()
}

const WHITE: i32 = 0x7FFF;

#[test]
fn a_game_changes_parts() {
    // The body is mesh 0 and the arm mesh 1. The hand is only a place.
    assert_eq!(worn(&[""]), [(0, WHITE), (1, WHITE)]);
    let square = worn(&["space.swap_part(hero, \"hand\", FAR);", "", ""]);
    let [body, arm, (hand, WHITE)] = square[..] else {
        panic!("{square:?}")
    };
    assert_eq!([body, arm], [(0, WHITE), (1, WHITE)]);
    assert!(hand > 1);
    let hidden = "space.hide_part(hero, \"body\");";
    assert_eq!(worn(&[hidden]), [(1, WHITE)]);
    assert_eq!(
        worn(&[hidden, "space.swap_part(hero, \"body\", RAMP);"]),
        [(1, WHITE), (1, WHITE)]
    );
    // It is as it was, and others stay as they are.
    let both = "space.hide_part(hero, \"body\"); space.swap_part(hero, \"arm\", CRATE);";
    let reset = "space.reset_part(hero, \"body\");";
    assert_eq!(worn(&[both, reset, reset]), [(0, WHITE), (0, WHITE)]);
}

#[test]
fn the_tint_of_a_part_is_on_top_of_that_of_the_figure() {
    let red = "space.tint_part(hero, \"arm\", color(255, 0, 0));";
    assert_eq!(worn(&[red]), [(0, WHITE), (1, 31)]);
    let half = "hero[Figure].tint = color(128, 128, 128);";
    let dark = 16 << 10 | 16 << 5 | 16;
    assert_eq!(worn(&[red, half]), [(0, dark), (1, 16)]);
    // A part that gets another mesh keeps it, and one that is reset does not.
    let other = "space.swap_part(hero, \"arm\", CRATE);";
    assert_eq!(worn(&[red, other]), [(0, WHITE), (0, 31)]);
    let reset = "space.reset_part(hero, \"arm\");";
    assert_eq!(worn(&[red, reset, other]), [(0, WHITE), (0, WHITE)]);
}

#[test]
fn what_is_changed_ends_with_the_figure() {
    let hidden = "space.hide_part(hero, \"arm\");";
    let usual = [(0, WHITE), (1, WHITE)];
    // Its slot is the one of the next entity.
    let next = "hero.despawn(); figure_of(WALKER, movement(\"stand\"));";
    assert_eq!(worn(&[hidden, next]), usual);
    // The parts of another figure have other numbers. Back again, it is as at first.
    let guard = "hero[Figure].figure = GUARD;";
    assert_eq!(worn(&[hidden, guard]), usual);
    assert_eq!(
        worn(&[hidden, guard, "hero[Figure].figure = WALKER;"]),
        usual
    );
    let both = format!("{guard} {hidden}");
    assert_eq!(worn(&[hidden, &both]), usual[..1]);
    // Nothing happens to nobody, to who has no figure, and to what a figure lacks.
    let nobody = "let nobody: Entity = none; space.hide_part(nobody, \"arm\");
        let bare = spawn(Pos { }); space.swap_part(bare, \"arm\", CRATE);
        space.tint_part(hero, \"sword\", color(0, 0, 0));
        space.reset_part(hero, \"sword\");";
    assert_eq!(worn(&[nobody]), usual);
}

#[test]
fn a_large_part_is_seen_when_the_figure_is_not() {
    let source = |change: &str| {
        format!(
            "{HERO} let FAR = mesh(\"far.mesh\");
             on start {{
                 figure_of(WALKER, movement(\"stand\"));
                 hero[Pos].at = vec(0.0, 0.0, -5.0);
                 {change}
             }}"
        )
    };
    assert_eq!(drawn(&ran(&source(""), 1)).len(), 0);
    let swapped = source("space.swap_part(hero, \"arm\", FAR);");
    assert_eq!(drawn(&ran(&swapped, 1)).len(), 2);
}

#[test]
fn a_figure_out_of_sight_is_not_drawn() {
    let source = |at: &str| {
        format!("{HERO} on start {{ figure_of(WALKER, movement(\"walk\")); hero[Pos].at = {at}; }}")
    };
    // It reaches 1.5 + 0.7 and as far as the ramp from there: less than 5 units.
    assert_eq!(drawn(&ran(&source("vec(0.0, 0.0, 0.0 - 5.0)"), 1)).len(), 0);
    assert_eq!(drawn(&ran(&source("vec(0.0, 0.0, 0.0 - 1.0)"), 1)).len(), 2);
}

#[test]
fn mistakes_are_reported() {
    let messages = |source: &str| -> Vec<String> {
        let problems = try_figures(source, Target::Ps1).expect_err(source);
        problems
            .into_iter()
            .map(|problem| problem.message)
            .collect()
    };
    for (source, message) in [
        (
            "let A = figure(\"bad.figure\");",
            "`bad.figure`, line 3: `x` is no time",
        ),
        (
            "let A = figure(\"lost.figure\");",
            "`lost.figure`, line 1: cannot read `gone.mesh`",
        ),
        (
            "let A = figure(\"far.figure\");",
            "`far.figure`, line 3: `b` is more than 63",
        ),
        ("let A = figure(\"no.figure\");", "cannot read `no.figure`"),
        ("let A = figure(1);", "written as a string"),
        ("on start { figure(\"walker.figure\"); }", "`figure"),
        (
            "on start { let m = movement(\"fly\"); }",
            "no figure has a movement with the name `fly`",
        ),
        (
            "on start { let m = movement(1); }",
            "expected the name of a movement in a figure",
        ),
        (
            "on start { let m = movement(); }",
            "`movement` takes 1 value",
        ),
        (
            "on start { space.part(none, \"leg\"); }",
            "no figure has a part with the name `leg`",
        ),
        ("on start { space.part(none); }", "value"),
        ("on start { space.swap_part(none, \"arm\"); }", "value"),
        (
            "on start { space.hide_part(none, \"leg\"); }",
            "no figure has a part with the name `leg`",
        ),
        (
            "on start { space.tint_part(none, \"arm\", WALKER); }",
            "expected `color`",
        ),
        (
            "on start { space.part(WALKER, \"arm\"); }",
            "expected `Entity`",
        ),
        (
            "on start { spawn(Pos { }, Figure { figure: 1 }); }",
            "expected `figure`",
        ),
    ] {
        let found = messages(source);
        assert_eq!(found.len(), 1, "{source}: {found:?}");
        assert!(found[0].contains(message), "{source}: {found:?}");
    }
    // Names are not reported when the file with them could not be read.
    let found = messages("let A = figure(\"bad.figure\"); on start { let m = movement(\"run\"); }");
    assert_eq!(found.len(), 1, "{found:?}");
    // A 2D project has none of it.
    let problems = try_figures("on start { }", Target::Pc);
    assert!(problems.is_err());
}
