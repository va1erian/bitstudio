//! Moving the corners of faces over their texture.

use super::Editor;

/// A place on a texture, in its pixels.
type Pixel = [u16; 2];

/// What is held on a texture.
pub struct SheetGrip {
    /// Where the pointer took hold.
    from: [f64; 2],
    /// The corners, each a face and the place in it, and where they were.
    corners: Vec<([usize; 2], Pixel)>,
    size: Pixel,
}

impl Editor {
    /// The texture that the faces that are chosen are on, by its number; that of the first of
    /// them if they are on several.
    pub fn sheet(&self) -> Option<usize> {
        let mesh = self.mesh();
        let faces = self.chosen().faces(mesh).into_iter();
        faces.into_iter().find_map(|face| mesh.faces[face].texture)
    }

    /// The faces that are chosen and on that texture, each with where its corners are there.
    pub fn on_sheet(&self) -> Vec<(usize, Vec<Pixel>)> {
        let (mesh, sheet) = (self.mesh(), self.sheet());
        let faces = self.chosen().faces(mesh).into_iter();
        let there = faces.filter(|face| sheet.is_some() && mesh.faces[*face].texture == sheet);
        let places = |face: usize| mesh.faces[face].corners.iter().map(|c| c.place).collect();
        there.map(|face| (face, places(face))).collect()
    }

    /// Takes hold of the corner that is nearest to a pixel and no farther than `reach` from it,
    /// with those of other faces that are the same point at the same pixel; or else of the
    /// whole face there. Says whether there is something.
    pub fn hold_on_sheet(&mut self, at: [f64; 2], reach: f64) -> bool {
        self.let_go();
        self.document.end_run();
        let size = self.sheet().and_then(|sheet| *self.sizes.get(sheet)?);
        let Some(size) = size else { return false };
        let faces = self.on_sheet();
        let corners = self.corner_at(&faces, at, reach);
        let corners = corners.or_else(|| {
            let (face, places) = faces.iter().find(|(_, places)| is_in(at, places))?;
            let corners = places.iter().enumerate();
            Some(corners.map(|(n, place)| ([*face, n], *place)).collect())
        });
        let from = at;
        let grip = corners.map(|corners| SheetGrip {
            from,
            corners,
            size,
        });
        self.sheet_grip = grip;
        self.sheet_grip.is_some()
    }

    fn corner_at(
        &self,
        faces: &[(usize, Vec<Pixel>)],
        at: [f64; 2],
        reach: f64,
    ) -> Option<Vec<([usize; 2], Pixel)>> {
        let mesh = self.mesh();
        let point = |[face, corner]: [usize; 2]| mesh.faces[face].corners[corner].point;
        let all = faces.iter().flat_map(|(face, places)| {
            let places = places.iter().enumerate();
            places.map(move |(corner, place)| ([*face, corner], *place))
        });
        let far = |place: Pixel| {
            let [x, y] = place.map(f64::from);
            (x - at[0]).hypot(y - at[1])
        };
        let near = all.clone().filter(|(_, place)| far(*place) <= reach);
        let nearest = near.min_by(|(_, a), (_, b)| far(*a).total_cmp(&far(*b)));
        let (first, there) = nearest?;
        let is_same = |(corner, place): &([usize; 2], Pixel)| {
            *place == there && point(*corner) == point(first)
        };
        Some(all.filter(is_same).collect())
    }

    /// Moves what is held on the texture to where the pointer is, by whole pixels.
    pub fn drag_on_sheet(&mut self, to: [f64; 2]) {
        let Some(grip) = &self.sheet_grip else { return };
        let way = [0, 1].map(|axis| {
            let places = grip.corners.iter().map(|(_, place)| i32::from(place[axis]));
            let (low, high) = (places.clone().min(), places.max());
            let way = (to[axis] - grip.from[axis]).round() as i32;
            // All of it stays on the texture. What was beside it comes back as far as it can.
            let most = i32::from(grip.size[axis]) - high.unwrap_or(0);
            way.min(most).max(-low.unwrap_or(0))
        });
        let corners = grip.corners.clone();
        self.document.change(Some("sheet"), |draft| {
            for ([face, corner], from) in corners {
                let to = [0, 1].map(|axis| (i32::from(from[axis]) + way[axis]) as u16);
                draft.face_mut(face).corners[corner].place = to;
            }
        });
    }
}

/// Whether a pixel is within a face that has its corners at these: a line to its right goes
/// over an odd number of its edges.
fn is_in(at: [f64; 2], places: &[Pixel]) -> bool {
    let next = places.iter().cycle().skip(1);
    let crosses = places.iter().zip(next).filter(|(from, to)| {
        let ([ax, ay], [bx, by]) = (from.map(f64::from), to.map(f64::from));
        (ay > at[1]) != (by > at[1]) && at[0] < ax + (at[1] - ay) / (by - ay) * (bx - ax)
    });
    crosses.count() % 2 == 1
}
