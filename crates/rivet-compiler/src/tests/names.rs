//! A name that is wrong is reported with the one that was likely meant.

use std::time::{Duration, Instant};

use rivet_mir::Target;

use super::{try_compile, try_sounds};

const HERO: &str = "struct Hero { hp: [i16; 3] = [1; 3], gold: i16 }
    struct Foe { speed: i16 }
    enum Way { Up, Down }
    let MOST_GOLD: i16 = 9;
    let mut hero = Hero {};
    let mut steps: i16 = 0;
    fn heal(by: i16) { log(by as i32); }";

/// Asserts that `body` has one problem, with this message and help.
#[track_caller]
fn wrong(body: &str, message: &str, help: Option<&str>) {
    let source = format!("{HERO} on start {{ {body} }}");
    let found = try_compile(&source, Target::Pc).expect_err("it has a problem");
    let shown = |p: &rivet_syntax::Diagnostic| (p.message.clone(), p.help.clone());
    let found: Vec<_> = found.iter().map(shown).collect();
    assert_eq!(found, [(message.into(), help.map(String::from))], "{body}");
}

#[test]
fn a_misspelt_array_is_not_said_to_be_no_array() {
    let message = "`hero` has no field `hpp`";
    let meant = Some("did you mean `hp`?");
    wrong("log(hero.hpp[0] as i32);", message, meant);
    wrong("hero.hpp[0] = 1;", message, meant);
    wrong("hero.hpp[0] += 1;", message, meant);
    wrong(
        "log(hera.hp[0] as i32);",
        "there is no `hera` here",
        Some("did you mean `hero`?"),
    );
    wrong(
        "stepz[0] = 1;",
        "there is no `stepz` here",
        Some("did you mean `steps`?"),
    );
    wrong("log(hero.gold[0] as i32);", "this is not an array", None);
    wrong("log(steps[0] as i32);", "this is not an array", None);
    wrong("let a = 1; a[0] = 1;", "this is not an array", None);
}

#[test]
fn the_closest_name_is_told() {
    let meant = |body, message, name: &str| {
        wrong(body, message, Some(&format!("did you mean `{name}`?")));
    };
    meant(
        "log(hero.golf as i32);",
        "`hero` has no field `golf`",
        "gold",
    );
    meant("hero.glod = 1;", "`hero` has no field `glod`", "gold");
    meant("heall(1);", "there is no function `heall`", "heal");
    meant("lgo(1);", "there is no function `lgo`", "log");
    meant(
        "let a = MOST_GOLDS;",
        "there is no `MOST_GOLDS` here",
        "MOST_GOLD",
    );
    meant("step = 1;", "there is no `step` here", "steps");
    meant(
        "let health = 1; let b = heallth;",
        "there is no `heallth` here",
        "health",
    );
    meant("let a = Wya::Up;", "there is no enum `Wya`", "Way");
    meant("let a: Wey = Way::Up;", "there is no type `Wey`", "Way");
    meant("for way in Wai { }", "`Wai` is not an enum", "Way");
    meant(
        "spawn(Fo { speed: 1 });",
        "there is no component `Fo`",
        "Foe",
    );
    meant(
        "spawn(Foe { sped: 1 });",
        "`Foe` has no field `sped`",
        "speed",
    );
    meant(
        "for (e: Entity, f: Foe) { log(f.sped as i32); }",
        "`Foe` has no field `sped`",
        "speed",
    );
    meant(
        "let a = screen.widht;",
        "`screen` has no field `widht`",
        "width",
    );
    meant(
        "front.txt(1, 1, \"a\");",
        "`front` has no method `txt`",
        "text",
    );
}

#[test]
fn a_name_like_no_other_gets_no_suggestion() {
    wrong("let a = zebra;", "there is no `zebra` here", None);
    wrong("zebra();", "there is no function `zebra`", None);
    wrong(
        "log(hero.zebra as i32);",
        "`hero` has no field `zebra`",
        None,
    );
    // What is there but is something else is no suggestion for itself.
    wrong("let a = spawn;", "there is no `spawn` here", None);
    wrong("steps();", "there is no function `steps`", None);
    wrong(
        "let a = screen;",
        "`screen` is not a value; use something it has",
        None,
    );
    // Nor is what only the prelude may name.
    wrong("__tick();", "there is no function `__tick`", None);
}

#[test]
fn a_handler_is_told_its_event() {
    let found = try_compile("on strat { }", Target::Pc).expect_err("no event");
    assert_eq!(found[0].help.as_deref(), Some("did you mean `start`?"));
    assert!(try_sounds("", "on strat { }", Target::Snes).is_err());
}

/// Every mistake is compared with every name, but only up to a point.
#[test]
fn many_mistakes_among_many_names_take_no_time() {
    let count = 6000;
    let name = |kind: &str, n: usize| format!("{kind}_{n:050}");
    let constants: String = (0..count)
        .map(|n| format!("let {}: u8 = 1;\n", name("A", n)))
        .collect();
    let mistakes: String = (0..count)
        .map(|n| format!("log({});\n", name("B", n)))
        .collect();
    let source = format!("{constants} on start {{ {mistakes} }}");
    let start = Instant::now();
    let found = try_compile(&source, Target::Pc).expect_err("mistakes");
    assert_eq!(found.len(), count);
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
}
