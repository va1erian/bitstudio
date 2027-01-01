//! From a face of a mesh to what the drawing chip is given of it.

use rivet_mir::space::{DEPTH, DEPTHS, Face, Mix};

use crate::cut::{Vertex, cut};
use crate::depth::Slope;
use crate::fog::{Fog, faded};
use crate::light::Shine;
use crate::look::Look;
use crate::near::{At, Piece, is_bent, looks_here, pieces};
use crate::sheet::{self, Pin, Sheet};
use crate::triangle::{Corner, Style};
use crate::view::{Seen, View, odd};

/// Three or four corners on the screen, those of a quad in the order of a Z.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Placed {
    pub corners: [Corner; 4],
    pub is_quad: bool,
    pub style: Style,
    pub texture: Option<u16>,
    /// Which sheet of the scene says how that lies on it, if it is not spread evenly.
    pub sheet: Option<usize>,
    pub mix: Option<Mix>,
    /// Whether the face that it is of is mixed with what is behind it. The light that the fog
    /// adds to a solid one is not.
    pub is_see_through: bool,
    /// How far away it is at each pixel, of the first three corners and of the last three, if
    /// pixels have a depth.
    pub slopes: Option<[Slope; 2]>,
}

impl Placed {
    /// The same, sorted so many parts of a unit behind where it is.
    pub fn behind(self, parts: i32) -> Placed {
        let slopes = self.slopes.map(|both| both.map(|one| one.behind(parts)));
        Placed { slopes, ..self }
    }

    /// A part of a face, which may be mixed with what is behind it in another way.
    fn new(corners: &[Corner], style: Style, face: &Face, mix: Option<Mix>) -> Placed {
        let last = corners[corners.len() - 1];
        Placed {
            corners: [corners[0], corners[1], corners[2], last],
            is_quad: corners.len() == 4,
            style,
            texture: face.texture,
            sheet: None,
            mix,
            is_see_through: face.mix.is_some(),
            slopes: None,
        }
    }

    /// The words that it takes in a frame, as [`Face::words`] has them.
    pub fn words(&self) -> usize {
        let corners = if self.is_quad { 4 } else { 3 };
        let colors = match self.style {
            Style::Flat => 1,
            Style::Shaded | Style::White => corners,
        };
        let others = match self.texture {
            Some(_) => corners,
            None => usize::from(self.mix.is_some()),
        };
        1 + corners + colors + others
    }
}

/// What a mesh is drawn with.
pub(crate) struct Around<'a> {
    pub look: Look,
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
    /// How its texture lies on them is added to `sheets`.
    pub fn place(&self, face: &Face, sheets: &mut Vec<Sheet>) -> Vec<(usize, Vec<Placed>)> {
        if self.look == Look::Console || face.texture.is_none() {
            return self.parts(face, None);
        }
        let points = face.corners.iter().map(|corner| usize::from(corner.point));
        let points: Option<Vec<_>> = points.map(|n| self.points.get(n).copied()).collect();
        let Some(points) = points else {
            return Vec::new();
        };
        if sheet::is_bent(&points) {
            return self.parts(face, Some(sheets));
        }
        let mut parts = self.parts(face, None);
        if !parts.is_empty() {
            let pin = |(point, corner): (&[i16; 3], &rivet_mir::space::Corner)| Pin {
                at: self.view.place_finely(*point),
                place: sheet::fine(corner.place),
            };
            let pins: Vec<Pin> = points.iter().zip(&face.corners).map(pin).collect();
            let number = self.add_sheet(&pins, sheets);
            let layers = parts.iter_mut().flat_map(|(_, layers)| layers);
            layers.for_each(|layer| layer.sheet = number);
        }
        parts
    }

    /// Adds how a texture lies between some corners, and tells its number.
    fn add_sheet(&self, pins: &[Pin], sheets: &mut Vec<Sheet>) -> Option<usize> {
        sheets.push(Sheet::new(pins, self.view)?);
        Some(sheets.len() - 1)
    }

    /// The parts of [`Around::place`], each with a sheet of its own if there are some.
    fn parts(&self, face: &Face, mut sheets: Option<&mut Vec<Sheet>>) -> Vec<(usize, Vec<Placed>)> {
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
                exact: sheet::fine(corner.place),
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
        // The console looks for this only where something is odd. It would take longer to find
        // out about all others than to draw those of them that are not seen.
        let corners = whole.iter().map(|at| at.seen);
        let is_odd = any & !odd::CLOSE != 0;
        if is_odd && any & odd::NEAR == 0 && self.view.is_beside(corners) {
            return Vec::new();
        }
        if face.texture.is_some() && is_bent(&whole) {
            let pieces = pieces(whole, self.view, self.fog);
            return pieces
                .iter()
                .flat_map(|piece| self.piece(piece, face, Style::Shaded, sheets.as_deref_mut()))
                .collect();
        }
        let style = if face.is_plain() && self.lit.is_empty() {
            Style::Flat
        } else {
            Style::Shaded
        };
        self.piece(&whole, face, style, sheets)
    }

    /// The same for a piece that is not cut any more because of its texture. If nothing else
    /// is odd about it, it is drawn in this style. All others have a colour in each corner,
    /// as on the console, where they take as much room.
    fn piece(
        &self,
        piece: &[At],
        face: &Face,
        style: Style,
        mut sheets: Option<&mut Vec<Sheet>>,
    ) -> Vec<(usize, Vec<Placed>)> {
        let any = any(piece) & !odd::CLOSE;
        let depth = mean(piece);
        if any & (odd::NEAR | odd::BESIDE) != 0 {
            let vertex = |at: &At| Vertex {
                at: self.view.place(at.point),
                color: at.color,
                place: at.place,
                exact: at.exact,
            };
            let left = cut(piece.iter().map(vertex).collect(), self.view);
            let seen = |vertex: Vertex| At {
                point: [0; 3],
                seen: self.view.see(vertex.at, self.fog),
                color: vertex.color,
                place: vertex.place,
                exact: vertex.exact,
            };
            let fan = left.windows(2).skip(1).map(|two| [left[0], two[0], two[1]]);
            let fan = fan.map(|corners| (corners, corners.map(seen)));
            let fan = fan.filter(|(_, corners)| looks_here(corners, self.view));
            return fan
                .map(|(vertices, corners)| {
                    let mut layers = self.drawn(&corners, face, any);
                    self.slope(
                        &mut layers,
                        &vertices.map(|vertex| vertex.at.map(f64::from)),
                    );
                    if let Some(sheets) = sheets.as_deref_mut() {
                        let pins = vertices.map(|vertex| Pin {
                            at: vertex.at.map(f64::from),
                            place: vertex.exact,
                        });
                        let number = self.add_sheet(&pins, sheets);
                        layers.iter_mut().for_each(|layer| layer.sheet = number);
                    }
                    (depth, layers)
                })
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
        let mut layers = if any == 0 {
            let corners: Vec<Corner> = corners.iter().map(|at| at.colored(at.color)).collect();
            vec![Placed::new(&corners, style, face, face.mix)]
        } else {
            self.drawn(&corners, face, any)
        };
        let places = corners.iter().map(|at| self.view.place_finely(at.point));
        self.slope(&mut layers, &places.collect::<Vec<_>>());
        if let Some(sheets) = sheets {
            let pin = |at: &At| Pin {
                at: self.view.place_finely(at.point),
                place: at.exact,
            };
            let number = self.add_sheet(&piece.iter().map(pin).collect::<Vec<_>>(), sheets);
            layers.iter_mut().for_each(|layer| layer.sheet = number);
        }
        vec![(depth, layers)]
    }

    /// Says how far away layers are at each pixel, if that counts. Their corners are in the
    /// order that they are drawn in.
    fn slope(&self, layers: &mut [Placed], corners: &[[f64; 3]]) {
        if self.look == Look::Console {
            return;
        }
        let &[a, b, c, ref rest @ ..] = corners else {
            return;
        };
        let first = Slope::new([a, b, c], self.view);
        let last = rest.first().map(|d| Slope::new([b, *d, c], self.view));
        for layer in layers {
            layer.slopes = Some([first, last.unwrap_or(first)]);
        }
    }

    /// A part of a face about which something is odd.
    fn drawn(&self, corners: &[At], face: &Face, any: u8) -> Vec<Placed> {
        let placed = |style, mix, color: &dyn Fn(&At) -> [u8; 3], to: [i32; 3]| {
            let corner = |at: &At| at.colored(faded(color(at), to, self.fog.at(at.seen.depth)));
            let corners: Vec<Corner> = corners.iter().map(corner).collect();
            Placed::new(&corners, style, face, mix)
        };
        let own = |at: &At| at.color;
        let dark = || placed(Style::Shaded, face.mix, &own, [0; 3]);
        // What is only added to what is behind has nothing to add when it is gone, and the
        // light of the fog is there already.
        if face.mix == Some(Mix::Add) || face.texture.is_some() && any & odd::FOG == 0 {
            return vec![dark()];
        }
        if face.texture.is_none() {
            return vec![placed(Style::Shaded, face.mix, &own, self.fog.color())];
        }
        // A colour only makes a texture darker, so that the light of the fog has to be
        // added to it, half of it to half of a texture.
        let half = u32::from(face.mix.is_some());
        let glow = self.fog.glow().map(|part| part >> half);
        let light = placed(Style::White, Some(Mix::Add), &|_| [0; 3], glow);
        vec![light, dark()]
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

/// Which of the [`DEPTHS`] the mean of some depths is. A third is 341 of 1024, as on the
/// console: with the 12 bits that `AVSZ3` of the GTE has for its factor, triangles would be
/// 1.6% nearer than faces with four corners, and more of a model that has both in the wrong
/// order.
fn mean(piece: &[At]) -> usize {
    let sum: i32 = piece.iter().map(|at| at.seen.depth).sum();
    let mean = match piece.len() {
        3 => (sum * 341) >> 10,
        count => sum / count as i32,
    };
    (mean / DEPTH).clamp(0, DEPTHS as i32 - 1) as usize
}
