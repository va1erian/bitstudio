//! The things of a map file.

use rivet_assets::{Life, MAX_THINGS, Map, Thing};

const LEVEL: &str = "map 4 2
# tiles gfx/land.png
# block 64
# snap 16
1 . . .
. . . 2
margin 48
# The first of them.
thing drone 100 40 reach=24 dir=Dir::Up
thing sign 8 8 always what=\"Go # on\"  # read it

thing robot 0 127 to=warp(Area::Lake,  2, \"a ) b\") wide=2
# The end.
";

#[test]
fn a_level_is_written_as_it_was_read() {
    let (map, lines) = Map::parse_with_lines(LEVEL).unwrap();
    assert_eq!(lines, [9, 10, 12]);
    assert_eq!((map.block, map.snap, map.margin), (64, 16, 48));
    let [drone, sign, robot] = map.things.as_slice() else {
        panic!("{:?}", map.things);
    };
    assert_eq!((drone.x, drone.y, drone.spec.life), (100, 40, None));
    assert_eq!(drone.spec.value("dir"), Some("Dir::Up"));
    assert_eq!(sign.spec.life, Some(Life::Always));
    assert_eq!(sign.spec.value("what"), Some("\"Go # on\""));
    let to = "warp(Area::Lake,  2, \"a ) b\")";
    assert_eq!(robot.spec.value("to"), Some(to));
    assert_eq!(robot.spec.value("wide"), Some("2"));
    // Its comment is about this one alone.
    assert_ne!(sign.copy(), *sign);
    assert_eq!(sign.copy().to_string(), sign.to_string());
    assert_eq!(map.to_text(), LEVEL);
}

/// The map that `tools/test_maps.py` paints again has to be one the editor saves.
#[test]
fn the_map_the_art_tools_are_tested_with_is_as_saved() {
    let text = include_str!("../../../tools/fixtures/edited.map");
    let map = Map::parse(text).unwrap();
    assert_eq!((map.snap, map.margin, map.things.len()), (16, 48, 2));
    assert_eq!(map.to_text(), text);
}

#[test]
fn what_a_line_cannot_hold_is_refused() {
    let mut thing = Thing::new("door", -5, 20000);
    assert_eq!((thing.x, thing.y), (0, 16384));
    assert!(thing.spec.set_value("to", Some(" Area::Cave ")));
    assert!(thing.spec.set_value("says", Some("\"a b\"")));
    for value in [
        "a b", "\"open", "1 # 2", "#", "a\nb", "go(", "go)", "go (1)",
    ] {
        assert!(!thing.spec.set_value("to", Some(value)), "{value:?}");
    }
    assert!(thing.spec.set_value("by", Some("go(1,  (2), \")\")")));
    assert_eq!(thing.spec.value("by"), Some("go(1,  (2), \")\")"));
    assert!(thing.spec.set_value("by", None));
    assert_eq!(
        thing.to_string(),
        "thing door 0 16384 to=Area::Cave says=\"a b\""
    );
    assert!(thing.spec.set_value("to", None));
    assert_eq!(thing.spec.value("to"), None);
}

#[test]
fn mistakes_have_a_line() {
    for (line, part) in [
        ("thing", "expected `thing KIND X Y`"),
        ("thing drone 1", "expected `thing KIND X Y`"),
        ("thing 9 1 1", "not the name of a kind"),
        ("thing drone -1 0", "0 to 16384"),
        ("thing drone 0 99999", "0 to 16384"),
        ("thing drone 0 0 reach", "expected `name=value`"),
        ("thing drone 0 0 reach=", "expected `name=value`"),
        ("thing drone 0 0 a=\"b", "`a`: a `\"`, `(` or `)`"),
        ("thing drone 0 0 to=go(1, 2 a=1", "`to`: a `\"`, `(` or `)`"),
        ("thing drone 0 0 to=go(1))", "`to`: a `\"`, `(` or `)`"),
        ("thing drone 0 0 to=go (1)", "expected `name=value`"),
        ("thing drone 0 0 a=1 a=2", "there twice"),
        ("margin 257", "0 to 256"),
        ("margin 1\nmargin 1", "there twice"),
        ("1", "more than the 1 rows"),
    ] {
        let error = Map::parse(&format!("map 1 1\n.\n{line}\n")).unwrap_err();
        let error = error.to_string();
        assert!(error.starts_with("line "), "{error}");
        assert!(error.contains(part), "{line:?}: {error}");
    }
    let many = "thing a 0 0\n".repeat(MAX_THINGS + 1);
    let error = Map::parse(&format!("map 1 1\n.\n{many}")).unwrap_err();
    assert!(error.to_string().contains("at most 512"), "{error}");
}

#[test]
fn a_smaller_map_loses_what_is_beyond_it() {
    let map = Map::parse("map 3 3\n. . .\n. . .\n. . 7\nmargin 9\nthing a 15 15\nthing b 16 0\n");
    let small = map.unwrap().resized(2, 2);
    assert_eq!(small.margin, 9);
    assert_eq!(small.things, [Thing::new("a", 15, 15)]);
}

#[test]
fn the_widest_map_of_the_largest_blocks_keeps_its_things() {
    let map = Map::parse("map 3 1\n# block 64\n. . .\nthing a 150 15\n").unwrap();
    let wide = map.resized(1024, 256);
    assert_eq!((wide.width, wide.height), (1024, 256));
    assert_eq!(wide.things, [Thing::new("a", 150, 15)]);
}
