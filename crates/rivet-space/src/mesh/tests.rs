use rivet_mir::space::{MAX_FACES, MAX_POINTS};

use super::*;

const TILE: &str = "# A tile
texture stone gfx/stone.png   # from the first level
point a  -1 0  1
point b   1 0  1.5
point c   1 0 -1
point d  -1 0 -1

face a:0,0 b:32,0 c:32,32 d:0,32:#102030  texture=stone  #ffffff # up
face d c b  #804020
";

#[test]
fn a_mesh_is_read() {
    let mesh = Mesh::parse(TILE).expect("it is right");
    assert_eq!(mesh.textures[0].path, "gfx/stone.png");
    assert_eq!(mesh.points[1].at, [256, 0, 384]);
    let [up, down] = mesh.faces.as_slice() else {
        panic!("{:?}", mesh.faces)
    };
    assert_eq!((up.texture, up.line), (Some(0), 8));
    let places: Vec<_> = up.corners.iter().map(|c| c.place).collect();
    assert_eq!(places, [[0, 0], [32, 0], [32, 32], [0, 32]]);
    assert_eq!(up.corners[2].color, [255; 3]);
    assert_eq!(up.corners[3].color, [0x10, 0x20, 0x30]);
    assert_eq!(down.texture, None);
    let points: Vec<_> = down.corners.iter().map(|c| c.point).collect();
    assert_eq!(points, [3, 2, 1]);
    assert!(down.corners.iter().all(|c| c.color == [0x80, 0x40, 0x20]));
}

#[test]
fn mistakes_are_reported_with_their_line() {
    let points = "point a 0 0 0\npoint b 0 1 0\npoint c 1 0 0\npoint d 1 1 0\n";
    for (line, part) in [
        ("vertex a 0 0 0", "`vertex` is unknown"),
        ("point e 0 0", "`point a 1 0.5 -1`"),
        ("point e 0 0 x", "`x` is not a number"),
        ("point e 0 0 nan", "`nan` is too far"),
        ("point e 0 -129 0", "`-129` is too far"),
        ("point e:1 0 0 0", "no name"),
        ("point a 0 0 0", "two points `a`"),
        ("smooth", "`smooth 60`"),
        ("smooth 181", "0 to 180"),
        ("smooth 60 80", "`smooth 60`"),
        ("smooth 60\nsmooth 60", "two lines `smooth`"),
        ("texture x", "`texture wood gfx/wood.png`"),
        (
            "texture x a.png 32",
            "`texture water gfx/water.png 32 32 8`",
        ),
        ("texture x a.png 32 32 0", "`32 32 0` is no width"),
        ("texture x a.png 32 0 8", "`32 0 8` is no width"),
        ("texture x a.png 32 32 256", "1 to 255"),
        ("face a b", "3 or 4 corners; this has 2"),
        ("face a b c d a", "this has 5"),
        ("face a b c a", "the same point"),
        ("face a b e", "no point `e` above"),
        ("face a b c #ff", "`#rrggbb`"),
        ("face a b c #ff00ff #ff00ff", "one colour"),
        ("face a b c texture=x", "no texture `x`"),
        ("face a b c smooth=1", "`smooth=1` is unknown"),
        ("face a b c mix=most", "`half` and `add`"),
        ("face a b c mix=half mix=add", "in one way"),
        ("face a:0,0 b c", "the face has none"),
        ("face a:#+12345 b c", "`#rrggbb`"),
    ] {
        let problem = Mesh::parse(&format!("{points}{line}")).expect_err(line);
        assert_eq!(problem.line, 4 + line.lines().count(), "{line}");
        assert!(problem.message.contains(part), "{line}: {problem}");
    }
    for (corners, part) in [
        ("a:0,0 b:0,257 c:1,1", "up to 256"),
        ("a:0,0 b:0 c:1,1", "no place"),
        ("a:0,0 b:-1,0 c:1,1", "no place"),
        ("a:0,0 b c:1,1", "Write `b:0,0`"),
    ] {
        let text = format!("{points}texture t t.png\nface {corners} texture=t");
        let problem = Mesh::parse(&text).expect_err(corners);
        assert_eq!(problem.line, 6);
        assert!(problem.message.contains(part), "{corners}: {problem}");
    }
}

#[test]
fn a_texture_may_have_frames() {
    let mesh = Mesh::parse("texture a a.png\ntexture b b.png 32 16 8").expect("it is right");
    let frames = Frames {
        size: [32, 16],
        pace: 8,
    };
    let found: Vec<_> = mesh.textures.iter().map(|texture| texture.frames).collect();
    assert_eq!(found, [None, Some(frames)]);
}

#[test]
fn faces_may_be_mixed_with_what_is_behind_them() {
    let text = "point a 0 0 0\npoint b 0 1 0\npoint c 1 0 0
        face a b c mix=add\nface a b c\nface a b c #ff0000 mix=half";
    let mesh = Mesh::parse(text).expect("it is right");
    let mixes: Vec<_> = mesh.faces.iter().map(|face| face.mix).collect();
    assert_eq!(mixes, [Some(Mix::Add), None, Some(Mix::Half)]);
}

#[test]
fn no_text_brings_the_reader_down() {
    // Every beginning of a right file, and each of its bytes replaced.
    for end in 0..TILE.len() {
        let _ = Mesh::parse(&TILE[..end]);
        for other in ["", "#", ":", ",", "=", " ", "\n", "é", "9999999999"] {
            let _ = Mesh::parse(&format!("{}{other}{}", &TILE[..end], &TILE[end + 1..]));
        }
    }
}

#[test]
fn there_is_a_limit_to_points_and_faces() {
    let mut text: String = (0..MAX_POINTS)
        .map(|n| format!("point p{n} {} {} 0\n", n % 100, n / 100))
        .collect();
    let problem = Mesh::parse(&format!("{text}point last 0 0 0")).expect_err("too many");
    assert_eq!(problem.line, MAX_POINTS + 1);
    text.push_str(&"face p0 p100 p1\n".repeat(MAX_FACES));
    assert!(Mesh::parse(&text).is_ok());
    let problem = Mesh::parse(&format!("{text}face p0 p1 p2")).expect_err("too many");
    assert!(problem.message.contains("2048 faces"), "{problem}");
}
