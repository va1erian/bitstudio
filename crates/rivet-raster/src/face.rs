//! From a face of a mesh to what the drawing chip is given of it.

use rivet_mir::space::{DEPTH, DEPTHS, Face};

use crate::cut::{Vertex, cut};
use crate::fog::{Fog, faded};
use crate::light::Shine;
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
    /// The points of the mesh, as they are and as they are seen.
    pub points: &'a [[i16; 3]],
    pub seen: &'a [Seen],
}

/// A corner that is seen, and where on the texture it is.
struct At {
    seen: Seen,
    color: [u8; 3],
    place: [u8; 2],
}

impl Around<'_> {
    /// The parts that a face is drawn in, if it is seen, and their depth. Those in front
    /// come first. Two belong together if both are of a face with a texture in the fog.
    pub fn place(&self, face: &Face) -> Option<(usize, Vec<Vec<Placed>>)> {
        let mut seen = Vec::with_capacity(4);
        for corner in &face.corners {
            seen.push(*self.seen.get(usize::from(corner.point))?);
        }
        let any = seen.iter().fold(0, |any, seen| any | seen.odd);
        let all = seen.iter().fold(u8::MAX, |all, seen| all & seen.odd);
        if any & odd::FAR != 0 || all & (odd::NEAR | odd::AWAY) != 0 {
            return None;
        }
        let depth = mean(&seen);
        let color = |corner: usize| self.shine.color(face.normal, face.corners[corner].color);
        if any & (odd::NEAR | odd::BESIDE) != 0 {
            let vertex = |n: usize| Vertex {
                at: (self.view).place(self.points[usize::from(face.corners[n].point)]),
                color: color(n),
                place: face.corners[n].place,
            };
            let whole = (0..seen.len()).map(vertex).collect();
            let left = cut(whole, self.view.lens()).into_iter().map(|vertex| At {
                seen: self.view.see(vertex.at, self.fog),
                color: vertex.color,
                place: vertex.place,
            });
            let left: Vec<At> = left.collect();
            let fan = left
                .windows(2)
                .skip(1)
                .map(|two| [&left[0], &two[0], &two[1]]);
            let fan = fan.filter(|corners| looks_here(corners));
            let parts = fan.map(|corners| self.drawn(&corners, face.texture, any));
            return Some((depth, parts.collect()));
        }
        // The chip wants the corners of a quad in the order of a Z.
        let order: &[usize] = match seen.len() {
            4 => &[0, 1, 3, 2],
            _ => &[0, 1, 2],
        };
        let corner = |n: &usize| At {
            seen: seen[*n],
            color: color(*n),
            place: face.corners[*n].place,
        };
        let corners: Vec<At> = order.iter().map(corner).collect();
        let corners: Vec<&At> = corners.iter().collect();
        if !looks_here(&corners) {
            return None;
        }
        if any == 0 {
            let style = if face.is_plain() {
                Style::Flat
            } else {
                Style::Shaded
            };
            let corners: Vec<Corner> = corners.iter().map(|at| at.colored(at.color)).collect();
            let placed = Placed::new(&corners, style, face.texture);
            return Some((depth, vec![vec![placed]]));
        }
        Some((depth, vec![self.drawn(&corners, face.texture, any)]))
    }

    /// A part of a face about which something is odd.
    fn drawn(&self, corners: &[&At], texture: Option<u16>, any: u8) -> Vec<Placed> {
        let placed = |style, color: &dyn Fn(&At) -> [u8; 3], to: [i32; 3]| {
            let corner = |at: &&At| at.colored(faded(color(at), to, self.fog.at(at.seen.depth)));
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

/// `NCLIP` of the GTE: whether the first three corners go clockwise.
fn looks_here(corners: &[&At]) -> bool {
    let [a, b, c] = [0, 1, 2].map(|n| corners[n].seen);
    (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y) > 0
}

/// `AVSZ3` and `AVSZ4` of the GTE: which of the [`DEPTHS`] the mean of some depths is, with
/// the factor for their count rounded down to 12 bits.
fn mean(seen: &[Seen]) -> usize {
    let sum: i32 = seen.iter().map(|seen| seen.depth).sum();
    let factor = 0x1000 / (seen.len() as i32 * DEPTH);
    ((factor * sum) >> 12).clamp(0, DEPTHS as i32 - 1) as usize
}
