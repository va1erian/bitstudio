//! What nothing uses is told, and what a map, a test or a sound uses is not.

use rivet_mir::Target;

use super::options;
use crate::{Files, Source, warnings};

struct Maps;

impl Files for Maps {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        match path {
            "a.map" => {
                Ok(b"map 2 1\n1 2\nthing coin 1 1 worth=RICH then=cheer\nthing gate 1 1\n".into())
            }
            _ => Err("no such file".into()),
        }
    }
}

/// What nothing in `game` and `test` uses, in the order it is written.
fn found(target: Target, game: &str, test: Option<&str>) -> Vec<String> {
    let source = |name: &str, text: &str| Source {
        name: name.into(),
        text: text.into(),
    };
    let mut sources = vec![source("main.rv", game)];
    sources.extend(test.map(|test| source("tests/a.rv", test)));
    let warnings = warnings(&sources, 1, &Maps, &options(target));
    let warnings = warnings
        .unwrap_or_else(|problems| panic!("{problems:#?}"))
        .unused;
    let name = |span: rivet_syntax::Span| {
        let text = &sources[usize::from(span.file)].text;
        text[span.start as usize..span.end as usize].to_owned()
    };
    let at = warnings.iter().filter_map(|warning| warning.at.span());
    at.map(name).collect()
}

#[test]
fn each_kind_of_name_is_told_at_its_place() {
    let game = "let UNUSED: i16 = 4;
        let mut score: i16 = 0;
        let mut hero = Hero { };
        struct Hero { x: i16 = 0 }
        fn never() { }
        on start { let x = 3; }";
    let all = ["UNUSED", "score", "hero", "never", "x"];
    for target in [Target::Pc, Target::MegaDrive, Target::Snes] {
        assert_eq!(found(target, game, None), all);
    }
    let kept = game.replace("UNUSED", "_UNUSED").replace("never", "_never");
    assert_eq!(found(Target::Pc, &kept, None), ["score", "hero", "x"]);
}

#[test]
fn what_only_unused_code_names_is_not_used_either() {
    let game = "let BASE = 4;
        let TWICE = BASE * 2;
        let mut left: i16 = TWICE;
        fn outer() { inner(); }
        fn inner() { left = 0; }
        let LEN: u16 = 3;
        let SIZES: [i16; LEN] = [1; LEN];
        on start { log(SIZES[1] as i32); }";
    let all = ["BASE", "TWICE", "left", "outer", "inner"];
    assert_eq!(found(Target::Pc, game, None), all);
}

#[test]
fn a_name_that_another_one_hides_is_told() {
    let game = "let mut n: i32 = 1;
        on start {
            let a = 1;
            let a = a + 1;
            let b = 1;
            { let b: i32 = 2; log(b); }
            let n: i32 = 2;
            log(n);
            let mut c = 0;
            c = 1;
        }";
    // The first `b` and the global `n`.
    assert_eq!(found(Target::Pc, game, None), ["n", "a", "b"]);
}

#[test]
fn code_for_another_machine_uses_names_on_all() {
    let game = "let WIDE: i32 = 3;
        fn pads() { }
        on start { if target.snes { log(WIDE); pads(); } }";
    for target in [Target::Pc, Target::MegaDrive, Target::Snes] {
        assert_eq!(found(target, game, None), [""; 0]);
    }
}

#[test]
fn a_map_uses_what_its_things_name() {
    let game = "let M = map(\"a.map\");
        let RICH = 50;
        let USUAL = 1;
        let mut gone = 0;
        fn cheer() { gone = 1; }
        fn never() { }
        @place fn coin(x: i16, y: i16, worth: i16, then: script) { }
        @place fn gate(x: i16, y: i16, width: i16 = USUAL) { }
        @place fn wall(x: i16, y: i16) { }";
    let opened = format!("{game} on start {{ things.open(M); }}");
    assert_eq!(found(Target::Pc, &opened, None), ["never", "wall"]);
    // A map that nothing opens uses nothing.
    let all = [
        "M", "RICH", "USUAL", "gone", "cheer", "never", "coin", "gate", "wall",
    ];
    assert_eq!(found(Target::Pc, game, None), all);
}

#[test]
fn sound_files_use_constants() {
    let sources = [
        ("main.rv", "let SOFT = 9; let LOUD = 9; on start { }"),
        (
            "a.snd",
            "instrument REED { decay: SOFT, fm { algorithm: 7, operator { level: 9 }, operator { level: 9 }, operator { level: 9 }, operator { level: 9 } } }",
        ),
    ];
    let sources = sources.map(|(name, text)| Source {
        name: name.into(),
        text: text.into(),
    });
    let warnings = warnings(&sources, sources.len(), &Maps, &options(Target::Pc))
        .unwrap()
        .unused;
    let [warning] = &warnings[..] else {
        panic!("{warnings:#?}");
    };
    assert!(warning.message.contains("`LOUD`"));
}

#[test]
fn the_tests_use_the_game_and_have_leftovers_of_their_own() {
    let game = "fn double(n: i16) -> i16 { n * 2 } fn never() { }";
    let test = "fn helper() { } test \"a\" { let x = 1; expect(double(2) == 4); }";
    assert_eq!(
        found(Target::Pc, game, Some(test)),
        ["never", "helper", "x"]
    );
}

/// A saved game that keeps a value does nothing with it.
#[test]
fn being_saved_is_no_use() {
    let source =
        "let MOST: i16 = 9; @saved(0..=MOST) let mut idle: i16 = 0; @saved let mut busy: u8 = 0;
        on start { save.load(0); busy += 1; save.keep(0); }";
    assert_eq!(found(Target::Pc, source, None), ["MOST", "idle"]);
}
