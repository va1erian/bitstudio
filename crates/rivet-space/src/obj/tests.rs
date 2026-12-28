use rivet_mir::space::Mix;

use super::*;

/// The front of a box, as Blender writes it.
const SQUARE: &str = "\
# Blender 4.2.0
mtllib box.mtl
o Cube
v -1.000000 1.000000 1.000000
v -1.000000 -1.000000 1.000000
v 1.000000 -1.000000 1.000000
v 1.000000 1.000000 1.000000
vn -0.0000 -0.0000 1.0000
vt 0.000000 1.000000
vt 0.000000 0.500000
vt 0.500000 0.500000
vt 0.500000 1.000000
s 0
usemtl Old wood
f 1/1/1 2/2/1 3/3/1 4/4/1
";

fn wood() -> Vec<Material> {
    let source = "# MTL\nnewmtl Old wood\nNs 250\nKd 0.8 0.8 0.8\nd 1.0\nmap_Kd gfx\\wood.png\n";
    Material::parse_all(source).expect("it is right")
}

fn read(source: &str) -> Result<Mesh, Error> {
    let size = |path: &str| match path {
        "gfx/wood.png" => Ok([64, 32]),
        _ => Err(format!("no `{path}`")),
    };
    Obj::parse(source)?.mesh(&wood(), size)
}

fn message(source: &str) -> (usize, String) {
    let problem = read(source).expect_err("something is wrong");
    (problem.line, problem.message)
}

#[test]
fn a_square_of_another_program_is_read() {
    let mesh = read(SQUARE).expect("it is right");
    let points: Vec<_> = mesh.points.iter().map(|point| point.at).collect();
    let expected = [
        [-256, 256, -256],
        [256, 256, -256],
        [256, -256, -256],
        [-256, -256, -256],
    ];
    assert_eq!(points, expected);
    assert_eq!(mesh.textures.len(), 1);
    assert_eq!(mesh.textures[0].path, "gfx/wood.png");
    let [face] = mesh.faces.as_slice() else {
        panic!("one face")
    };
    assert_eq!((face.texture, face.line), (Some(0), 15));
    let places: Vec<_> = face.corners.iter().map(|corner| corner.place).collect();
    assert_eq!(places, [[0, 0], [32, 0], [32, 16], [0, 16]]);
    assert!(
        face.corners
            .iter()
            .all(|corner| corner.color == WHITE_CORNER)
    );
    // It looks to the viewer in both.
    assert_eq!(mesh.normal(&face.corners), Some([0, 0, -4096]));
}

const WHITE_CORNER: [u8; 3] = [255; 3];

#[test]
fn faces_have_the_colour_of_a_point_or_of_the_material() {
    let source = "v 0 0 0 1 0 0\nv 1 0 0 0 1 0.5\nv 0 1 0\nmtllib a\nusemtl red\nf 1 2 3\n";
    let red = Material::parse_all("newmtl red\nKd 1 0 0.2\n").expect("it is right");
    let obj = Obj::parse(source).expect("it is right");
    let no_texture = |_: &str| -> Read<[u16; 2]> { panic!("there is none") };
    let mesh = obj.mesh(&red, no_texture).expect("it is right");
    let colors: Vec<_> = mesh.faces[0].corners.iter().map(|c| c.color).collect();
    assert_eq!(colors, [[255, 0, 0], [255, 0, 51], [0, 255, 128]]);
    // Without a library, nobody knows what `red` is.
    let source = source.replace("mtllib a\n", "");
    let obj = Obj::parse(&source).expect("it is right");
    let mesh = obj.mesh(&[], no_texture).expect("it is right");
    assert_eq!(mesh.faces[0].corners[1].color, WHITE_CORNER);
}

#[test]
fn large_faces_are_cut_and_points_become_one() {
    // Six corners around, of which the last is nearly the first; and one with no area.
    let source = "v 0 0 0\nv 2 0 0\nv 3 1 0\nv 2 2 0\nv 0 2 0\nv -1 1 0\nv 0.0001 0 0
f 1 2 3 4 5 6\nf -7 -6 -5 -4 -3 -2 -1\nf 1 2 7\nf 1 2 1\n";
    let mesh = read(source).expect("it is right");
    assert_eq!(mesh.points.len(), 6);
    let faces = mesh.faces.iter().map(|face| {
        let points = face.corners.iter().map(|corner| corner.point);
        points.collect::<Vec<_>>()
    });
    let six = [vec![0, 1, 2, 3], vec![0, 3, 4, 5]];
    assert_eq!(faces.collect::<Vec<_>>(), [six.clone(), six].concat());
}

#[test]
fn any_repeat_of_a_texture_will_do_but_only_one() {
    let moved = SQUARE
        .replace("vt 0.000000 1.0", "vt 7.000000 -2.0")
        .replace("vt 0.000000 0.5", "vt 7.000000 -2.5")
        .replace("vt 0.500000 0.5", "vt 7.500000 -2.5")
        .replace("vt 0.500000 1.0", "vt 7.500000 -2.0");
    let places = |source: &str| {
        let mesh = read(source).expect("it is right");
        let corners = mesh.faces[0].corners.iter();
        corners.map(|corner| corner.place).collect::<Vec<_>>()
    };
    assert_eq!(places(&moved), places(SQUARE));
    let expected = "the texture repeats on the face; cut the face there";
    let twice = SQUARE.replace("vt 0.500000", "vt 2.000000");
    assert_eq!(message(&twice), (15, expected.into()));
    let over_an_edge = SQUARE.replace("vt 0.000000", "vt -0.200000");
    assert_eq!(message(&over_an_edge), (15, expected.into()));
}

#[test]
fn normals_that_differ_make_light_smooth() {
    let ways = |normals: [&str; 3], corners: &str| {
        let [a, b, c] = normals;
        let points = "v 0 0 0\nv 1 0 0\nv 0 1 0";
        let mesh = read(&format!("{points}\nvn {a}\nvn {b}\nvn {c}\nf {corners}\n"));
        let built = mesh.expect("it is right").build(&[]).expect("it is right");
        (built.faces[0].normal, built.normals)
    };
    let (up, side, near) = ("0 2 0", "1 0 0", "0 0 1");
    // `z` is the other way around, and so are the corners behind the first.
    let expected = vec![[0, 4096, 0], [0, 0, -4096], [4096, 0, 0]];
    assert_eq!(ways([up, side, near], "1//1 2//2 3//3"), ([0; 3], expected));
    // One way for all, one that is nowhere, and none.
    for corners in ["1//1 2//1 3//1", "1//1 2//2 3//3", "1 2 3"] {
        let flat = ways([up, side, "0 0 0"], corners);
        assert_eq!(flat, ([0, 0, -4096], vec![]), "{corners}");
    }
}

#[test]
fn mistakes_have_a_line() {
    for (source, line, expected) in [
        ("v 1 2", 1, "a point is written `v 1 0.5 -1`"),
        ("\nv 1 2 x", 2, "`x` is not a number"),
        ("vn 0 1", 1, "a normal is written `vn 0 1 0`"),
        ("v 0 0 0\nf 1//1 1 1", 2, "there is no normal 1 above"),
        (
            "v 1 2 300",
            1,
            "`300` is too far; a mesh goes from -127 to 127",
        ),
        (
            "v 1 2 nan",
            1,
            "`nan` is too far; a mesh goes from -127 to 127",
        ),
        ("v 1 2 3 1 2 0", 1, "`2` is no part of a colour, 0 to 1"),
        ("vt 1", 1, "`` is no place on a texture, as `0.5` is"),
        ("vt inf 1", 1, "`inf` is no place on a texture, as `0.5` is"),
        ("v 0 0 0\nf 1 2 3", 2, "there is no point 2 above"),
        ("v 0 0 0\nf 1 -2 3", 2, "there is no point -2 above"),
        ("v 0 0 0\nf 0 0 0", 2, "there is no point 0 above"),
        ("v 0 0 0\nf 1/1 1 1", 2, "there is no place 1 above"),
        ("v 0 0 0\nf 1 a 1", 2, "`a` is not the number of a point"),
        (
            "v 0 0 0\nf 1 1",
            2,
            "a face has at least 3 corners; this has 2",
        ),
        (
            "f -9223372036854775808 1 1",
            1,
            "there is no point -9223372036854775808 above",
        ),
    ] {
        assert_eq!(message(source), (line, expected.into()), "{source}");
    }
    let unknown = SQUARE.replace("usemtl Old wood", "usemtl new");
    assert_eq!(message(&unknown), (15, "there is no material `new`".into()));
    let bare = SQUARE.replace("f 1/1/1", "f 1");
    let expected = "a corner of the face has no place on the texture";
    assert_eq!(message(&bare), (15, expected.into()));
    let problem = Material::parse_all("newmtl a\nKd 1 1").expect_err("one is missing");
    assert_eq!(
        problem.to_string(),
        "line 2: a colour is written `Kd 1 0.5 0`"
    );
}

#[test]
fn there_is_a_limit_to_everything() {
    let points: String = (0..1026)
        .map(|n| format!("v {} {} 0\n", n % 40, n / 40))
        .collect();
    let all: String = (0..342)
        .map(|n| format!("f {} {} {}\n", n * 3 + 1, n * 3 + 2, n * 3 + 3))
        .collect();
    // Those of a row have no area, and those that are not in one are too many.
    let problem = message(&format!("{points}{all}"));
    assert_eq!(problem.1, "a mesh has at most 1024 points");
    let many = "v 0 0 0\nv 1 0 0\nv 0 1 0\n".to_owned() + &"f 1 2 3\n".repeat(2049);
    let expected = "a mesh has at most 2048 faces";
    assert_eq!(message(&many), (2052, expected.into()));
}

#[test]
fn what_is_not_solid_is_half_seen_through() {
    let source = "newmtl a\nd 1\nnewmtl b\nd 0.3\nnewmtl c\nTr 0\nnewmtl d\nTr 0.5
        newmtl e\nd -halo 0.9\nnewmtl f";
    let materials = Material::parse_all(source).expect("it is right");
    let mixes: Vec<_> = materials.iter().map(|m| m.mix.is_some()).collect();
    assert_eq!(mixes, [false, true, false, true, true, false]);
    let source = "mtllib a\nusemtl b\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\nusemtl a\nf 1 2 3";
    let obj = Obj::parse(source).expect("it is right");
    let mesh = obj.mesh(&materials, |_| unreachable!()).expect("it fits");
    let mixes: Vec<_> = mesh.faces.iter().map(|face| face.mix).collect();
    assert_eq!(mixes, [Some(Mix::Half), None]);
    let problem = Material::parse_all("newmtl a\nd much").expect_err("no number");
    assert_eq!(problem.message, "`much` is no number from 0 to 1");
}

#[test]
fn a_picture_may_have_options_before_it() {
    let source = "newmtl a\nmap_Kd -s 1 1 1 a.png\nnewmtl b\nmap_Kd my pictures/b.png\n";
    let materials = Material::parse_all(source).expect("it is right");
    let paths: Vec<_> = materials.iter().map(|m| m.texture.as_deref()).collect();
    assert_eq!(paths, [Some("a.png"), Some("my pictures/b.png")]);
}
