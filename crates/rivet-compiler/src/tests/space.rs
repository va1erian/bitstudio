//! 3D projects: what they have, and what they are told that they do not have.

use rivet_mir::assets::LETTERS;
use rivet_mir::{HalOp, Target};

use super::{messages, options, run, try_compile, try_sounds, try_with};
use crate::{Canvas, Ink};

/// Asserts that `source` has exactly one problem in a 3D project, which is `message`.
#[track_caller]
fn one(source: &str, message: &str) {
    for target in Target::SPACE {
        let problems = try_compile(source, target).expect_err("it has a problem");
        let found: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
        assert_eq!(found, [message], "{source}");
    }
}

#[test]
fn a_program_runs_and_shows_letters() {
    let source = "struct Hp { n: i16 = 3 }
        on start { spawn(Hp { }); log(screen.width as i32 * 1000 + screen.height as i32); }
        system s { for (h: Hp) { screen.text(h.n, -5, \"Hi\"); screen.number(9, 20, -305, 4); } }";
    for target in Target::SPACE {
        let program = try_compile(source, target).expect("it is right");
        assert_eq!(program.foreign_operation(), None);
        let glyphs = &program.assets.space.glyphs;
        assert_eq!(
            (glyphs.pictures.len(), glyphs.palette.len()),
            (LETTERS * 32, 16)
        );
        let ran = run(&program, 1, &[]);
        assert_eq!(ran.logs, [320_240]);
        let letters = ran.calls.iter().filter(|(op, _)| *op == HalOp::Letter);
        let letters: Vec<[i32; 3]> = letters.map(|(_, a)| [a[0], a[1], a[2]]).collect();
        let [minus, three, zero, five] = [45, 51, 48, 53];
        let wanted = [
            [72, 3, -5],
            [105, 11, -5],
            [five, 33, 20],
            [zero, 25, 20],
            [three, 17, 20],
            [minus, 9, 20],
        ];
        assert_eq!(letters, wanted);
    }
}

#[test]
fn the_target_is_known() {
    let source = "on start { log(target.ps1 as i32 * 10 + target.pc as i32); }";
    let [pc, console, flat] = [Target::Pc3d, Target::Ps1, Target::Snes]
        .map(|target| run(&try_compile(source, target).expect("it is right"), 0, &[]).logs);
    assert_eq!((pc, console, flat), (vec![1], vec![10], vec![0]));
}

#[test]
fn what_only_2d_projects_have_is_reported() {
    for (body, what) in [
        ("front.text(1, 1, \"A\");", "front"),
        ("back.clear();", "back"),
        ("canvas.clear();", "canvas"),
        ("save.erase(0);", "save"),
        ("screen.fade(3);", "screen.fade"),
        ("log(things.width as i32);", "things"),
        ("spawn(Sprite { });", "Sprite"),
        ("for (Depth) { }", "Depth"),
        ("play(1);", "play"),
        ("stop_music();", "stop_music"),
        ("let a = letter(65);", "letter"),
    ] {
        let source = format!("fn f() {{ {body} }}");
        one(&source, &format!("a 3D project has no `{what}`"));
    }
}

#[test]
fn assets_of_2d_projects_are_reported_once() {
    for (constructor, what) in [
        ("image(\"ship.png\", 8, 8)", "image"),
        ("tiles(\"ship.png\")", "tiles"),
        ("map(\"a.map\")", "map"),
        ("gradient(0, color(0, 0, 0), 9, color(1, 1, 1))", "gradient"),
        ("wave(3, 32)", "wave"),
    ] {
        let source = format!("let IT = {constructor};");
        one(&source, &format!("a 3D project has no `{what}`"));
    }
}

#[test]
fn letters_are_only_of_3d_projects() {
    let found = messages("fn f() { screen.text(1, 1, \"A\"); }");
    assert_eq!(found, ["a 2D project has no `screen.text`"]);
}

#[test]
fn sounds_and_2d_settings_are_reported() {
    let sounds = "sound HIT { instrument: lead, notes: \"C4\" }";
    let problems = try_sounds(sounds, "", Target::Ps1).expect_err("sounds");
    assert_eq!(problems[0].message, "a 3D project has no sounds yet");
    let mut wanted = options(Target::Ps1);
    wanted.font.letters = Some(10);
    wanted.canvas = Some(Canvas {
        width: 8,
        height: 8,
        inks: vec![Ink([255; 3])],
    });
    let problems = try_with("", &wanted).expect_err("settings");
    let found: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
    let letters = "`[font]`: a 3D project has no `letters`";
    assert_eq!(found, ["a 3D project has no `[canvas]`", letters]);
}

#[test]
fn a_component_that_is_not_there_is_looked_for_on_the_pc_only() {
    let source = "struct Mark { hits: u8 } struct Tag;
        on start { let e = spawn(Tag); log(e[Mark].hits as i32); }";
    for target in Target::SPACE {
        let program = try_compile(source, target).expect("it is right");
        let checks = program
            .to_string()
            .contains("fail \"the entity has no `Mark`\"");
        assert_eq!(checks, target == Target::Pc3d, "{target:?}");
    }
}
