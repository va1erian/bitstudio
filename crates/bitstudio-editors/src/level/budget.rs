//! How full the list of faces is where the camera stands, and what lamps add to that.

use std::fmt;
use std::ptr;

use rivet_assets::Life;
use rivet_mir::Target;
use rivet_mir::space::{FRAME_WORDS, Mesh, UNIT};
use rivet_raster::{Lit, Scene};
use rivet_space::Level;
use rivet_space::level::{PARTS, What};

use super::{Body, Eye, Looks, Shot, Spot, View, spot};

/// What the light of lamps takes a PlayStation, in cycles of its processor
/// (`docs/ps1-hardware.md`, "What a face costs").
struct Cost {
    /// A mesh, before its points.
    mesh: usize,
    point: usize,
}

/// One lamp takes as long as three.
const UP_TO_THREE: Cost = Cost {
    mesh: 700,
    point: 42,
};
const FOUR: Cost = Cost {
    mesh: 2000,
    point: 92,
};
/// A face in one colour, which gets one for each corner, and one that has them already: 30 to
/// 40, of which this is the most. Nobody has measured faces that are cut or in the fog, which
/// count like the others.
const PLAIN: usize = 95;
const COLORED: usize = 40;

impl Cost {
    fn of(&self, lit: Lit) -> usize {
        let light = lit.meshes * self.mesh + lit.points * self.point;
        light + lit.plain * PLAIN + lit.colored * COLORED
    }
}

/// How full the list of faces is, with the camera of a game where that of the editor is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Budget {
    /// The parts of a hundred that are taken.
    pub percent: usize,
    /// Whether some faces were left out.
    pub left_out: bool,
    /// The same if lamps reach all meshes of levels that may be seen, or `None` if there
    /// are none of them.
    pub lamps: Option<Lamps>,
}

/// What a budget becomes in the light of lamps. The editor does not know where a game has
/// them, so this is the most that they take of what levels put. What they take of other
/// meshes is only time, which is not in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lamps {
    /// The parts of a hundred of the list that are taken.
    pub percent: usize,
    /// Whether some faces were left out.
    pub left_out: bool,
    /// The cycles that up to three lamps take a PlayStation in each picture.
    pub cycles: usize,
    /// Those that four take.
    pub cycles_of_four: usize,
}

impl Budget {
    fn new(dark: &Scene, bright: &Scene) -> Budget {
        let percent = |scene: &Scene| (scene.words() * 100).div_ceil(FRAME_WORDS);
        let lit = bright.lit();
        Budget {
            percent: percent(dark),
            left_out: dark.overflowed(),
            lamps: (lit.meshes > 0).then(|| Lamps {
                percent: percent(bright),
                left_out: bright.overflowed(),
                cycles: UP_TO_THREE.of(lit),
                cycles_of_four: FOUR.of(lit),
            }),
        }
    }
}

impl fmt::Display for Budget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.left_out {
            return f.write_str("The list of faces is full: some are left out here");
        }
        write!(f, "List of faces: {}% full here", self.percent)?;
        let Some(lamps) = self.lamps else {
            return Ok(());
        };
        if lamps.left_out {
            return f.write_str(", and too full with lamps");
        }
        let [three, four] = [lamps.cycles, lamps.cycles_of_four].map(|n| n.div_ceil(1000));
        write!(f, ", {}% with lamps", lamps.percent)?;
        write!(f, " (+{three}k cycles, four: +{four}k)")
    }
}

impl Looks {
    /// Counts what a game would draw. `bodies` are those of the level, in its order.
    pub fn budget(&self, level: &Level, eye: Eye, bodies: &[Body<'_>]) -> Budget {
        Game { level, looks: self }.budget(eye, bodies)
    }
}

/// A level as a game shows it.
struct Game<'a> {
    level: &'a Level,
    looks: &'a Looks,
}

impl Game<'_> {
    fn budget(&self, eye: Eye, bodies: &[Body<'_>]) -> Budget {
        let (width, height) = Target::Ps1.screen();
        let view = View::new(eye, width.into(), height.into());
        let there = self.there(&view, bodies);
        let count = |bodies: &[Body<'_>]| {
            let (mut scene, _) = view.begin();
            let shot = Shot {
                level: self.level,
                textures: self.looks.textures(),
                closer: 1.0,
            };
            shot.fill(&mut scene, &eye, bodies.iter(), true);
            scene
        };
        let put = self.put(bodies);
        let is_lit = |body: &Body<'_>| put.iter().any(|mesh| ptr::eq(*mesh, body.mesh));
        let bright = there.iter().map(|body| Body {
            is_lit: is_lit(body),
            ..*body
        });
        Budget::new(&count(&there), &count(&bright.collect::<Vec<_>>()))
    }

    /// The bodies that a game hands to the machine.
    fn there<'b>(&self, view: &View, bodies: &[Body<'b>]) -> Vec<Body<'b>> {
        let far = f64::from(self.level.fog()[1]) / f64::from(PARTS);
        let placed = self.level.placed.iter().zip(bodies);
        let there = placed.filter(|(line, body)| {
            let is_near = |spec| self.lives_near(spec, spot(line.what.at), &view.eye);
            let is_there = match &line.what.what {
                What::Piece(_) => true,
                What::Thing(spec) => !body.is_mark && is_near(self.looks.catalog.life(spec)),
            };
            let reach = body.mesh.reach() / f64::from(UNIT) * body.scale;
            is_there && !body.is_hidden && !view.is_out(body.at, reach, far)
        });
        there.map(|(_, body)| *body).collect()
    }

    /// The meshes that any level of the program puts somewhere. Lamps light their corners also
    /// where a thing has them: `__IS_PUT` in `prelude/space/lamps.rv`.
    fn put<'b>(&'b self, bodies: &[Body<'b>]) -> Vec<&'b Mesh> {
        let mut put: Vec<&Mesh> = self.looks.put_elsewhere().collect();
        for (line, body) in self.level.placed.iter().zip(bodies) {
            let is_put = matches!(line.what.what, What::Piece(_)) && !body.is_hidden;
            if is_put && !put.iter().any(|mesh| ptr::eq(*mesh, body.mesh)) {
                put.push(body.mesh);
            }
        }
        put
    }

    /// Whether a thing is there, as `__is_near` in `prelude/space/look.rv` decides it.
    fn lives_near(&self, life: Life, at: Spot, eye: &Eye) -> bool {
        let near = f64::from(self.level.near()) / f64::from(PARTS);
        let is_near = |axis: usize| (at[axis] - eye.at[axis]).abs() < near;
        life == Life::Always || is_near(0) && is_near(2)
    }
}
