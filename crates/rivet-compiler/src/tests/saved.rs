//! What is wrong with a mark is told at its place.

use rivet_mir::Target;

use super::{messages, try_compile};

#[test]
fn wrong_marks_are_explained() {
    for (source, wanted) in [
        (
            "@saved let A: i16 = 1;",
            "`A` never changes, so there is nothing to save",
        ),
        ("@saved let mut a: text = \"\";", "a `text` cannot be saved"),
        (
            "@saved let mut a: Entity = none;",
            "a `Entity` cannot be saved",
        ),
        (
            "@saved(0..=1) let mut a: bool = true;",
            "a `bool` has no range",
        ),
        (
            "enum E { A, B } @saved(0..=1) let mut a: E = E::A;",
            "a `E` has no range",
        ),
        (
            "@saved(3..=2) let mut a: i16 = 3;",
            "nothing is in this range",
        ),
        (
            "@saved(0..=256) let mut a: u8 = 3;",
            "256 does not fit in `u8`",
        ),
        (
            "@saved(since 0) let mut a: u8 = 3;",
            "the first layout is `since 1`",
        ),
        (
            "struct S { a: i16 } @saved let mut s = S {};",
            "a struct is not saved as a whole",
        ),
        (
            "struct S { @saved a: i16 } on start { spawn(S {}); }",
            "no variable is a `S`, so this is not saved",
        ),
        (
            "@saved let mut a: [i32; 337] = [0; 337]; @saved let mut b: bool = true;",
            "a slot has room for 1348 bytes, and this is beyond them",
        ),
        (
            "on start { save.keep(0); }",
            "nothing is marked to be saved",
        ),
        (
            "@saved let mut a: u8 = 0; let mut b: u8 = 0; on start { log(save.peek(b) as i32); }",
            "this is not marked `@saved`, so no saved game has it",
        ),
        (
            "@saved let mut a: u8 = 0; on start { save.peek(a, a); }",
            "`peek` takes 1 values, not 2",
        ),
    ] {
        let messages = messages(source);
        assert_eq!(messages, [wanted], "{source}");
    }
}

/// The word means something behind an `@` only.
#[test]
fn saved_can_be_a_name() {
    let source = "struct S { saved: bool, @saved(0..=9) since: i16 } let mut s = S {};
        let since: i16 = 3; @saved(since..=9) let mut a: i16 = 3;
        fn saved(a: i16) { log(a as i32); }
        on start { saved(1); s.saved = true; save.keep(0); }";
    assert!(try_compile(source, Target::Pc).is_ok());
}

/// A slot of a 3D project has less room, so that a memory card has all three.
#[test]
fn a_3d_project_saves_too() {
    let source =
        |len| format!("@saved let mut a: [u8; {len}] = [0; {len}]; on start {{ save.keep(0); }}");
    for target in Target::SPACE {
        assert!(try_compile(&source(1268), target).is_ok());
        let problems = try_compile(&source(1269), target).expect_err("it is too much");
        let wanted = "a slot has room for 1268 bytes, and this is beyond them";
        assert_eq!(problems[0].message, wanted);
        let problems = try_compile("@saved let mut a: vec = vec(0.0, 0.0, 0.0);", target);
        assert_eq!(
            problems.expect_err("it cannot")[0].message,
            "a `vec` cannot be saved"
        );
    }
}
