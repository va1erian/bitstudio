//! What tools are told about sounds.

use rivet_mir::Target;

use super::with_sounds;
use crate::{Literal, sounds};

/// What is told about a sound file beside `code`, with the text of each literal.
fn listed(code: &str, text: &str) -> (crate::Sounds, Vec<(String, Literal)>) {
    let sounds = sounds(
        rivet_mir::Kind::Flat,
        &with_sounds(text, code),
        &super::Project,
    );
    let cut = |span: &rivet_syntax::Span| text[span.start as usize..span.end as usize].to_owned();
    let mut found: Vec<_> = sounds.literals.iter().collect();
    found.sort_by_key(|(span, _)| span.start);
    let found = found.into_iter().map(|(s, l)| (cut(s), *l)).collect();
    (sounds, found)
}

#[test]
fn settings_come_with_their_numbers_whatever_else_is_wrong() {
    let (sounds, found) = listed(
        "let LOUD: i16 = 9;
        system broken { nothing_like_this(); }",
        "sound S { volume: LOUD + 1, slide: -4, notes: \"C4\" }
        instrument HISS { fm { noise: LOUD > 3 } }",
    );
    assert!(sounds.problems.is_empty(), "{:?}", sounds.problems);
    assert_eq!(
        found,
        [
            ("LOUD + 1".to_owned(), Literal::Number(10)),
            ("-4".to_owned(), Literal::Number(-4)),
            ("LOUD > 3".to_owned(), Literal::Bool(true)),
        ]
    );
}

/// However many machines there are to play them, and however often they are
/// used; too many are counted too.
#[test]
fn the_room_that_instruments_take_is_counted() {
    let program = |count: usize| {
        let names: Vec<String> = (0..count).map(|n| format!("I{n}")).collect();
        let four = "operator {} ".repeat(4);
        let declare = |name| format!("instrument {name} {{ note: \"C4\", fm {{ {four} }} }}\n");
        let declared: String = names.iter().map(declare).collect();
        let notes = names.join(" ");
        // Noise needs no recording, and what is played far apart needs two.
        let effect =
            |name| format!("sound {name} {{ instrument: I0, notes: \"{notes} hat C4 A4 C7\" }}\n");
        format!("{declared}{}{}", effect("S"), effect("T"))
    };
    let used = |count| {
        let (sounds, _) = listed("", &program(count));
        let many = sounds.problems.iter().filter(|(target, problem)| {
            *target == Target::Snes && problem.message.contains("more than 64 recordings")
        });
        (
            sounds.usage.instruments,
            sounds.usage.recordings,
            many.count(),
        )
    };
    assert_eq!(used(4), (5, 5, 0));
    assert_eq!(used(70), (71, 71, 1));
}

#[test]
fn a_mistake_in_a_sound_is_reported_and_has_no_number() {
    let (sounds, found) = listed("", "sound S { speed: 5, volume: 99, notes: \"C4\" }");
    assert_eq!(found, [("5".to_owned(), Literal::Number(5))]);
    assert!(sounds.problems[0].1.message.contains("0 to 15"));
}

/// Each setting of a table is taken at its limits and refused beyond them, and
/// one that is in no table is refused.
#[test]
fn the_tables_say_what_is_accepted() {
    use crate::settings::{FM, Field, MANNER, OPERATOR, SPEED, VOLUME};
    const PLAIN: &str = "operator {}";
    let instrument = |manner: &str, fm: &str, operator: &str| {
        format!(
            "instrument I {{ {manner} fm {{ {fm} operator {{ {operator} }} \
             {PLAIN} {PLAIN} {PLAIN} }} }}"
        )
    };
    let accepts = |text: String| listed("", &text).0.problems.is_empty();
    let check = |fields: &[Field], text: &dyn Fn(&str) -> String| {
        for field in fields {
            let at = |value: i16| accepts(text(&format!("{}: {value},", field.name)));
            assert!(at(field.low) && at(field.high), "{field:?}");
            assert!(at(field.default), "{field:?}");
            assert!(!at(field.low - 1) && !at(field.high + 1), "{field:?}");
        }
        assert!(!accepts(text("tempo: 1,")));
    };
    check(&MANNER, &|s| instrument(s, "", ""));
    check(&FM, &|s| instrument("", s, ""));
    check(&OPERATOR, &|s| instrument("", "", s));
    check(&[SPEED, VOLUME], &|s| {
        format!("sound S {{ {s} notes: \"C4\" }}")
    });
    check(&MANNER, &|s| format!("sound S {{ {s} notes: \"C4\" }}"));
    check(&[SPEED], &|s| {
        format!("music M {{ {s} track {{ notes: \"C4\" }} }}")
    });
}

/// A struct in a constant may name what is only known when the program is compiled.
#[test]
fn a_setting_may_read_structs_that_name_functions_and_assets() {
    let (sounds, found) = listed(
        "struct Cue { loud: i16 = 14, then: script = go, shows: image = STAR }
        let STAR = image(\"star.png\", 8, 8);
        let CUES: [Cue; 2] = [Cue {}, Cue { loud: 3, then: go, shows: STAR }];
        fn go() { nothing_like_this(); } fn broken(a: Missing) { }",
        "sound S { volume: CUES[0].loud, slide: CUES[1].loud, notes: \"C4\" }",
    );
    assert!(sounds.problems.is_empty(), "{:?}", sounds.problems);
    let numbers: Vec<_> = found.into_iter().map(|(_, literal)| literal).collect();
    assert_eq!(numbers, [Literal::Number(14), Literal::Number(3)]);
}
