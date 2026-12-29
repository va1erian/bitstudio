use super::*;
use rivet_compiler::Ink;

#[test]
fn manifests_round_trip() {
    let mut manifest = Manifest::new("Brick \"Storm\" 2!", Kind::Flat);
    manifest.author = "Someone".into();
    assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
    assert_eq!(manifest.file_name(), "brick-storm-2");
    assert_eq!(Manifest::new("é", Kind::Flat).file_name(), "game");
    assert_eq!(
        Manifest::new(&"A".repeat(300), Kind::Flat)
            .file_name()
            .len(),
        64
    );
}

#[test]
fn editing_keeps_comments() {
    let old = "# my notes\ntitle = \"A\" # the name\n\n# room for stars\nentities = 200\n";
    let mut manifest = Manifest::parse(old).unwrap();
    manifest.title = "B".into();
    manifest.author = "Someone".into();
    let new = manifest.edit(old).unwrap();
    for part in [
        "# my notes",
        "\"B\" # the name",
        "# room for stars",
        "Someone",
    ] {
        assert!(new.contains(part), "{new}");
    }
    assert_eq!(Manifest::parse(&new), Ok(manifest));
    assert!(Manifest::new("A", Kind::Flat).edit("title = [").is_err());
}

#[test]
fn the_font_and_the_canvas_are_read_and_kept() {
    let old = "title = \"A\"\n\n[font]\nletters = 100 # for the menu\n\n\
               [canvas]\nwidth = 16\nheight = 8\ninks = [\n  \"#Ff8000\", # orange\n]\n";
    let mut manifest = Manifest::parse(old).unwrap();
    assert_eq!(manifest.font.letters, Some(100));
    let canvas = manifest.canvas.as_ref().expect("a canvas");
    assert_eq!(canvas.inks, [Ink([255, 128, 0])]);
    assert_eq!(manifest.edit(old).as_deref(), Ok(old));
    assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
    manifest.font.file = Some("gfx/font.png".into());
    manifest.canvas = None;
    let new = manifest.edit(old).unwrap();
    assert_eq!(Manifest::parse(&new), Ok(manifest), "{new}");
}

#[test]
fn mistakes_in_the_tables_are_reported_with_their_line() {
    for (table, part) in [
        ("[font]\nletters = -1", "letters"),
        ("[font]\nsize = 1", "size"),
        ("[canvas]\nwidth = 8\nheight = 8", "inks"),
        (
            "[canvas]\nwidth = 8\nheight = 8\ninks = [\"red\"]",
            "#rrggbb",
        ),
        (
            "[canvas]\nwidth = 8\nheight = 8\ninks = [\"#12345g\"]",
            "#rrggbb",
        ),
        (
            "[canvas]\nwidth = 8\nheight = 8\ninks = [\"#1234é\"]",
            "#rrggbb",
        ),
        (
            "[canvas]\nwidth = 8\nheight = 8\ninks = []\ndepth = 2",
            "depth",
        ),
    ] {
        let text = format!("title = 'A'\n{table}");
        let problem = Manifest::parse(&text).expect_err(table);
        assert!(
            problem.contains(part) && problem.contains("line "),
            "{problem}"
        );
    }
}

#[test]
fn projects_are_2d_for_every_machine_unless_they_say_so() {
    let targets = |text: &str| Manifest::parse(text).map(|m| m.targets);
    assert_eq!(targets("title = 'A'"), Ok(Targets::all(Kind::Flat)));
    let space = "title = 'A'\nkind = '3d'";
    assert_eq!(targets(space), Ok(Targets::all(Kind::Space)));
    let some = targets("title = 'A'\ntargets = ['snes', 'pc', 'snes']").unwrap();
    assert_eq!(some.list(), [Target::Pc, Target::Snes]);
    assert_eq!(some.first(), Target::Pc);
    assert_eq!(some.named("snes"), Ok(Target::Snes));
    let problem = some.named("md").expect_err("left out");
    assert_eq!(
        problem,
        "this project is not for `md`, but for `pc`, `snes`"
    );
}

#[test]
fn the_targets_are_kept_and_changed() {
    let old = "title = \"A\"\nkind = \"3d\" # with depth\n\
               targets = [\n  \"ps1\", # for the shelf\n]\n";
    let mut manifest = Manifest::parse(old).unwrap();
    assert_eq!(manifest.targets.list(), [Target::Ps1]);
    assert_eq!(manifest.edit(old).as_deref(), Ok(old));
    for targets in [Targets::all(Kind::Space), Targets::all(Kind::Flat)] {
        manifest.targets = targets;
        let new = manifest.edit(old).unwrap();
        assert_eq!(Manifest::parse(&new), Ok(manifest.clone()), "{new}");
        assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
    }
}

#[test]
fn the_rate_is_kept_and_changed() {
    let old = "title = \"A\"\nkind = \"3d\"\nrate = 30 # for the console\n";
    let mut manifest = Manifest::parse(old).unwrap();
    assert_eq!(manifest.rate, Rate::Half);
    assert_eq!(manifest.edit(old).as_deref(), Ok(old));
    assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
    manifest.rate = Rate::Full;
    let new = manifest.edit(old).unwrap();
    assert_eq!(Manifest::parse(&new), Ok(manifest), "{new}");
}

#[test]
fn whether_pictures_are_packed_is_kept_and_changed() {
    let old = "title = \"A\"\npack_pictures = true # it was full\n\n[font]\nletters = 9\n";
    let mut manifest = Manifest::parse(old).unwrap();
    assert!(manifest.pack_pictures);
    assert_eq!(manifest.edit(old).as_deref(), Ok(old));
    assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
    manifest.pack_pictures = false;
    let new = manifest.edit(old).unwrap();
    assert!(!new.contains("pack_pictures"), "{new}");
    assert_eq!(Manifest::parse(&new), Ok(manifest), "{new}");
}

#[test]
fn the_chip_is_kept_and_changed() {
    let old = "title = \"A\"\nsnes_chip = \"sa1\" # to think faster\n\n[font]\nletters = 9\n";
    let mut manifest = Manifest::parse(old).unwrap();
    assert_eq!(manifest.snes_chip, Some(Chip::Sa1));
    assert_eq!(manifest.edit(old).as_deref(), Ok(old));
    assert_eq!(Manifest::parse(&manifest.to_text()), Ok(manifest.clone()));
    manifest.snes_chip = None;
    let new = manifest.edit(old).unwrap();
    assert!(!new.contains("snes_chip"), "{new}");
    assert_eq!(Manifest::parse(&new), Ok(manifest), "{new}");
}

#[test]
fn mistakes_about_targets_are_reported_with_their_line() {
    for (lines, wanted) in [
        ("kind = '4d'", "line 2: `kind` is \"2d\" or \"3d\""),
        (
            "targets = [\n 'pc',\n 'ps1',\n]",
            "line 4: `ps1` is no target of a 2d project; there are `pc`, `md`, `snes`",
        ),
        (
            "kind = '3d'\ntargets = ['md']",
            "line 3: `md` is no target of a 3d project; there are `pc`, `ps1`, `n64`",
        ),
        ("rate = 30", "line 2: a 2D project has no `rate`"),
        (
            "kind = '3d'\npack_pictures = true",
            "line 3: a 3D project has no `pack_pictures`",
        ),
        ("snes_chip = 'fx'", "line 2: `snes_chip` is \"sa1\""),
        (
            "kind = '3d'\nsnes_chip = 'sa1'",
            "line 3: a 3D project has no `snes_chip`",
        ),
        ("targets = []", "line 2: `targets` is empty"),
        (
            "kind = '3d'\n[canvas]\nwidth = 8\nheight = 8\ninks = []",
            "line 3: a 3D project has no `[canvas]`",
        ),
    ] {
        let problem = Manifest::parse(&format!("title = 'A'\n{lines}"));
        assert_eq!(problem.expect_err(lines), wanted);
    }
}

#[test]
fn mistakes_are_reported() {
    for (text, part) in [
        ("", "title"),
        ("title = ' '", "empty"),
        ("title = 'A'\nentities = 0", "from 1"),
        ("title = 'A'\nentities = 513", "from 1"),
        ("title = 'A'\nspeed = 1", "speed"),
        ("title = 'A'\nkind = '3d'\nrate = 50", "30 or 60"),
    ] {
        let problem = Manifest::parse(text).expect_err(text);
        assert!(problem.contains(part), "{text}: {problem}");
    }
}
