//! What belongs in a sound file, and how it goes with the code.

use rivet_mir::Target;

use super::{Project, messages, sound_messages, try_sounds, with_sounds};
use crate::{Literal, sounds};

const HIT: &str = "sound HIT { notes: \"C4\" }";

#[test]
fn a_sound_file_shares_its_names_with_the_code() {
    let code = "let SOUNDS: [sound; 1] = [HIT]; on start { play(SOUNDS[0]); play_music(M); }";
    let file = format!("{HIT} music M {{ track {{ notes: \"C4\" }} }}");
    for target in Target::FLAT {
        assert!(try_sounds(&file, code, target).is_ok());
    }
}

#[test]
fn a_name_is_taken_in_both_kinds_of_source() {
    for code in [
        "let HIT = 1;",
        "fn HIT() {}",
        "struct HIT;",
        "enum HIT { A }",
    ] {
        let found = sound_messages(HIT, code);
        assert_eq!(found, ["`HIT` is already declared"], "{code}");
    }
}

#[test]
fn a_setting_names_constants_of_the_code() {
    let file = "sound S { volume: LOUD + 1, notes: \"C4\" }";
    let found = sounds(
        rivet_mir::Kind::Flat,
        &with_sounds(file, "let LOUD: i16 = 9;"),
        &Project,
    );
    assert!(found.problems.is_empty(), "{:?}", found.problems);
    let numbers: Vec<Literal> = found.literals.into_values().collect();
    assert_eq!(numbers, [Literal::Number(10)]);
    assert!(try_sounds(file, "let LOUD: i16 = 9;", Target::Pc).is_ok());
    assert_eq!(sound_messages(file, ""), ["there is no `LOUD` here"]);
}

#[test]
fn code_in_a_sound_file_is_an_error_with_a_position() {
    let file = format!("{HIT}\nfn f() {{}}");
    let problems = try_sounds(&file, "", Target::Pc).expect_err("it has a problem");
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].message.contains("holds only"), "{problems:?}");
    let span = problems[0].at.span().unwrap();
    assert_eq!(span.file, 1);
    assert_eq!(&file[span.start as usize..span.end as usize], "fn");
}

#[test]
fn a_sound_in_code_is_an_error() {
    let found = messages(HIT);
    assert_eq!(found, ["there is no `sound`; write it in a `.snd` file"]);
}
