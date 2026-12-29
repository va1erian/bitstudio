//! What the compiler says about pictures that cannot be shown.

use rivet_machine::encode_png;
use rivet_project::{MANIFEST, Target, Unsaved};

use crate::common::project;

/// The problems of a program with a picture of `size`, on `target`.
fn problems(size: (u32, u32), manifest: &str, source: &str, target: Target) -> Vec<String> {
    let pixels = vec![255; (size.0 * size.1 * 4) as usize];
    let files = Unsaved::from([
        (
            MANIFEST.into(),
            format!("title = \"T\"\n{manifest}").into_bytes(),
        ),
        (
            "a.png".into(),
            encode_png(size.0, size.1, &pixels).expect("a picture"),
        ),
        ("src/main.rv".into(), source.into()),
    ]);
    match project(&files).check(target, &files) {
        Ok(_) => Vec::new(),
        Err(problems) => problems.iter().map(ToString::to_string).collect(),
    }
}

const PROGRAM: &str = "\nlet A = picture(\"a.png\"); on start { screen.picture(A); }";

/// Checks that there is one problem, on line 2, that says `wanted`.
fn says(wanted: &str, problems: &[String]) {
    let [problem] = problems else {
        panic!("{problems:?}");
    };
    assert!(problem.contains("main.rv:2:"), "{problem}");
    assert!(problem.contains(wanted), "{problem}");
}

#[test]
fn a_picture_has_the_size_of_a_screen() {
    for target in Target::FLAT {
        for height in [8, 184, 224] {
            assert_eq!(problems((320, height), "", PROGRAM, target), [""; 0]);
        }
        for size in [
            (320, 192),
            (320, 216),
            (320, 232),
            (320, 100),
            (312, 224),
            (8, 8),
        ] {
            says("picture `A`", &problems(size, "", PROGRAM, target));
        }
        let narrow = problems((256, 224), "", PROGRAM, target);
        assert_eq!(narrow.is_empty(), target == Target::Snes, "{narrow:?}");
    }
}

#[test]
fn a_canvas_leaves_no_room() {
    let canvas = "[canvas]\nwidth = 8\nheight = 8\ninks = [\"#ffffff\"]\n";
    let problems = problems((320, 224), canvas, PROGRAM, Target::Snes);
    says("`[canvas]`", &problems);
}

#[test]
fn a_file_has_to_be_there() {
    let missing = PROGRAM.replace("a.png", "b.png");
    says("b.png", &problems((320, 224), "", &missing, Target::Pc));
}

#[test]
fn pictures_count_as_stages() {
    let many: String = (0..128)
        .map(|i| format!("let A{i} = picture(\"a.png\"); "))
        .collect();
    let source = format!("\n{many}");
    says(
        "stages and pictures",
        &problems((320, 8), "", &source, Target::Pc),
    );
}

#[test]
fn there_are_none_in_space() {
    let problems = problems((320, 224), "kind = \"3d\"", PROGRAM, Target::Pc);
    assert!(!problems.is_empty());
}
