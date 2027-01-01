//! `screen.spotlight` and what the compiler makes of its circles.

use rivet_mir::assets::LINES;
use rivet_mir::{Program, Target};

use crate::options::{Canvas, Ink};

use super::{compiled, messages, options, try_compile, try_with};

const SAID: &str = "on start { screen.spotlight(spotlight(2, 4), 100, 100); }";

fn said_by(target: Target) -> Vec<String> {
    let found = try_compile(SAID, target).expect_err("it has none");
    found.into_iter().map(|d| d.message).collect()
}

#[test]
fn a_mega_drive_has_none() {
    let wanted = "a Mega Drive has no `screen.spotlight`";
    assert_eq!(said_by(Target::MegaDrive), [wanted]);
    let bands = "on start { screen.spotlight_off(0, 5); screen.spotlight_between(0, 5, 3, 9); }";
    assert!(try_compile(bands, Target::Snes).is_ok());
    let found = try_compile(bands, Target::MegaDrive).expect_err("it has none");
    let help = found[0].help.as_deref().expect("some help");
    assert!(help.contains("`light.snes.pc.rv`"), "{help}");
    assert_eq!(found.len(), 2);
    // Nor does a constant condition hide it, as all branches are compiled.
    let hidden = format!("system s if !target.megadrive {{ }} {SAID}");
    assert!(try_compile(&hidden, Target::MegaDrive).is_err());
    // The circles alone do no harm.
    let circle = "let A: spotlight = spotlight(2, 4); on start { let b = A; }";
    assert!(try_compile(circle, Target::MegaDrive).is_ok());
}

#[test]
fn a_super_nintendo_has_it_or_a_canvas() {
    for (target, fits) in [(Target::Snes, false), (Target::Pc, true)] {
        let mut options = options(target);
        options.canvas = Some(Canvas {
            width: 64,
            height: 64,
            inks: vec![Ink([255; 3])],
        });
        let found = try_with(SAID, &options);
        assert_eq!(found.is_ok(), fits, "{target:?}");
        if let Err(found) = found {
            let wanted = "a Super Nintendo has no `screen.spotlight` beside a canvas";
            assert_eq!(found[0].message, wanted);
        }
    }
}

#[test]
fn its_radii_are_constants_in_order() {
    for (radii, part) in [
        ("4", "`spotlight` takes 2 values"),
        ("5, 4", "4"),
        ("0, 0", "255"),
        ("-1, 4", "4"),
        ("4, 256", "255"),
        ("x, 9", "known when the program is compiled"),
    ] {
        let source = format!("fn f(x: i16) {{ let a = spotlight({radii}); }}");
        let found = messages(&source);
        assert!(
            found.len() == 1 && found[0].contains(part),
            "{radii}: {found:?}"
        );
    }
}

/// The widths of both circles, and nothing else of the pool.
fn widths(program: &Program) -> &[u16] {
    &program.assets.lines[LINES..]
}

#[test]
fn a_circle_is_the_same_on_all_sides() {
    // Of 4 pixels around their corner, and 2 in the middle of it.
    assert_eq!(
        widths(&compiled(SAID)),
        [2, 3, 4, 4, 4, 4, 3, 2, 1, 2, 2, 1]
    );
    for radius in [1, 2, 7, 44, 255] {
        let source = format!("on start {{ screen.spotlight(spotlight(0, {radius}), 0, 0); }}");
        let program = compiled(&source);
        let widths = widths(&program);
        assert_eq!(widths.len(), 2 * radius);
        assert!(widths.iter().eq(widths.iter().rev()));
        assert_eq!(widths[radius], radius as u16);
        assert!(widths.iter().all(|w| (1..=255).contains(w)), "{radius}");
    }
}

#[test]
fn others_pay_nothing_for_it() {
    let program = compiled("let A: spotlight = spotlight(2, 4); on start { log(1); }");
    assert!(program.assets.lines.is_empty());
    assert!(!program.has_spotlight());
    let names = program.globals.iter().map(|g| g.name.as_str());
    assert!(names.clone().all(|name| !name.starts_with("__spot")));
    // And it needs no lines with a colour.
    assert!(compiled(SAID).has_spotlight() && !compiled(SAID).sets_lines());
}
