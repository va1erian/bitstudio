//! Cutting faces that are near into pieces, since the drawing chip spreads a texture evenly
//! over the screen: it bends on a face that goes away from the camera, and the less the
//! smaller the pieces are.
//!
//! The runtime of the PlayStation does the same with the same numbers
//! (`crates/rivet-ps1/runtime/near.s`), so that both have the same pixels.

use rivet_mir::space::BENDS;

use crate::fog::Fog;
use crate::view::{Seen, View, odd};

/// A corner of a face or of a piece of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct At {
    /// Where it is in the mesh.
    pub point: [i16; 3],
    pub seen: Seen,
    pub color: [u8; 3],
    pub place: [u8; 2],
    /// The same in parts of a texel, as [`crate::sheet::fine`] has them, for a PC.
    pub exact: [i32; 2],
}

/// Three or four corners, in the order in which they go around.
pub(crate) type Piece = Vec<At>;

/// How often it is looked at a piece of one face. Only a mesh whose turn is nonsense needs
/// more: 128 units of floor under the camera take less than a tenth.
const MOST_LOOKS: usize = 0x1_0000;

/// The pieces of a face that may be seen, in the order in which they are drawn.
pub(crate) fn pieces(face: Piece, view: &View, fog: &Fog) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut left = vec![face];
    for _ in 0..MOST_LOOKS {
        let Some(piece) = left.pop() else { break };
        if !may_be_seen(&piece, view) {
            continue;
        }
        let middle = |one: usize, other: usize| middle(&piece[one], &piece[other], view, fog);
        match halves(&piece, middle) {
            Some([first, second]) => left.extend([second, first]),
            None => pieces.push(piece),
        }
    }
    pieces
}

/// Whether a texture would bend too much on any edge.
pub(crate) fn is_bent(piece: &[At]) -> bool {
    let next = piece.iter().cycle().skip(1);
    piece.iter().zip(next).any(|(a, b)| bends(&a.seen, &b.seen))
}

/// Cuts a piece in two if a texture would bend too much on it.
///
/// Each edge decides for itself, by what is known about its ends alone. So two faces that
/// share one agree, and there is no gap between them.
fn halves(piece: &[At], middle: impl Fn(usize, usize) -> At) -> Option<[Piece; 2]> {
    let count = piece.len();
    let bends = |edge: usize| bends(&piece[edge].seen, &piece[(edge + 1) % count].seen);
    let &[a, b, c, ref rest @ ..] = piece else {
        return None;
    };
    let Some(&d) = rest.first() else {
        let edge = deepest_edge([a, b, c].map(|at| at.seen.depth));
        if !bends(edge) {
            return None;
        }
        let (next, last) = ((edge + 1) % 3, piece[(edge + 2) % 3]);
        let m = middle(edge, next);
        return Some([vec![piece[edge], m, last], vec![m, piece[next], last]]);
    };
    match [0, 1, 2, 3].map(bends) {
        [false, false, false, false] => None,
        [true, _, true, _] => {
            let (m, n) = (middle(0, 1), middle(3, 2));
            Some([vec![a, m, n, d], vec![m, b, c, n]])
        }
        [_, true, _, true] => {
            let (m, n) = (middle(0, 3), middle(1, 2));
            Some([vec![a, b, n, m], vec![m, n, c, d]])
        }
        // One edge without the one across, or two that meet.
        _ => Some([vec![a, b, d], vec![b, c, d]]),
    }
}

/// The edge of a triangle that goes farthest away, and of two the first. If any has to be
/// cut, then this one, and cutting it leaves no slivers.
fn deepest_edge([a, b, c]: [i32; 3]) -> usize {
    let [first, second, third] = [a - b, b - c, c - a].map(i32::abs);
    if third > first && third > second {
        2
    } else {
        usize::from(second > first)
    }
}

/// Whether an edge is cut. The middle of a texture on it is off by a quarter of
/// `(a - b) / (a + b)` of its length and more.
fn bends(a: &Seen, b: &Seen) -> bool {
    (a.odd | b.odd) & odd::CLOSE != 0 && (a.depth - b.depth).abs() * BENDS > a.depth + b.depth
}

/// The middle of an edge.
fn middle(a: &At, b: &At, view: &View, fog: &Fog) -> At {
    let byte = |a: u8, b: u8| ((u16::from(a) + u16::from(b)) >> 1) as u8;
    let point = [0, 1, 2].map(|n| ((i32::from(a.point[n]) + i32::from(b.point[n])) >> 1) as i16);
    let mut seen = view.see(view.place(point), fog);
    if (a.seen.odd | b.seen.odd) & !odd::CLOSE == 0 {
        // Between ordinary points is another, even if rounding says something else.
        seen.odd &= odd::CLOSE;
    }
    At {
        point,
        seen,
        color: [0, 1, 2].map(|n| byte(a.color[n], b.color[n])),
        place: [0, 1].map(|n| byte(a.place[n], b.place[n])),
        exact: [0, 1].map(|n| (a.exact[n] + b.exact[n]) >> 1),
    }
}

/// Whether nothing speaks against it that is quickly found out.
fn may_be_seen(piece: &[At], view: &View) -> bool {
    let seen = || piece.iter().map(|at| at.seen);
    let all = seen().fold(u8::MAX, |all, seen| all & seen.odd);
    let any = seen().fold(0, |any, seen| any | seen.odd);
    if all & (odd::NEAR | odd::AWAY) != 0 || view.is_beside(seen()) {
        return false;
    }
    // Where a corner is that is too near is not known well enough.
    any & (odd::NEAR | odd::BESIDE) != 0 || looks_here(piece, view)
}

/// Whether the camera is before a piece and not behind it.
pub(crate) fn looks_here(piece: &[At], view: &View) -> bool {
    view.sees_front([0, 1, piece.len() - 1].map(|n| piece[n].seen))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::fine;

    /// A camera that is one unit above the ground.
    fn view() -> View {
        let mut view = View::new([160, 120]);
        view.turn = [[4096, 0, 0], [0, -4096, 0], [0, 0, 4096]];
        view.set_place([0, 1 << 16, 0]);
        view
    }

    fn at(point: [i16; 3], place: [u8; 2]) -> At {
        let view = view();
        At {
            point,
            seen: view.see(view.place(point), &Fog::NONE),
            color: [place[0], 0, 200],
            place,
            exact: fine(place),
        }
    }

    /// A piece of ground between two depths, `half` to each side.
    fn ground(half: i16, near: i16, far: i16) -> Piece {
        vec![
            at([-half, 0, far], [0, 0]),
            at([half, 0, far], [32, 0]),
            at([half, 0, near], [32, 32]),
            at([-half, 0, near], [0, 32]),
        ]
    }

    fn cut(face: Piece) -> Vec<Piece> {
        pieces(face, &view(), &Fog::NONE)
    }

    #[test]
    fn what_is_as_deep_everywhere_stays_whole() {
        let wall = vec![
            at([-500, 700, 300], [0, 0]),
            at([500, 700, 300], [32, 0]),
            at([500, -100, 300], [32, 32]),
            at([-500, -100, 300], [0, 32]),
        ];
        assert_eq!(cut(wall.clone()), [wall]);
    }

    #[test]
    fn what_goes_away_is_cut_across_the_way() {
        let found = cut(ground(100, 512, 1536));
        let depth = |piece: &Piece| piece[0].seen.depth;
        // In the far half, 128 is not more than a sixteenth of the sum. In the near one it is.
        let far = [1536, 1408, 1280, 1152];
        let near = [1024, 960, 896, 832, 768, 704, 640, 576];
        assert_eq!(
            found.iter().map(depth).collect::<Vec<_>>(),
            [&far[..], &near[..]].concat()
        );
        assert!(found.iter().all(|piece| piece.len() == 4));
        assert_eq!(found[1][0].place, [0, 4]);
        assert_eq!(found[1][2].color, [32, 0, 200]);
    }

    #[test]
    fn far_away_nothing_is_cut() {
        let far = ground(100, 20 * 256, 60 * 256);
        assert_eq!(cut(far.clone()), [far]);
    }

    /// The corners of all pieces that lie on the line between two others.
    fn on_edge(pieces: &[Piece], along: fn(&At) -> bool) -> Vec<[i16; 3]> {
        let corners = pieces.iter().flatten().filter(|at| along(at));
        let mut points: Vec<_> = corners.map(|at| at.point).collect();
        points.sort_unstable();
        points.dedup();
        points
    }

    #[test]
    fn faces_that_share_an_edge_cut_it_in_the_same_places() {
        // The edge at `x` of 0 goes away. On its left is a square, on its right a triangle
        // with nothing else in common.
        let (near, far) = (at([0, 0, 200], [0, 0]), at([0, 0, 2500], [32, 0]));
        let left = vec![
            at([-300, 0, 2500], [0, 0]),
            far,
            near,
            at([-300, 0, 200], [0, 32]),
        ];
        let right = vec![far, at([900, 0, 1100], [9, 9]), near];
        let shared = |face: Piece| on_edge(&cut(face), |at| at.point[0] == 0);
        let [left, right] = [left, right].map(shared);
        assert!(left.len() > 5, "{left:?}");
        assert_eq!(left, right);
    }

    #[test]
    fn a_floor_under_the_camera_is_not_cut_where_it_is_not_seen() {
        let found = cut(ground(5120, -5120, 5120));
        assert!((10..200).contains(&found.len()), "{}", found.len());
        let far = ground(127 * 256, -127 * 256, 127 * 256);
        assert!(cut(far).len() < 800);
        assert!(cut(ground(100, -900, 100)).is_empty(), "behind it");
    }

    #[test]
    fn nonsense_comes_to_an_end() {
        let mut view = view();
        view.turn = [[i16::MAX; 3], [i16::MIN; 3], [i16::MAX; 3]];
        let points = [[i16::MIN; 3], [i16::MAX, 0, 9], [i16::MAX; 3]];
        let corner = |point| At {
            seen: view.see(view.place(point), &Fog::NONE),
            ..at(point, [0; 2])
        };
        let count = pieces(points.map(corner).to_vec(), &view, &Fog::NONE).len();
        assert!(count <= MOST_LOOKS);
    }
}
