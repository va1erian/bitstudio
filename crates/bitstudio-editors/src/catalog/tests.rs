use rivet_assets::Thing;
use rivet_mir::space::Mix;

use super::*;

fn catalog(source: &str) -> Catalog {
    Catalog::read(&[source.to_string()])
}

#[test]
fn kinds_and_their_looks_come_from_the_code() {
    let catalog = catalog(
        r#"let SIDE = 16; let FOE = image("gfx/foe.png", SIDE, 8 * 4);
        let CAR = image("car.png", 8, 8, 2); let CARS: [image; 2] = [FOE, CAR];
        enum Mood { Calm, Angry }
        @place(always, FOE, who * 6 + turn, -SIDE / 2, -4) fn foe(x: i16, y: i16, who: u8, turn: u8 = 1 + 1) -> Entity { none }
        @place fn bell(x: i16, y: i16) {}
        @place(again, CARS[n]) fn car(x: i16, y: i16, n: u16) {}
        fn other(x: i16) {}"#,
    );
    let names: Vec<_> = catalog.kinds().iter().map(|k| k.name.as_str()).collect();
    assert_eq!(names, ["foe", "bell", "car"]);
    let foe = catalog.kind("foe").unwrap();
    assert_eq!(foe.values[0].usual, None);
    assert_eq!(foe.values[1].usual.as_deref(), Some("1 + 1"));
    let mut thing = Thing::new("foe", 5, 5);
    assert_eq!(catalog.life(&thing.spec), Life::Always);
    assert_eq!(catalog.sprite(&thing), None, "who is not known");
    assert!(thing.spec.set_value("who", Some("Mood::Angry")));
    let wanted = Sprite {
        path: "gfx/foe.png".into(),
        size: (16, 32),
        frame: 8,
        offset: (-8, -4),
    };
    assert_eq!(catalog.sprite(&thing), Some(wanted));
    assert_eq!(catalog.sprite(&Thing::new("bell", 0, 0)), None);
    assert_eq!(catalog.sprite(&Thing::new("nobody", 0, 0)), None);
    let mut car = Thing::new("car", 0, 0);
    car.spec.set_value("n", Some("1"));
    assert_eq!(catalog.sprite(&car).unwrap().path, "car.png");
    car.spec.set_value("n", Some("2"));
    assert_eq!(catalog.sprite(&car), None);
}

/// The names of a table can be in any order, and its values are found by the enum's.
#[test]
fn a_look_can_come_from_a_table() {
    let catalog = catalog(
        r#"enum Car { Red, Blue, Green } let R = image("r.png", 8, 8); let B = image("b.png", 8, 8);
        let LOOKS: [image; Car] = [Blue: B, _: R]; let HALF: [image; Car] = [Blue: B];
        @place(LOOKS[car], 0) fn car(x: i16, y: i16, car: Car = Car::Blue) {}
        @place(HALF[Car::Red], 0) fn odd(x: i16, y: i16) {}"#,
    );
    let mut car = Thing::new("car", 0, 0);
    assert_eq!(catalog.sprite(&car).unwrap().path, "b.png");
    car.spec.set_value("car", Some("Car::Green"));
    assert_eq!(catalog.sprite(&car).unwrap().path, "r.png");
    assert_eq!(catalog.sprite(&Thing::new("odd", 0, 0)), None);
}

/// A table that the code works out is read as one that is typed, where its formula is
/// simple.
#[test]
fn a_look_can_come_from_a_computed_table() {
    let catalog = catalog(
        r#"let F = image("f.png", 8, 8); let AT: [u16; 3] = [for i in 1..=3 { i * 4 }];
        let LET: [u16; 3] = [for i in 0..3 { let a = i; a }];
        let ROUND: [u16; 1] = [for i in 0..1 { ROUND[i] }];
        @place(F, AT[n]) fn a(x: i16, y: i16, n: u8) {}
        @place(F, LET[0]) fn b(x: i16, y: i16) {}
        @place(F, ROUND[0]) fn c(x: i16, y: i16) {}"#,
    );
    let mut a = Thing::new("a", 0, 0);
    a.spec.set_value("n", Some("2"));
    assert_eq!(catalog.sprite(&a).unwrap().frame, 12);
    a.spec.set_value("n", Some("3"));
    assert_eq!(catalog.sprite(&a), None);
    assert_eq!(catalog.sprite(&Thing::new("b", 0, 0)), None);
    assert_eq!(catalog.sprite(&Thing::new("c", 0, 0)), None);
}

#[test]
fn a_circle_of_constants_needs_little_stack() {
    let circle = || {
        let catalog = catalog(
            r#"let A = -B; let B = A + 1; let F = image("f.png", 8, 8);
            @place(F, A) fn a(x: i16, y: i16) {}"#,
        );
        assert_eq!(catalog.sprite(&Thing::new("a", 0, 0)), None);
    };
    let small = std::thread::Builder::new().stack_size(256 * 1024);
    small.spawn(circle).unwrap().join().unwrap();
}

#[test]
fn hostile_code_ends() {
    let mut source = String::from("let A = B; let B = A; let C0 = 1;");
    for i in 1..60 {
        source += &format!("let C{i} = C{} + C{};", i - 1, i - 1);
    }
    source += r#"let F = image("f.png", 8, 8);
        @place(F, A) fn a(x: i16, y: i16) {} @place(F, C59) fn b(x: i16, y: i16) {}
        @place(F, 1 / 0) fn c(x: i16, y: i16) {} @place(F, -1) fn d(x: i16, y: i16) {}
        @place fn e( @place"#;
    let catalog = catalog(&source);
    for kind in ["a", "b", "c", "d"] {
        assert!(catalog.kind(kind).is_some());
        assert_eq!(catalog.sprite(&Thing::new(kind, 0, 0)), None);
    }
}

#[test]
fn things_in_space_look_like_meshes_and_boards() {
    let catalog = catalog(
        r#"let GEM = mesh("models/gem.obj"); let TREE = texture("gfx/tree.png");
        let ONE = level("one.level");
        let WISP = texture("gfx/wisp.png", 16, 8 * 2, add);
        let WEB = texture("gfx/tree.png", half); let BAD = texture("gfx/tree.png", most);
        @place(GEM, turn + 4) fn gem(at: vec, turn: u16 = 100, high: fix) {}
        @place(always, TREE, 0, high * 0.5 + 1 as fix) fn tree(at: vec, high: fix = 4.0) {}
        @place(WISP, 1 + 1) fn wisp(at: vec) {}
        @place(WISP, 0, at.y) fn odd(at: vec) {}
        @place(WEB) fn web(at: vec) {} @place(BAD) fn bad(at: vec) {}
        let BOTH: [mesh; 2] = [GEM, GEM]; @place(BOTH[n]) fn one(at: vec, n: u8) {}
        @place fn walker(at: vec) {}"#,
    );
    let gem = catalog.kind("gem").unwrap();
    assert_eq!(gem.values.len(), 2, "its place is none of them");
    let look = |text: &str| {
        let mut spec = ThingSpec::new(text.split(' ').next().unwrap());
        for (name, value) in text.split(' ').filter_map(|word| word.split_once('=')) {
            assert!(spec.set_value(name, Some(value)));
        }
        let found = catalog.look(&spec)?;
        Some((found.shape, found.number, found.high))
    };
    let mesh = Shape::Mesh("models/gem.obj".into());
    assert_eq!(look("gem"), Some((mesh.clone(), 104, 1.0)));
    assert_eq!(look("gem turn=7"), Some((mesh.clone(), 11, 1.0)));
    assert_eq!(look("one n=1"), Some((mesh, 0, 1.0)));
    let board = |path: &str, size, mix| Shape::Board {
        path: path.into(),
        size,
        mix,
    };
    let tree = board("gfx/tree.png", None, None);
    assert_eq!(look("tree"), Some((tree, 0, 3.0)));
    let web = board("gfx/tree.png", None, Some(Mix::Half));
    assert_eq!(look("web"), Some((web, 0, 1.0)));
    assert_eq!(look("tree high=5.0").unwrap().2, 3.5);
    let wisp = board("gfx/wisp.png", Some((16, 16)), Some(Mix::Add));
    assert_eq!(look("wisp"), Some((wisp, 2, 1.0)));
    for nothing in ["odd", "bad", "walker", "nobody", "tree high=3", "one n=2"] {
        assert_eq!(look(nothing), None, "{nothing}");
    }
    assert_eq!(catalog.shapes().count(), 4);
    assert_eq!(catalog.levels().collect::<Vec<_>>(), ["one.level"]);
    assert_eq!(catalog.pictures().count(), 0);
}

#[test]
fn what_the_program_would_refuse_is_told() {
    let catalog = catalog("@place fn gem(at: vec, high: fix, turn: u16 = 0) {}");
    let mut spec = ThingSpec::new("gem");
    let told = catalog.problem(&spec);
    assert_eq!(told.as_deref(), Some("`high` needs a value"));
    spec.set_value("high", Some("1.0"));
    assert_eq!(catalog.problem(&spec), None);
    spec.set_value("low", Some("1.0"));
    assert!(catalog.problem(&spec).unwrap().contains("no value `low`"));
    assert!(catalog.problem(&ThingSpec::new("x")).is_some());
}

/// 20,000 names with a value of 100,000 numbers each: nothing of it is copied for each name.
#[test]
fn a_huge_table_needs_little_memory() {
    let names: String = (0..20_000).map(|n| format!("N{n}, ")).collect();
    let list = format!("[{}]", "1, ".repeat(100_000));
    let source = format!(
        "enum Many {{ {names} }} let STAR = image(\"a.png\", 8, 8);
        let T: [i16; Many] = [_: {list}];
        @place(STAR, T[Many::N7]) fn a(x: i16, y: i16) {{}}"
    );
    let catalog = catalog(&source);
    assert_eq!(catalog.sprite(&Thing::new("a", 0, 0)), None);
}
