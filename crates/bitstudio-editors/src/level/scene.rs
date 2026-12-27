//! What a level looks like, drawn as the machines draw it, and how full their list is then.

use rivet_assets::Life;
use rivet_mir::Target;
use rivet_mir::space::{FRAME_WORDS, Mesh, UNIT};
use rivet_raster::{Picture, Scene};
use rivet_space::level::{Level, PARTS, What};
use rivet_space::{Turn, level::MAX_SIGHT};

use super::ray::Ray;
use super::{Eye, Looks, Spot, View, difference, dot, spot, sum, times};

/// The colours for a board, on which light leaves the picture as it is.
const DARK: [u8; 3] = [0; 3];
const WHITE: [u8; 3] = [255; 3];
/// 1 in the numbers of a turn and of the light.
const ONE: f64 = 4096.0;

/// Something that stands in the level.
#[derive(Clone, Copy, Debug)]
pub struct Body<'a> {
    pub(super) mesh: &'a Mesh,
    /// Where it is.
    pub at: Spot,
    pub(super) turn: Turn,
    /// How large it is, 1 being the mesh as it is.
    pub(super) scale: f64,
    pub(super) tint: [u8; 3],
    /// How many parts farther away it counts as.
    pub(super) behind: i32,
    pub(super) is_board: bool,
    /// Whether it only stands for something without a look.
    pub is_mark: bool,
    /// Whether things can be put on it.
    pub(super) is_ground: bool,
    /// Whether the game does not show it.
    pub is_hidden: bool,
}

impl<'a> Body<'a> {
    pub(super) fn of(mesh: &'a Mesh) -> Body<'a> {
        Body {
            mesh,
            at: [0.0; 3],
            turn: Turn::new([0; 3]),
            scale: 1.0,
            tint: WHITE,
            behind: 0,
            is_board: false,
            is_mark: false,
            is_ground: false,
            is_hidden: false,
        }
    }

    /// Where a place of the mesh is in the level.
    fn place(&self, point: Spot) -> Spot {
        sum(self.at, times(self.turn.of(point), self.scale))
    }

    /// How far along a ray it is.
    pub fn meets(&self, ray: &Ray) -> Option<f64> {
        let back = |way: Spot| times(self.turn.back(way), 1.0 / self.scale);
        let own = Ray {
            from: back(difference(ray.from, self.at)),
            way: back(ray.way),
        };
        own.meets(self.mesh)
    }

    /// The edges of the box around it, which is turned as it is.
    pub fn edges(&self) -> [[Spot; 2]; 12] {
        let (low, high) = self.bounds();
        let corner = |number: usize| {
            let part = |axis: usize| [low, high][number >> axis & 1][axis];
            self.place([0, 1, 2].map(part))
        };
        std::array::from_fn(|edge| {
            // Four along each axis, which are numbered by the other two.
            let (axis, number) = (edge / 4, edge % 4);
            let below = number & ((1 << axis) - 1);
            let begin = below | (number >> axis) << (axis + 1);
            [corner(begin), corner(begin | 1 << axis)]
        })
    }

    /// The middle of that box, and how far it reaches from there.
    pub fn middle(&self) -> (Spot, f64) {
        let (low, high) = self.bounds();
        let half = times(difference(high, low), 0.5);
        let reach = dot(half, half).sqrt() * self.scale;
        (self.place(sum(low, half)), reach)
    }

    fn bounds(&self) -> (Spot, Spot) {
        let part = |axis: usize| {
            let parts = self.mesh.points.iter().map(move |point| point[axis]);
            let ends = [parts.clone().min(), parts.max()];
            ends.map(|end| f64::from(end.unwrap_or_default()) / f64::from(UNIT))
        };
        let ends = [part(0), part(1), part(2)];
        (ends.map(|[low, _]| low), ends.map(|[_, high]| high))
    }
}

/// How full the list of faces is, with the camera of a game where that of the editor is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// The parts of a hundred that are taken.
    pub percent: usize,
    /// Whether some faces were left out.
    pub left_out: bool,
}

/// A level and all that it is drawn with.
#[derive(Clone, Copy)]
pub struct Shot<'a> {
    /// The level.
    pub level: &'a Level,
    /// The meshes and pictures.
    pub looks: &'a Looks,
}

impl Shot<'_> {
    /// Draws `bodies` on a picture for `view`. Without `fog`, one sees all that the camera
    /// could.
    pub fn draw(&self, view: &View, bodies: &[Body<'_>], fog: bool) -> Picture {
        let (mut scene, mut picture) = view.begin();
        self.fill(&mut scene, &view.eye, bodies.iter(), fog);
        scene.draw(self.looks.textures(), &mut picture);
        picture
    }

    /// Counts what a game would draw. `bodies` are those of the level, in its order.
    pub fn budget(&self, eye: Eye, bodies: &[Body<'_>]) -> Budget {
        let (width, height) = Target::Ps1.screen();
        let (mut scene, _) = View::new(eye, width.into(), height.into()).begin();
        let placed = self.level.placed.iter().zip(bodies);
        let there = placed.filter(|(line, body)| {
            let is_near = |spec| self.lives_near(spec, spot(line.what.at), &eye);
            match &line.what.what {
                What::Piece(_) => true,
                What::Thing(spec) => !body.is_mark && is_near(self.looks.catalog.life(spec)),
            }
        });
        self.fill(&mut scene, &eye, there.map(|(_, body)| body), true);
        Budget {
            percent: (scene.words() * 100).div_ceil(FRAME_WORDS),
            left_out: scene.overflowed(),
        }
    }

    /// Whether a thing is there, as `__is_near` in `prelude/space/look.rv` decides it.
    fn lives_near(&self, life: Life, at: Spot, eye: &Eye) -> bool {
        let near = f64::from(self.level.near()) / f64::from(PARTS);
        let is_near = |axis: usize| (at[axis] - eye.at[axis]).abs() < near;
        life == Life::Always || is_near(0) && is_near(2)
    }

    fn fill<'b>(
        &self,
        scene: &mut Scene,
        eye: &Eye,
        bodies: impl Iterator<Item = &'b Body<'b>>,
        fog: bool,
    ) {
        let color = |color| Target::Ps1.color(color);
        scene.backdrop(color(self.level.backdrop()));
        let [from, to] = if fog {
            self.level.fog()
        } else {
            [MAX_SIGHT; 2]
        };
        scene.fog(away(from), away(to));
        let light = self.level.light();
        let from = light.map_or([0; 3], |light| from_light(eye, spot(light.way)));
        let colors = light.map_or([DARK, WHITE], |light| [light.color, light.shade]);
        for body in bodies.filter(|body| !body.is_hidden) {
            let (from, [light, shade]) = match body.is_board {
                true => ([0; 3], [DARK, WHITE]),
                false => (from, colors),
            };
            scene.light(from, color(light), color(shade));
            let at = eye.seen(body.at);
            scene.transform(rows(eye, body), at.map(|part| (part * 65536.0) as i32));
            let behind = body.behind * 4 / PARTS;
            scene.mesh(body.mesh, color(body.tint), behind as u16, false);
        }
    }
}

/// What each axis of a mesh adds to where the camera has a point, row by row.
fn rows(eye: &Eye, body: &Body<'_>) -> [[i16; 3]; 3] {
    let columns = [0, 1, 2].map(|axis| {
        let mut along = [0.0; 3];
        along[axis] = body.scale;
        let [x, y, z] = eye.turn().back(body.turn.of(along));
        [x, -y, z]
    });
    [0, 1, 2].map(|row| columns.map(|column| (column[row] * ONE).round() as i16))
}

/// Where light comes from that goes along `way`, as the camera has it.
fn from_light(eye: &Eye, way: Spot) -> [i16; 3] {
    let long = dot(way, way).sqrt();
    if long == 0.0 {
        return [0; 3];
    }
    let [x, y, z] = eye.turn().back(times(way, -ONE / long));
    [x, -y, z].map(|part| part.round() as i16)
}

/// A distance as `__away` in `prelude/space/meshes.rv` has it.
fn away(parts: i32) -> u16 {
    let steps = i64::from(parts.max(0)) * 64 / i64::from(PARTS);
    (steps.min(0x3FFF) * 4) as u16
}
