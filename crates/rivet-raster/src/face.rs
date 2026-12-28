//! From a face of a mesh to what the drawing chip is given of it.

use rivet_mir::space::{DEPTH, DEPTHS, Face};

use crate::cut::{Vertex, cut};
use crate::fog::{Fog, faded};
use crate::light::Shine;
use crate::near::{At, Piece, is_bent, looks_here, pieces};
use crate::triangle::{Corner, Style};
use crate::view::{Seen, View, odd};

/// Three or four corners on the screen, those of a quad in the order of a Z.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Placed {
    pub corners: [Corner; 4],
    pub is_quad: bool,
    pub style: Style,
    pub texture: Option<u16>,
}

impl Placed {
    fn new(corners: &[Corner], style: Style, texture: Option<u16>) -> Placed {
        let last = corners[corners.len() - 1];
        Placed {
            corners: [corners[0], corners[1], corners[2], last],
            is_quad: corners.len() == 4,
            style,
            texture,
        }
    }

    /// The words that it takes in a frame, as [`Face::words`] has them.
    pub fn words(&self) -> usize {
        let corners = if self.is_quad { 4 } else { 3 };
        let colors = match self.style {
            Style::Flat => 1,
            Style::Shaded | Style::Glowing => corners,
        };
        let places = if self.texture.is_some() { corners } else { 0 };
        1 + corners + colors + places
    }
}

/// What a mesh is drawn with.
pub(crate) struct Around<'a> {
    pub view: &'a View,
    pub fog: &'a Fog,
    pub shine: Shine,
    /// How much more light is at each point than on its faces, or nothing if there is none.
    pub lit: &'a [[i32; 3]],
    /// The points of the mesh, as they are and as they are seen.
    pub points: &'a [[i16; 3]],
    pub seen: &'a [Seen],
}

impl Around<'_> {
    /// The parts that a face is drawn in, if it is seen, with the depth of each. Those in
    /// front come first. Two belong together if both are of a face with a texture in the fog.
    pub fn place(&self, face: &Face) -> Vec<(usize, Vec<Placed>)> {
        let corner = |corner: &rivet_mir::space::Corner| {
            let point = usize::from(corner.point);
            Some(At {
                point: *self.points.get(point)?,
                seen: *self.seen.get(point)?,
                color: self.shine.color(
                    face.normal,
                    corner.color,
                    self.lit.get(point).copied().unwrap_or_default(),
                ),
                place: corner.place,
            })
        };
        let Some(whole) = face.corners.iter().map(corner).collect::<Option<Piece>>() else {
            return Vec::new();
        };
        let any = any(&whole);
        let all = whole.iter().fold(u8::MAX, |all, at| all & at.seen.odd);
        if any & odd::FAR != 0 || all & (odd::NEAR | odd::AWAY) != 0 {
            return Vec::new();
        }
        if face.texture.is_some() && is_bent(&whole) {
            let pieces = pieces(whole, self.view, self.fog);
            return pieces
                .iter()
                .flat_map(|piece| self.piece(piece, face.texture, Style::Shaded))
                .collect();
        }
        let style = if face.is_plain() && self.lit.is_empty() {
            Style::Flat
        } else {
            Style::Shaded
        };
        self.piece(&whole, face.texture, style)
    }

    /// The same for a piece that is not cut any more because of its texture. If nothing else
    /// is odd about it, it is drawn in this style. All others have a colour in each corner,
    /// as on the console, where they take as much room.
    fn piece(&self, piece: &[At], texture: Option<u16>, style: Style) -> Vec<(usize, Vec<Placed>)> {
        let any = any(piece) & !odd::CLOSE;
        let depth = mean(piece);
        if any & (odd::NEAR | odd::BESIDE) != 0 {
            let vertex = |at: &At| Vertex {
                at: self.view.place(at.point),
                color: at.color,
                place: at.place,
            };
            let left = cut(piece.iter().map(vertex).collect(), self.view);
            let left = left.into_iter().map(|vertex| At {
                point: [0; 3],
                seen: self.view.see(vertex.at, self.fog),
                color: vertex.color,
                place: vertex.place,
            });
            let left: Piece = left.collect();
            let fan = left.windows(2).skip(1).map(|two| [left[0], two[0], two[1]]);
            let fan = fan.filter(|corners| looks_here(corners, self.view));
            return fan
                .map(|corners| (depth, self.drawn(&corners, texture, any)))
                .collect();
        }
        if !looks_here(piece, self.view) {
            return Vec::new();
        }
        // The chip wants the corners of a quad in the order of a Z.
        let corners = match *piece {
            [a, b, c, d] => vec![a, b, d, c],
            _ => piece.to_vec(),
        };
        if any == 0 {
            let corners: Vec<Corner> = corners.iter().map(|at| at.colored(at.color)).collect();
            return vec![(depth, vec![Placed::new(&corners, style, texture)])];
        }
        vec![(depth, self.drawn(&corners, texture, any))]
    }

    /// A part of a face about which something is odd.
    fn drawn(&self, corners: &[At], texture: Option<u16>, any: u8) -> Vec<Placed> {
        let placed = |style, color: &dyn Fn(&At) -> [u8; 3], to: [i32; 3]| {
            let corner = |at: &At| at.colored(faded(color(at), to, self.fog.at(at.seen.depth)));
            let corners: Vec<Corner> = corners.iter().map(corner).collect();
            Placed::new(&corners, style, texture)
        };
        let own = |at: &At| at.color;
        if texture.is_none() {
            return vec![placed(Style::Shaded, &own, self.fog.color())];
        }
        // A colour only makes a texture darker, so that the light of the fog has to be
        // added to it.
        let light = placed(Style::Glowing, &|_| [0; 3], self.fog.glow());
        let dark = placed(Style::Shaded, &own, [0; 3]);
        if any & odd::FOG != 0 {
            vec![light, dark]
        } else {
            vec![dark]
        }
    }
}

impl At {
    fn colored(&self, color: [u8; 3]) -> Corner {
        Corner {
            x: self.seen.x,
            y: self.seen.y,
            color,
            place: self.place,
        }
    }
}

/// What is odd about any corner.
fn any(piece: &[At]) -> u8 {
    piece.iter().fold(0, |any, at| any | at.seen.odd)
}

/// `AVSZ3` and `AVSZ4` of the GTE: which of the [`DEPTHS`] the mean of some depths is, with
/// the factor for their count rounded down to 12 bits.
fn mean(piece: &[At]) -> usize {
    let sum: i32 = piece.iter().map(|at| at.seen.depth).sum();
    let factor = 0x1000 / (piece.len() as i32 * DEPTH);
    ((factor * sum) >> 12).clamp(0, DEPTHS as i32 - 1) as usize
}
