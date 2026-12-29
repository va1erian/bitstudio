//! What of a mesh is chosen: points, edges or faces.

use std::collections::{BTreeSet, HashMap, VecDeque};

use rivet_space::{Face, Mesh};

use super::{Numbers, ways};

/// The two points of an edge, the lower number first.
pub type Edge = [usize; 2];

/// What one chooses with a click.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// Points.
    Points,
    /// The edges between them.
    Edges,
    /// Whole faces.
    #[default]
    Faces,
}

impl Kind {
    /// Every kind, in toolbar order.
    pub const ALL: [Kind; 3] = [Kind::Points, Kind::Edges, Kind::Faces];

    /// The name shown on the toolbar.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Points => "Points",
            Kind::Edges => "Edges",
            Kind::Faces => "Faces",
        }
    }
}

/// One point, edge or face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum One {
    /// The point with this number.
    Point(usize),
    /// An edge.
    Edge(Edge),
    /// The face with this number.
    Face(usize),
}

/// Some of the points, edges or faces of a mesh.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chosen {
    /// Points by their numbers.
    Points(Numbers),
    /// Edges.
    Edges(BTreeSet<Edge>),
    /// Faces by their numbers.
    Faces(Numbers),
}

impl Default for Chosen {
    fn default() -> Chosen {
        Chosen::none(Kind::default())
    }
}

impl Chosen {
    /// Nothing, where a click chooses this kind.
    pub fn none(kind: Kind) -> Chosen {
        match kind {
            Kind::Points => Chosen::Points(Numbers::new()),
            Kind::Edges => Chosen::Edges(BTreeSet::new()),
            Kind::Faces => Chosen::Faces(Numbers::new()),
        }
    }

    /// All of this kind that a mesh has.
    pub fn all(kind: Kind, mesh: &Mesh) -> Chosen {
        match kind {
            Kind::Points => Chosen::Points((0..mesh.points.len()).collect()),
            Kind::Edges => Chosen::Edges(edges(mesh)),
            Kind::Faces => Chosen::Faces((0..mesh.faces.len()).collect()),
        }
    }

    /// What a click chooses.
    pub fn kind(&self) -> Kind {
        match self {
            Chosen::Points(_) => Kind::Points,
            Chosen::Edges(_) => Kind::Edges,
            Chosen::Faces(_) => Kind::Faces,
        }
    }

    /// How many there are.
    pub fn len(&self) -> usize {
        match self {
            Chosen::Points(some) | Chosen::Faces(some) => some.len(),
            Chosen::Edges(some) => some.len(),
        }
    }

    /// Whether nothing is chosen.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether this one is chosen.
    pub fn has(&self, one: One) -> bool {
        match (self, one) {
            (Chosen::Points(some), One::Point(number)) => some.contains(&number),
            (Chosen::Edges(some), One::Edge(edge)) => some.contains(&edge),
            (Chosen::Faces(some), One::Face(number)) => some.contains(&number),
            _ => false,
        }
    }

    /// Chooses one more, or no longer if it is chosen. One of another kind changes nothing.
    pub fn switch(&mut self, one: One) {
        fn turn<T: Ord>(some: &mut BTreeSet<T>, one: T) {
            if !some.remove(&one) {
                some.insert(one);
            }
        }
        match (self, one) {
            (Chosen::Points(some), One::Point(number)) => turn(some, number),
            (Chosen::Edges(some), One::Edge(edge)) => turn(some, edge),
            (Chosen::Faces(some), One::Face(number)) => turn(some, number),
            _ => {}
        }
    }

    /// Chooses these too, if they are of the same kind.
    pub fn add(&mut self, others: Chosen) {
        match (self, others) {
            (Chosen::Points(some), Chosen::Points(others))
            | (Chosen::Faces(some), Chosen::Faces(others)) => some.extend(others),
            (Chosen::Edges(some), Chosen::Edges(others)) => some.extend(others),
            _ => {}
        }
    }

    /// The same as another kind: what lies between the points that are chosen.
    pub fn turned(&self, kind: Kind, mesh: &Mesh) -> Chosen {
        if kind == self.kind() {
            return self.clone();
        }
        let points = self.points(mesh);
        let is_in = |edge: &Edge| edge.iter().all(|point| points.contains(point));
        match kind {
            Kind::Edges => match self {
                // Between points of two faces there may be one that is of neither.
                Chosen::Faces(faces) => {
                    let faces = faces.iter().flat_map(|face| ways(&mesh.faces[*face]));
                    Chosen::Edges(faces.map(edge).collect())
                }
                _ => Chosen::Edges(edges(mesh).into_iter().filter(is_in).collect()),
            },
            Kind::Faces => Chosen::Faces(self.faces(mesh)),
            Kind::Points => Chosen::Points(points),
        }
    }

    /// The points that move with what is chosen.
    pub fn points(&self, mesh: &Mesh) -> Numbers {
        match self {
            Chosen::Points(some) => some.clone(),
            Chosen::Edges(some) => some.iter().flatten().copied().collect(),
            Chosen::Faces(some) => {
                let corners = some.iter().flat_map(|face| &mesh.faces[*face].corners);
                corners.map(|corner| corner.point).collect()
            }
        }
    }

    /// The faces that are chosen with all of their corners.
    pub fn faces(&self, mesh: &Mesh) -> Numbers {
        if let Chosen::Faces(some) = self {
            return some.clone();
        }
        let points = self.points(mesh);
        let faces = mesh.faces.iter().enumerate();
        let is_in = |corner: &rivet_space::Corner| points.contains(&corner.point);
        faces
            .filter(|(_, face)| face.corners.iter().all(is_in))
            .map(|(number, _)| number)
            .collect()
    }

    /// The corners that are chosen: those of the faces, or at the points or edges.
    /// Each is a face and the place of the corner in it.
    pub fn corners(&self, mesh: &Mesh) -> Vec<[usize; 2]> {
        let mut corners = Vec::new();
        for (number, face) in mesh.faces.iter().enumerate() {
            let points: Numbers = match self {
                Chosen::Points(some) => some.clone(),
                Chosen::Faces(some) if !some.contains(&number) => continue,
                Chosen::Faces(_) => face.corners.iter().map(|corner| corner.point).collect(),
                Chosen::Edges(some) => {
                    let edges = ways(face).map(edge).filter(|edge| some.contains(edge));
                    edges.flatten().collect()
                }
            };
            let places = (0..face.corners.len()).map(|corner| [number, corner]);
            corners.extend(places.filter(|[_, at]| points.contains(&face.corners[*at].point)));
        }
        corners
    }

    /// The same of another mesh, `to`, by the names of the points, as far as that has it.
    pub fn followed(&self, from: &Mesh, to: &Mesh) -> Chosen {
        let names = to.points.iter().map(|point| point.name.as_str());
        let numbers: HashMap<&str, usize> = names.zip(0..).collect();
        let point = |point: &usize| {
            let name = from.points[*point].name.as_str();
            numbers.get(name).copied()
        };
        match self {
            Chosen::Points(some) => Chosen::Points(some.iter().filter_map(point).collect()),
            Chosen::Edges(some) => {
                let there = edges(to);
                let some = some
                    .iter()
                    .filter_map(|[a, b]| Some(edge([point(a)?, point(b)?])));
                Chosen::Edges(some.filter(|edge| there.contains(edge)).collect())
            }
            Chosen::Faces(some) => {
                // Several may have the same corners. They follow each other in both.
                let mut there: HashMap<Vec<usize>, VecDeque<usize>> = HashMap::new();
                for (number, face) in to.faces.iter().enumerate() {
                    let corners = face.corners.iter().map(|corner| corner.point);
                    there
                        .entry(corners.collect())
                        .or_default()
                        .push_back(number);
                }
                let mut own = Numbers::new();
                for (number, face) in from.faces.iter().enumerate() {
                    let corners = face.corners.iter().map(|corner| point(&corner.point));
                    let corners = corners.collect::<Option<Vec<usize>>>();
                    let same = corners.and_then(|corners| there.get_mut(&corners)?.pop_front());
                    own.extend(same.filter(|_| some.contains(&number)));
                }
                Chosen::Faces(own)
            }
        }
    }
}

/// The edge between two points.
pub fn edge([a, b]: [usize; 2]) -> Edge {
    [a.min(b), a.max(b)]
}

/// The edge from a corner of a face to the next.
pub fn edge_after(face: &Face, corner: usize) -> Edge {
    let point = |corner: usize| face.corners[corner % face.corners.len()].point;
    edge([point(corner), point(corner + 1)])
}

/// All edges of a mesh.
pub fn edges(mesh: &Mesh) -> BTreeSet<Edge> {
    mesh.faces.iter().flat_map(ways).map(edge).collect()
}
