use super::{Figure, Held, MAX_MOVES, MAX_PARTS, MAX_POSES};
use crate::{Shapes, Turn};

const WALKER: &str = "
# Somebody who walks.
part body body.mesh 0 1 0
part arm  arm.mesh  0.5 0.5 0 on=body   # its shoulder
part hand 0 -0.5 0 on=arm

move stand
pose 60
move walk
pose 4 arm=0,90,0
pose 6 body=90,0,0,0,0.25,0 arm=off
move fall once
pose 8 body=0,-360,360
";

fn walker() -> Figure {
    Figure::parse(WALKER).unwrap()
}

#[test]
fn a_figure_is_read() {
    let walker = walker();
    let names: Vec<&str> = walker.parts.iter().map(|part| part.name.as_str()).collect();
    assert_eq!(names, ["body", "arm", "hand"]);
    assert_eq!(walker.parts[1].mesh.as_deref(), Some("arm.mesh"));
    assert_eq!(walker.parts[1].at, [128, 128, 0]);
    assert_eq!((walker.parts[1].on, walker.parts[1].line), (Some(0), 4));
    assert_eq!(
        (walker.parts[2].on, &walker.parts[2].mesh),
        (Some(1), &None)
    );
    let moves: Vec<(&str, bool, usize)> = walker
        .moves
        .iter()
        .map(|one| (one.name.as_str(), one.once, one.poses.len()))
        .collect();
    assert_eq!(
        moves,
        [("stand", false, 1), ("walk", false, 2), ("fall", true, 1)]
    );
    let turned = |turn, by| Held::Turned { turn, by };
    let walk = &walker.moves[1].poses;
    assert_eq!(walk[0].ticks, 4);
    assert_eq!(walk[0].parts, [(1, turned([0, 16384, 0], [0; 3]))]);
    let both = [(0, turned([16384, 0, 0], [0, 64, 0])), (1, Held::Off)];
    assert_eq!(walk[1].parts, both);
    // A full turn is none.
    let fall = &walker.moves[2].poses[0].parts;
    assert_eq!(fall[..], [(0, turned([0; 3], [0; 3]))]);
}

#[test]
fn mistakes_are_reported_with_their_line() {
    for (line, part) in [
        ("arm a.mesh 0 0 0", "`arm` is unknown"),
        ("part leg", "a part is written"),
        ("part leg leg.mesh 0 0", "`leg.mesh` is not a number"),
        ("part leg leg.mesh 0 0 0 0", "a part is written"),
        ("part leg leg.mesh 0 0 x", "`x` is not a number"),
        ("part leg 0 0 0 on=foot", "no part `foot` above"),
        ("part leg 0 0 0 on=leg", "no part `leg` above"),
        ("part arm 0 0 0", "two parts `arm`"),
        ("move", "a movement is written"),
        ("move run twice", "a movement is written"),
        ("move walk\npose 1", "two movements `walk`"),
        ("move run", "`run` has no pose"),
        ("moves", "written `moves models/other.figure`"),
        ("pose", "a pose is written"),
        ("pose 0", "1 to 255"),
        ("pose 256", "1 to 255"),
        ("pose 4 arm", "`arm` is unknown"),
        ("pose 4 leg=0,0,0", "no part `leg` above"),
        ("pose 4 arm=0,0,0 arm=off", "`arm` twice"),
        ("pose 4 arm=0,0", "`yaw,pitch,roll`"),
        ("pose 4 arm=0,0,0,1", "`yaw,pitch,roll`"),
        ("pose 4 arm=0,16384,0", "-360 to 360 degrees"),
        ("pose 4 arm=0,NaN,0", "`NaN`"),
        ("pose 4 arm=0,0,0,1000,0,0", "`1000`"),
    ] {
        let problem = Figure::parse(&format!("{WALKER}{line}\n")).expect_err(line);
        let first = WALKER.lines().count() + 1;
        assert_eq!(problem.line, first, "{line}: {problem}");
        assert!(problem.message.contains(part), "{line}: {problem}");
    }
    for (text, line, part) in [
        ("", 0, "at least one part"),
        ("part a 0 0 0\n", 1, "at least one movement"),
        ("part a 0 0 0\npose 4\n", 2, "write `move stand` above"),
    ] {
        let problem = Figure::parse(text).unwrap_err();
        assert_eq!(problem.line, line);
        assert!(problem.message.contains(part), "{problem}");
    }
}

#[test]
fn there_are_so_many_at_most() {
    let parts =
        |count: usize| -> String { (0..count).map(|n| format!("part p{n} 0 0 0\n")).collect() };
    let moves =
        |count: usize| -> String { (0..count).map(|n| format!("move m{n}\npose 1\n")).collect() };
    let poses = |count: usize| format!("move a\n{}", "pose 1\n".repeat(count));
    let read = |text: String| Figure::parse(&text);
    assert!(read(parts(MAX_PARTS) + "move a\npose 1").is_ok());
    assert!(read(parts(MAX_PARTS + 1)).is_err());
    assert!(read(parts(1) + &moves(MAX_MOVES)).is_ok());
    assert!(read(parts(1) + &moves(MAX_MOVES + 1)).is_err());
    assert!(read(parts(1) + &poses(MAX_POSES)).is_ok());
    assert!(read(parts(1) + &poses(MAX_POSES + 1)).is_err());
    let mut many = read(parts(1) + &moves(MAX_MOVES)).unwrap();
    let other = read(parts(1) + "move other\npose 1").unwrap();
    assert!(many.take_moves(&other).is_err());
}

#[test]
fn a_part_goes_with_what_it_is_on() {
    let walker = walker();
    let near = |found: [f64; 3], wanted: [f64; 3]| {
        let off = (0..3).map(|axis| (found[axis] - wanted[axis]).abs());
        assert!(
            off.fold(0.0, f64::max) < 0.001,
            "{found:?} is not {wanted:?}"
        );
    };
    let at = |movement: usize, pose: usize| {
        let posed = walker.posed(&walker.moves[movement].poses[pose]).unwrap();
        posed.parts.map_at()
    };
    let stand = at(0, 0);
    near(stand[1].unwrap(), [0.5, 1.5, 0.0]);
    near(stand[2].unwrap(), [0.5, 1.0, 0.0]);
    // Pitched down, what is below the shoulder goes back.
    let swung = at(1, 0);
    near(swung[1].unwrap(), [0.5, 1.5, 0.0]);
    near(swung[2].unwrap(), [0.5, 1.5, -0.5]);
    // Without the arm there is no hand either.
    let turned = at(1, 1);
    near(turned[0].unwrap(), [0.0, 1.25, 0.0]);
    assert_eq!((turned[1], turned[2]), (None, None));
}

/// The places of parts, for tests.
trait Places {
    fn map_at(&self) -> Vec<Option<[f64; 3]>>;
}

impl Places for Vec<Option<super::Stance>> {
    fn map_at(&self) -> Vec<Option<[f64; 3]>> {
        let at = |stance: &Option<super::Stance>| stance.as_ref().map(|stance| stance.at);
        self.iter().map(at).collect()
    }
}

#[test]
fn turns_add_up_from_the_top_down() {
    let text = "part a 0 0 0\npart b 0 0 1 on=a\npart c 0 0 1 on=b\nmove m\n\
                pose 1 a=90,20,0 b=0,0,30 c=10,0,0";
    let figure = Figure::parse(text).unwrap();
    let posed = figure.posed(&figure.moves[0].poses[0]).unwrap();
    let [a, b, c] = [[16384, 3641, 0], [0, 0, 5461], [1820, 0, 0]].map(Turn::new);
    let point = [0.3, -0.7, 0.2];
    let by_hand = a.of(b.of(c.of(point)));
    let rows = posed.parts[2].as_ref().unwrap().rows();
    for (axis, row) in rows.iter().enumerate() {
        let found: f64 = (0..3).map(|n| f64::from(row[n]) / 4096.0 * point[n]).sum();
        assert!((found - by_hand[axis]).abs() < 0.001, "{axis}");
    }
}

#[test]
fn a_part_too_far_away_is_reported() {
    let text = "part a 60 0 0\npart b 4 0 0 on=a\nmove m\npose 1";
    let figure = Figure::parse(text).unwrap();
    let problem = figure.posed(&figure.moves[0].poses[0]).unwrap_err();
    assert!(problem.contains("`b` is more than 63 units"), "{problem}");
}

const SQUARE: &str = "point a 0 0 0\npoint b 1 0 0\npoint c 0 1 0\nface a b c #ffffff";

fn files(path: &str) -> Result<Vec<u8>, String> {
    let text = match path {
        "body.mesh" | "arm.mesh" => SQUARE.to_owned(),
        "walker.figure" => WALKER.to_owned(),
        "other.figure" => "part arm 0 0 0\npart tail 0 0 0\nmoves walker.figure\n\
                           move walk\npose 9\nmove wave\npose 3 tail=0,0,0 arm=0,0,90\n"
            .to_owned(),
        "both.figure" => format!("{WALKER}moves other.figure\n"),
        "lender.figure" => "part arm 0 0 0\nmoves walker.figure\n".to_owned(),
        "idle.figure" => "part arm 0 0 0\n\nmoves lender.figure\n".to_owned(),
        "lost.figure" => "part a gone.mesh 0 0 0\nmove a\npose 1\n".to_owned(),
        "wrong.figure" => format!("{WALKER}moves lost.txt\n"),
        _ => return Err("no such file".to_owned()),
    };
    Ok(text.into_bytes())
}

#[test]
fn movements_of_another_file_are_for_the_parts_with_the_same_names() {
    let mut shapes = Shapes::default();
    let (figure, meshes) = shapes.load_figure(&files, "both.figure").unwrap();
    assert_eq!(meshes, [Some(0), Some(1), None]);
    // Its own walk is as it was, and those that the other one takes are not taken.
    let names: Vec<&str> = figure.moves.iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, ["stand", "walk", "fall", "wave"]);
    assert_eq!(figure.moves[1], walker().moves[1]);
    let wave = &figure.moves[3].poses[0];
    assert_eq!(wave.parts.len(), 1);
    assert_eq!(wave.parts[0].0, 1, "the arm is another part here");
    for (path, message) in [
        (
            "lost.figure",
            "`lost.figure`, line 1: cannot read `gone.mesh`",
        ),
        (
            "wrong.figure",
            "line 14: cannot read `lost.txt`: no such file",
        ),
        ("none.figure", "cannot read `none.figure`"),
        (
            "idle.figure",
            "`idle.figure`, line 3: the figure has no movement, and `lender.figure` has none",
        ),
    ] {
        let problem = shapes.load_figure(&files, path).unwrap_err();
        assert!(problem.contains(message), "{problem}");
    }
}

#[test]
fn a_still_figure_is_one_mesh() {
    let text = "point a 0 0 0\npoint b 0 1 0\npoint c 0 0 1\nface a b c";
    let mesh = crate::Mesh::parse(text).unwrap().build(&[]).unwrap();
    let text = "part a a 0 1 0\npart b b 0 1 0 on=a\npart c 0 0 0\nmove m\npose 1 b=90,0,0";
    let figure = Figure::parse(text).unwrap();
    let still = figure.still(&[Some(&mesh), Some(&mesh), None]).unwrap();
    assert_eq!(still.points.len(), 6);
    assert!(still.normals.is_empty());
    assert_eq!(still.points[5], [256, 512, 0]);
    assert_eq!(still.faces[1].corners[0].point, 3);
    assert_eq!(still.faces[1].normal, [0, 0, -4096]);
}
