//! What tools are told about sounds.

use rivet_mir::Target;

use crate::{Literal, Source, sounds};

fn listed(text: &str) -> (crate::Sounds, Vec<(String, Literal)>) {
    let source = Source {
        name: "main.rv".into(),
        text: text.into(),
    };
    let sounds = sounds(&[source]);
    let cut = |span: &rivet_syntax::Span| text[span.start as usize..span.end as usize].to_owned();
    let mut found: Vec<_> = sounds.literals.iter().collect();
    found.sort_by_key(|(span, _)| span.start);
    let found = found.into_iter().map(|(s, l)| (cut(s), *l)).collect();
    (sounds, found)
}

#[test]
fn settings_come_with_their_numbers_whatever_else_is_wrong() {
    let (sounds, found) = listed(
        "const LOUD: i16 = 9;
        sound S { volume: LOUD + 1, slide: -4, notes: \"C4\" }
        instrument HISS { fm { noise: LOUD > 3 } }
        system broken { nothing_like_this(); }",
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
    let sixteen = vec!["9"; 16].join("|");
    let program = |count: usize| {
        let names: Vec<String> = (0..count).map(|n| format!("I{n}")).collect();
        let declared: String = names
            .iter()
            .map(|n| {
                format!("instrument {n} {{ note: \"C4\", wave {{ waves: \"{sixteen}\" }} }}\n")
            })
            .collect();
        let notes = names.join(" ");
        let effect = |name| format!("sound {name} {{ instrument: I0, notes: \"{notes} C4\" }}\n");
        format!("{declared}{}{}", effect("S"), effect("T"))
    };
    let used = |count| {
        let (sounds, _) = listed(&program(count));
        let waves = sounds.problems.iter().filter(|(target, problem)| {
            *target == Target::Pc && problem.message.contains("more than 64 waves")
        });
        (sounds.usage.instruments, sounds.usage.waves, waves.count())
    };
    assert_eq!(used(4), (4, 64, 0));
    assert_eq!(used(6), (6, 96, 1));
}

#[test]
fn a_mistake_in_a_sound_is_reported_and_has_no_number() {
    let (sounds, found) = listed("sound S { speed: 5, volume: 99, notes: \"C4\" }");
    assert_eq!(found, [("5".to_owned(), Literal::Number(5))]);
    assert!(sounds.problems[0].1.message.contains("0 to 15"));
}

/// Each setting of a table is taken at its limits and refused beyond them, and
/// one that is in no table is refused.
#[test]
fn the_tables_say_what_is_accepted() {
    use crate::settings::{ENVELOPE, FM, Field, MANNER, OPERATOR, SPEED, SWEEP, VOLUME};
    const PLAIN: &str = "operator {}";
    let instrument = |manner: &str, fm: &str, operator: &str, wave: &str| {
        format!(
            "instrument I {{ {manner} fm {{ {fm} operator {{ {operator} }} \
             {PLAIN} {PLAIN} {PLAIN} }} wave {{ {wave} }} }}"
        )
    };
    let many = ["9"; crate::MAX_SWEEP].join("|");
    let accepts = |text: String| listed(&text).0.problems.is_empty();
    let check = |fields: &[Field], text: &dyn Fn(&str) -> String| {
        for field in fields {
            let at = |value: i16| accepts(text(&format!("{}: {value},", field.name)));
            assert!(at(field.low) && at(field.high), "{field:?}");
            assert!(at(field.default), "{field:?}");
            assert!(!at(field.low - 1) && !at(field.high + 1), "{field:?}");
        }
        assert!(!accepts(text("tempo: 1,")));
    };
    let waves = format!("waves: \"{many}\",");
    check(&MANNER, &|s| instrument(s, "", "", &waves));
    check(&FM, &|s| instrument("", s, "", &waves));
    check(&OPERATOR, &|s| instrument("", "", s, &waves));
    check(&ENVELOPE, &|s| {
        instrument("", "", "", &format!("{waves}{s}"))
    });
    check(&ENVELOPE, &|s| {
        instrument("", "", "", &format!("noise: true, {s}"))
    });
    check(&SWEEP, &|s| instrument("", "", "", &format!("{waves}{s}")));
    check(&[SPEED, VOLUME], &|s| {
        format!("sound S {{ {s} notes: \"C4\" }}")
    });
    check(&MANNER, &|s| format!("sound S {{ {s} notes: \"C4\" }}"));
    check(&[SPEED], &|s| {
        format!("music M {{ {s} track {{ notes: \"C4\" }} }}")
    });
}

#[test]
fn a_missing_part_is_a_problem_of_one_machine() {
    let (sounds, _) = listed(
        "instrument HISS { fm { noise: true } }
        sound S { instrument: HISS, notes: \"C4\" }",
    );
    let machines: Vec<Target> = sounds.problems.iter().map(|(target, _)| *target).collect();
    let others = Target::ALL.into_iter().filter(|t| *t != Target::MegaDrive);
    assert_eq!(machines, others.collect::<Vec<_>>());
}
