//! Sources for certain machines: which file a machine gets, and what is said when one lacks
//! what the others need of it.

mod pictures;
mod unused;

use rivet_project::{MANIFEST, Problem, Project, Target, Unsaved};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

/// A project in a folder that is removed in the end.
struct Folder(PathBuf);

impl Folder {
    fn with(files: &[(&str, &str)]) -> Folder {
        let files: Vec<(&str, &[u8])> = files.iter().map(|(n, t)| (*n, t.as_bytes())).collect();
        Folder::of_bytes(&files)
    }

    fn of_bytes(files: &[(&str, &[u8])]) -> Folder {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let id = (std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let root = std::env::temp_dir().join(format!("rivet-versions-{}-{}", id.0, id.1));
        let _ = std::fs::remove_dir_all(&root);
        let folder = Folder(root);
        let manifest = (MANIFEST, &b"title = \"T\"\n"[..]);
        for (name, text) in [manifest].iter().chain(files) {
            let file = folder.0.join(name);
            std::fs::create_dir_all(file.parent().expect("a folder")).expect("it is made");
            std::fs::write(file, text).expect("it is written");
        }
        folder
    }

    fn project(&self) -> Project {
        Project::open(&self.0).expect("a manifest")
    }

    /// What is wrong for a machine, each on one line without the help.
    fn wrong(&self, target: Target) -> Vec<String> {
        let checked = self.project().check(target, &Unsaved::new());
        lines(&checked.err().unwrap_or_default())
    }

    fn unused(&self) -> Vec<String> {
        lines(&self.project().warnings(&Unsaved::new()).expect("no errors"))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn lines(problems: &[Problem]) -> Vec<String> {
    let shown = problems.iter().map(ToString::to_string);
    shown
        .map(|line| line.split('\n').next().unwrap_or_default().to_owned())
        .collect()
}

const MAIN: &str = "on start { log(veil(1)); }\nsystem last { }";

#[test]
fn each_machine_gets_its_file_in_the_place_of_the_common_one() {
    let folder = Folder::with(&[
        ("src/main.rv", "on start { screen.backdrop(VEIL); }"),
        ("src/veil.rv", "let VEIL = color(255, 255, 255);"),
        ("src/veil.md.rv", "let VEIL = color(255, 0, 0);"),
        ("src/veil.pc.snes.rv", "let VEIL = color(0, 0, 255);"),
        ("src/veil_more.rv", "system more { }"),
        ("src/a/veil.rv", "system apart { }"),
    ]);
    let project = folder.project();
    for (target, file, seen) in [
        (Target::Pc, "src/veil.pc.snes.rv", [false, false, true]),
        (Target::MegaDrive, "src/veil.md.rv", [true, false, false]),
        (Target::Snes, "src/veil.pc.snes.rv", [false, false, true]),
    ] {
        let names = project.source_names(target).expect("names");
        let wanted = ["src/main.rv", "src/a/veil.rv", file, "src/veil_more.rv"];
        assert_eq!(names, wanted);
        let game = project.build(target).expect("it builds");
        let mut machine = game.machine().expect("it loads");
        for _ in 0..90 {
            machine.step(Default::default()).expect("it runs");
        }
        let (width, height) = machine.size();
        let middle = ((height / 2 * width + width / 2) * 4) as usize;
        let shown = &machine.picture()[middle..middle + 3];
        let bright: Vec<bool> = shown.iter().map(|part| *part > 100).collect();
        assert_eq!(bright, seen, "{target:?}: {shown:?}");
    }
}

#[test]
fn wrong_names_are_told() {
    let veil = "fn veil(x: i16) -> i32 { 1 }";
    for (files, wanted) in [
        (
            &["src/veil.rv", "src/veil.sness.rv"][..],
            "src/veil.sness.rv:1:1: there is no machine `sness`",
        ),
        (
            &["src/veil.rv", "src/veil.ps1.rv"],
            "src/veil.ps1.rv:1:1: there is no machine `ps1`",
        ),
        (
            &["src/veil.rv", "src/veil..rv"],
            "src/veil..rv:1:1: there is no machine ``",
        ),
        (
            &["src/veil.rv", "src/veil.md.md.rv"],
            "src/veil.md.md.rv:1:1: the name has `md` twice",
        ),
        (
            &["src/veil.rv", "src/veil.md.rv", "src/veil.snes.md.rv"],
            "src/veil.snes.md.rv:1:1: src/veil.md.rv is for `md` already",
        ),
        (
            &["src/veil.md.rv", "src/veil.pc.rv"],
            "src/veil.md.rv:1:1: there is no version of this for `snes`",
        ),
        (
            &["src/veil.rv", "src/main.md.rv"],
            "src/main.md.rv:1:1: `main.rv` is the same for all machines",
        ),
    ] {
        let mut all = vec![("src/main.rv", MAIN)];
        all.extend(files.iter().map(|name| (*name, veil)));
        let folder = Folder::with(&all);
        assert_eq!(folder.wrong(Target::Pc), [wanted]);
    }
}

#[test]
fn a_project_needs_versions_for_its_own_machines_only() {
    let folder = Folder::with(&[
        (MANIFEST, "title = \"T\"\ntargets = [\"md\", \"snes\"]\n"),
        ("src/main.rv", MAIN),
        ("src/veil.md.rv", "fn veil(x: i16) -> i32 { 1 }"),
        ("src/veil.snes.rv", "fn veil(x: i16) -> i32 { 2 }"),
        // Neither is in any game.
        ("src/veil.rv", "this is not read"),
        ("src/veil.pc.rv", "nor this"),
    ]);
    assert_eq!(folder.wrong(Target::MegaDrive), [""; 0]);
    assert_eq!(folder.wrong(Target::Snes), [""; 0]);
    assert_eq!(folder.unused(), [""; 0]);
}

/// What is wrong on a Mega Drive with a version of `common` for it.
fn compared(main: &str, common: &str, own: &str) -> Vec<String> {
    let folder = Folder::with(&[
        ("src/main.rv", main),
        ("src/veil.rv", common),
        ("src/veil.md.rv", own),
    ]);
    assert_eq!(folder.wrong(Target::Pc), [""; 0], "{main}");
    folder.wrong(Target::MegaDrive)
}

#[test]
fn what_is_missing_is_told_in_the_version() {
    for (main, common, name) in [
        (
            "on start {\n log(veil(1)); log(veil(2)); }",
            "fn veil(x: i16) -> i32 { 1 }",
            "veil",
        ),
        ("on start {\n run(veil); }", "fn veil() { }", "veil"),
        ("on start {\n log(VEIL); }", "let VEIL: i32 = 1;", "VEIL"),
        (
            "on start {\n veil.x = 1; }",
            "struct Veil { x: i16 }\nlet mut veil = Veil { };",
            "veil",
        ),
        (
            "on start {\n spawn(Veil { }); }",
            "struct Veil { x: i16 }",
            "Veil",
        ),
        (
            "on start { }\nsystem s { for (v: Veil) { log(v.x as i32); } }",
            "struct Veil { x: i16 }",
            "Veil",
        ),
        (
            "on start { }\nlet mut own = Veil { };\nsystem s { own.x = 1; }",
            "struct Veil { x: i16 }",
            "Veil",
        ),
        (
            "on start { }\nfn f(x: Veil) { }\nsystem s { f(Veil::A); }",
            "enum Veil { A, B }",
            "Veil",
        ),
        (
            "on start {\n for v in Veil { log(v as i32); } }",
            "enum Veil { A, B }",
            "Veil",
        ),
        (
            "on start {\n log(Veil::A as i32); }",
            "enum Veil { A, B }",
            "Veil",
        ),
        ("on start { veil(); }\non veil { }", "fn veil();", "veil"),
    ] {
        let found = compared(main, common, "system other { }");
        let line = main.lines().position(|line| line.contains(name));
        let line = 1 + line.expect("it is named");
        let wanted = format!("src/veil.md.rv:1:1: `{name}` is missing; src/main.rv:{line} uses it");
        assert_eq!(found, [wanted], "{main}");
    }
}

#[test]
fn what_is_different_is_told_in_the_version() {
    for (main, common, own, wanted) in [
        (
            "on start { veil(1, 2); }",
            "fn veil(x: i16, y: i16) { }",
            "fn veil(x: i16) { }",
            "`veil` is `fn(i16)` here, but `fn(i16, i16)` in src/veil.rv:1",
        ),
        (
            "on start { log(veil() as i32); }",
            "fn veil() -> i16 { 1 }",
            "fn veil() -> u8 { 1 }",
            "`veil` is `fn() -> u8` here, but `fn() -> i16` in src/veil.rv:1",
        ),
        (
            "on start { log(VEIL as i32); }",
            "let VEIL: i16 = 1;",
            "let VEIL: u8 = 1;",
            "`VEIL` is a constant of type `u8` here, but a constant of type `i16` in src/veil.rv:1",
        ),
        (
            "on start { log(Veil::A as i32); }",
            "enum Veil { A, B }",
            "enum Veil { B, A }",
            "`Veil` is `enum { B, A }` here, but `enum { A, B }` in src/veil.rv:1",
        ),
        (
            "on start { log(VEIL); }",
            "let VEIL: i32 = 1;",
            "let VEIL = 1;",
            "`VEIL` is a constant of type `i16` here, but a constant of type `i32` in src/veil.rv:1",
        ),
        // Main does not name the type, but looks into it.
        (
            "on start { log(veil.x as i32); }",
            "struct Veil { x: i16 }\nlet mut veil = Veil { };",
            "struct Veil { y: i16 }\nlet mut veil = Veil { };",
            "`Veil` is `struct { y: i16 }` here, but `struct { x: i16 }` in src/veil.rv:1",
        ),
    ] {
        let found = compared(main, common, own);
        let at = if own.starts_with("fn") {
            "1:4"
        } else {
            found[0]
                .split(": ")
                .next()
                .unwrap_or_default()
                .trim_start_matches("src/veil.md.rv:")
        };
        assert_eq!(found, [format!("src/veil.md.rv:{at}: {wanted}")]);
    }
}

#[test]
fn what_only_a_version_uses_is_its_own_business() {
    let main = "on start { let size = 1; veil(size); let help = 2; log(help as i32); }";
    let common = "let SIZE = 3; let mut list: [i16; 4] = [0; 4];
        fn help() -> i16 { list[SIZE] } fn veil(x: i16) { log(help() as i32); }";
    let own = "enum SIZE { A } fn help(x: fix) { } fn size() { }
        fn veil(other: i16) { help(1.0); size(); log(SIZE::A as i32); }";
    assert_eq!(compared(main, common, own), [""; 0]);
    // Lengths, values, the order of fields and types that are not written may differ.
    let main = "on start { log(A[0] as i32 + B); spawn(V { x: 1 }); }";
    let common = "let A: [u8; 2] = [1; 2]; let B: i32 = 4; struct V { x: i16, y: fix }";
    let own = "let A: [u8; 3] = [2; 3]; let B: i32 = 5; struct V { y: fix, x: i16 = 2 }";
    assert_eq!(compared(main, common, own), [""; 0]);
}

#[test]
fn what_never_meets_the_first_version_may_use_it_otherwise() {
    let files = [
        ("src/main.rv", "on start { dark(); veil(); }"),
        ("src/veil.rv", "fn veil() { size(); }\nfn size() { }"),
        (
            "src/veil.md.rv",
            "fn veil() { size(1); }\nfn size(x: i16) { }",
        ),
        // The first by its name, but only a Mega Drive has it.
        ("src/dark.rv", "fn dark() { size(2); }"),
        ("src/dark.pc.snes.rv", "fn dark() { }"),
    ];
    let folder = Folder::with(&files);
    for target in [Target::Pc, Target::MegaDrive, Target::Snes] {
        assert_eq!(folder.wrong(target), [""; 0], "{target:?}");
    }
    // A Super Nintendo has this one beside the common `veil.rv`.
    let mut files = files;
    files[3] = ("src/dark.md.snes.rv", "fn dark() { size(2); }");
    files[4] = ("src/dark.pc.rv", "fn dark() { }");
    let wanted = "src/veil.md.rv:2:4: `size` is `fn(i16)` here, but `fn()` in src/veil.rv:2";
    assert_eq!(Folder::with(&files).wrong(Target::MegaDrive), [wanted]);
}

#[test]
fn the_smallest_number_has_the_type_of_the_others() {
    let main = "on start { let mut a: i16 = 0; a = LEAST; log(a as i32); }";
    for (common, own) in [("-5", "-32768"), ("-32768", "7")] {
        let [common, own] = [common, own].map(|value| format!("let LEAST = {value};"));
        assert_eq!(compared(main, &common, &own), [""; 0]);
    }
}

#[test]
fn a_stage_uses_what_it_names() {
    let image = "let HERO = image(\"gfx/ball.png\", 8, 8);";
    let flat = (
        "title = \"T\"\n",
        image,
        "src/veil.md.rv",
        Target::MegaDrive,
    );
    let mesh = "let HERO = level(\"a.level\");";
    let space = (
        "title = \"T\"\nkind = \"3d\"\n",
        mesh,
        "src/veil.ps1.rv",
        Target::Ps1,
    );
    for (manifest, asset, own, target) in [flat, space] {
        let wrong = |text: &str| {
            let folder = Folder::with(&[
                (MANIFEST, manifest),
                (
                    "src/main.rv",
                    "let HALL = stage(HERO);\non start { screen.stage(HALL); }",
                ),
                ("src/veil.rv", asset),
                (own, text),
            ]);
            folder.wrong(target)
        };
        let missing = format!("{own}:1:1: `HERO` is missing; src/main.rv:1 uses it");
        assert_eq!(wrong("system other { }"), [missing]);
        let constructor = if target == Target::Ps1 {
            "level"
        } else {
            "image"
        };
        let other = format!(
            "{own}:1:5: `HERO` is a constant of type `i16` here, but `{constructor}(..)` in src/veil.rv:1"
        );
        assert_eq!(wrong("let HERO = 3;"), [other]);
    }
}

#[test]
fn a_mistake_of_its_own_is_told_as_ever() {
    let common = "fn veil() { }";
    let found = compared("on start { veil(); }", common, "fn veil() { nothing(); }");
    assert_eq!(
        found,
        ["src/veil.md.rv:1:13: there is no function `nothing`"]
    );
    // What cannot be read lacks everything, which is no news.
    let found = compared("on start { veil(); }", common, "fn veil( { }");
    assert!(found[0].starts_with("src/veil.md.rv:1:"), "{found:?}");
    assert!(
        !found.iter().any(|line| line.contains("missing")),
        "{found:?}"
    );
}

#[test]
fn sounds_have_versions_too() {
    let sound = "sound JUMP { speed: 2, notes: \"C5\" }";
    let song = "music JUMP { speed: 2, track { instrument: piano, notes: \"C5\" } }";
    let main = ("src/main.rv", "on start { play(JUMP); }");
    let folder = Folder::with(&[main, ("src/fx.snd", sound), ("src/fx.md.snd", sound)]);
    assert_eq!(folder.wrong(Target::MegaDrive), [""; 0]);
    let folder = Folder::with(&[main, ("src/fx.snd", sound), ("src/fx.md.snd", song)]);
    let wanted = "src/fx.md.snd:1:7: `JUMP` is a song here, but a sound in src/fx.snd:1";
    assert_eq!(folder.wrong(Target::MegaDrive), [wanted]);
    let folder = Folder::with(&[main, ("src/fx.snd", sound), ("src/fx.md.snd", "")]);
    let wanted = "src/fx.md.snd:1:1: `JUMP` is missing; src/main.rv:1 uses it";
    assert_eq!(folder.wrong(Target::MegaDrive), [wanted]);
    let bell = "instrument ding { decay: 1, fm { algorithm: 4, operator { } operator { } operator { } operator { } } }";
    let folder = Folder::with(&[
        (
            "src/a.snd",
            "sound JUMP { instrument: ding, speed: 2, notes: \"C5\" }",
        ),
        main,
        ("src/fx.snd", bell),
        ("src/fx.md.snd", ""),
    ]);
    let found = folder.wrong(Target::MegaDrive);
    let wanted = "src/fx.md.snd:1:1: `instrument ding` is missing; src/a.snd:1 uses it";
    assert_eq!(folder.wrong(Target::Pc), [""; 0]);
    assert_eq!(found, [wanted]);
}

#[test]
fn a_map_uses_every_version() {
    let main = "let AREA = map(\"a.map\");\non start { things.open(AREA); }
        @place fn gate(x: i16, y: i16, worth: i16, then: script) { run(then); log(worth as i32); }";
    let common = "@place fn coin(x: i16, y: i16) { }\nlet RICH = 5;\nfn warp(x: i16) { }";
    for (own, name) in [
        ("let RICH = 5; fn warp(x: i16) { }", "coin"),
        (
            "@place fn coin(x: i16, y: i16) { } fn warp(x: i16) { }",
            "RICH",
        ),
        ("@place fn coin(x: i16, y: i16) { } let RICH = 5;", "warp"),
    ] {
        let map = "map 2 1\n1 2\nthing gate 1 1 worth=RICH then=warp(2)\nthing coin 1 1\n";
        let folder = Folder::with(&[
            ("src/main.rv", main),
            ("src/veil.rv", common),
            ("src/veil.md.rv", own),
            ("a.map", map),
        ]);
        let line = if name == "coin" { 4 } else { 3 };
        let wanted = format!("src/veil.md.rv:1:1: `{name}` is missing; a.map:{line} uses it");
        assert_eq!(folder.wrong(Target::Pc), [""; 0]);
        assert_eq!(folder.wrong(Target::MegaDrive), [wanted]);
    }
}

#[test]
fn a_file_is_looked_at_for_a_machine_that_has_it() {
    let folder = Folder::with(&[
        ("src/main.rv", MAIN),
        ("src/veil.rv", ""),
        ("src/veil.md.rv", ""),
        ("gfx/a.png", ""),
        ("gfx/a.md.png", ""),
        ("gfx/b.png", ""),
    ]);
    let project = folder.project();
    for (name, chosen, wanted) in [
        ("src/main.rv", Target::Snes, Target::Snes),
        ("src/veil.md.rv", Target::Snes, Target::MegaDrive),
        ("src/veil.rv", Target::MegaDrive, Target::Pc),
        ("src/veil.rv", Target::Snes, Target::Snes),
        ("gfx/a.md.png", Target::Snes, Target::MegaDrive),
        ("gfx/a.md.png", Target::MegaDrive, Target::MegaDrive),
        ("gfx/a.png", Target::MegaDrive, Target::Pc),
        ("gfx/b.png", Target::MegaDrive, Target::MegaDrive),
        ("gfx/none.png", Target::MegaDrive, Target::MegaDrive),
        ("rivet.toml", Target::Snes, Target::Snes),
    ] {
        assert_eq!(project.machine_of(name, chosen), wanted, "{name}");
    }
    let machines = project.machines_from(Target::Snes).expect("names");
    assert_eq!(machines, [Target::Snes, Target::MegaDrive]);
}
