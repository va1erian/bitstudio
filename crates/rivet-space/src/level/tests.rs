use super::*;

const YARD: &str = "# The yard at dusk.
light 0.5 -0.8 0.4   #ffd6aa #605c80  # low
fog 4 15.5
backdrop #585070

near 32
mesh ground models/ground.mesh
mesh crate  models/crate.mesh   # with a lid

# The floor.
put ground 0 0 0  behind=3
put crate -6.125 0 7.5  yaw=1200 tint=#ffe0c0 ghost # by the tree
thing gem  3 0.8 -4 always says=\"go # on\"
# The end.
";

fn yard() -> Level {
    Level::parse(YARD).expect("it is right")
}

#[test]
fn a_level_is_written_as_it_was_read() {
    let level = yard();
    assert_eq!(level.to_text(), YARD);
    let light = level.light().expect("there is one");
    assert_eq!(light.way, [500, -800, 400]);
    assert_eq!(light.shade, [0x60, 0x5c, 0x80]);
    assert_eq!((level.fog(), level.near()), ([4000, 15_500], 32_000));
    assert_eq!(level.backdrop(), [0x58, 0x50, 0x70]);
    let pieces: Vec<_> = level.pieces().collect();
    let [(ground, _), (crated, line)] = pieces.as_slice() else {
        panic!("{pieces:?}");
    };
    assert_eq!((ground.mesh, ground.behind), (0, 3000));
    assert_eq!(
        (crated.turn, crated.presence),
        ([1200, 0, 0], Presence::Ghost)
    );
    assert_eq!((line.what.at, line.number()), ([-6125, 0, 7500], Some(12)));
    let (gem, _) = level.things().next().expect("there is one");
    assert_eq!(gem.value("says"), Some("\"go # on\""));
}

#[test]
fn only_what_changed_is_written_anew() {
    let mut level = yard();
    level.placed[1].what.at[0] = -500;
    let What::Piece(piece) = &mut level.placed[1].what.what else {
        panic!("it is a mesh");
    };
    piece.turn = [0, 0, 9];
    let new = Placed {
        what: What::Piece(Piece::new(1)),
        at: [1, -20, 0],
    };
    level.placed.push(Line::new(new));
    let wanted = YARD
        .replace(
            "put crate -6.125 0 7.5  yaw=1200 tint=#ffe0c0 ghost # by",
            "put crate -0.5 0 7.5 roll=9 tint=#ffe0c0 ghost # by",
        )
        .replace("# The end", "put crate 0.001 -0.02 0\n# The end");
    assert_eq!(level.to_text(), wanted);
}

#[test]
fn a_mesh_is_written_with_the_name_that_programs_have_for_it() {
    let mut level = Level::parse("mesh a b\nput a 0 0 0 name=door hidden").expect("it is right");
    let name = |level: &Level| level.pieces().next().expect("one").0.name.clone();
    assert_eq!(name(&level).as_deref(), Some("door"));
    level.placed[0].what.at[0] = PARTS;
    assert_eq!(level.to_text(), "mesh a b\nput a 1 0 0 name=door hidden\n");
}

#[test]
fn a_mesh_with_another_name_has_it_wherever_it_is() {
    let mut level = yard();
    level.meshes[1].what.name = "box".into();
    let text = level.to_text();
    assert!(text.contains("mesh box models/crate.mesh   # with a lid\n"));
    assert!(text.contains("put box -6.125 0 7.5 yaw=1200"));
}

#[test]
fn a_mesh_can_be_another_one_far_away() {
    let text = "mesh a models/a.mesh beyond 26.5 models/far.mesh  # plain\nput a 0 0 0\n";
    let mut level = Level::parse(text).expect("it is right");
    assert_eq!(level.to_text(), text);
    let far = level.meshes[0].what.far.as_mut().expect("it has one");
    assert_eq!((far.from, far.path.as_str()), (26_500, "models/far.mesh"));
    far.from = 9 * PARTS;
    let wanted = "mesh a models/a.mesh beyond 9 models/far.mesh";
    assert!(level.to_text().starts_with(wanted), "{}", level.to_text());
}

#[test]
fn a_level_that_says_nothing_is_as_dark_and_clear_as_space() {
    let level = Level::parse("").expect("nothing is wrong");
    assert_eq!(level, Level::default());
    assert_eq!((level.light(), level.fog()), (None, [MAX_SIGHT; 2]));
    assert_eq!((level.backdrop(), level.near()), ([0; 3], 40_000));
}

#[test]
fn mistakes_have_a_line() {
    for (line, part) in [
        ("push a 0 0 0", "`push` is unknown"),
        ("light 1 1 1 #ffffff", "light is written"),
        ("light 0 0 0 #ffffff #000000", "all three"),
        ("light 1 x 0 #ffffff #000000", "`x` is not a number"),
        ("light -1e30 0 0 #ffffff #000000", "from -500 to 500"),
        ("light 0 501 0 #ffffff #000000", "from -500 to 500"),
        ("fog 9 3", "smaller number first"),
        ("fog 0 257", "no distance"),
        ("near NaN", "not a number"),
        ("backdrop red", "`#rrggbb`"),
        ("near 1\nnear 2", "twice"),
        ("mesh a", "a mesh is written"),
        ("mesh a b beyond 9", "a mesh is written"),
        ("mesh a b beyond 257 c", "no distance"),
        ("mesh a-b c", "no name"),
        ("mesh a b\nmesh a c", "two meshes `a`"),
        ("put a 0 0 0", "no mesh `a` above"),
        ("mesh a b\nput a 0 0", "put somewhere"),
        ("mesh a b\nput a 0 0 501", "from -500 to 500"),
        ("mesh a b\nput a 0 0 -1e99", "from -500 to 500"),
        ("mesh a b\nput a 0 0 0 yaw=65536", "no turn"),
        ("mesh a b\nput a 0 0 0 yaw=1 yaw=2", "`yaw` is there twice"),
        ("mesh a b\nput a 0 0 0 behind=16", "0 to 15"),
        ("mesh a b\nput a 0 0 0 ghost=1", "`ghost=1` is unknown"),
        (
            "mesh a b\nput a 0 0 0 ghost ghost",
            "`ghost` is there twice",
        ),
        ("mesh a b\nput a 0 0 0 ghost hidden", "not both"),
        ("mesh a b\nput a 0 0 0 name=", "is no name"),
        (
            "mesh a b\nput a 0 0 0 name=a name=b",
            "`name` is there twice",
        ),
        ("thing a 0 0", "a thing is written"),
        ("thing 9 0 0 0", "not the name of a kind"),
        ("thing a 0 0 0 x", "expected `name=value`"),
    ] {
        let error = Level::parse(&format!("\n{line}\n")).expect_err(line);
        assert_eq!(error.line, line.lines().count() + 1, "{line}");
        assert!(error.message.contains(part), "{line}: {error}");
    }
    let many = "thing a 0 0 0\n".repeat(MAX_PLACED + 1);
    let error = Level::parse(&many).expect_err("one too many");
    assert!(error.message.contains("at most 512"), "{error}");
}
