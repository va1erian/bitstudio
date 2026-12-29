//! What a Nintendo 64 shows of the scenes that the other machines show to the pixel.
//!
//! It has a depth for each pixel, textures that do not bend, and edges that are cut in other
//! places, so single pixels tell nothing. Pictures are compared as from a few steps away:
//! by the middle colours of small squares.

const WIDTH: usize = 320;
const HEIGHT: usize = 240;
/// The side of a square.
const SIDE: usize = 8;
/// How far apart the middle colours may be: four of the 32 steps of the console.
const FAR: usize = 32;

/// What a scene writes last to find out whether its frame is full.
const LATE: &str = "\"LATE\"";

/// Checks that all but `most` of the 1200 squares are alike.
///
/// The console has room for more than the PC, so a frame that is full there shows other things.
/// Of such a scene, only that much is seen of it is checked.
pub fn looks_like(pc: &[[u8; 4]], console: &[[u8; 4]], most: usize, scene: &str) {
    if scene.contains(LATE) {
        let seen = console.iter().filter(|p| p[..3] != [0; 3]).count();
        assert!(seen > 10_000, "only {seen} pixels: {scene}");
        return;
    }
    let squares = (0..HEIGHT / SIDE).flat_map(|y| (0..WIDTH / SIDE).map(move |x| [x, y]));
    let other = |square: &[usize; 2]| {
        let [pc, console] = [pc, console].map(|picture| middle(picture, *square));
        pc.iter().zip(console).any(|(a, b)| a.abs_diff(b) > FAR)
    };
    let others: Vec<[usize; 2]> = squares.filter(other).collect();
    let (count, first) = (others.len(), others.first());
    assert!(count <= most, "{count} squares, first {first:?}: {scene}");
}

/// The middle colour of a square.
fn middle(picture: &[[u8; 4]], [x, y]: [usize; 2]) -> [usize; 3] {
    let pixels = (0..SIDE * SIDE).map(|n| {
        let [x, y] = [x * SIDE + n % SIDE, y * SIDE + n / SIDE];
        picture[y * WIDTH + x]
    });
    let sum = pixels.fold([0; 3], |sum: [usize; 3], pixel| {
        std::array::from_fn(|part| sum[part] + usize::from(pixel[part]))
    });
    sum.map(|sum| sum / (SIDE * SIDE))
}
