//! Everything the window shows: the figure, where in its movement it is, and the camera.

use std::cell::RefCell;
use std::path::PathBuf;

use rivet_mir::space::Mesh;
use rivet_space::Level;
use rivet_space::figure::Move;
use rivet_space::level::{Light, Setting};
use xui_core::message::MouseButton;

use super::watched::Watched;
use crate::figure::{Model, Orbit, Player, floor};
use crate::level::{Body, Shot, View, place};
use crate::widgets::{Pointer, Screen};

/// How far one goes around the figure when the pointer goes over the whole width.
const TURN: i32 = 0x8000;

/// The way of the light, as the camera has it: from over its left shoulder. So the side that
/// one looks at is never in the shade.
const LIGHT: [f64; 3] = [0.5, -0.8, 1.0];

pub(super) struct State {
    root: PathBuf,
    /// The path of the figure from there, with `/`.
    path: String,
    watched: Watched,
    /// The figure as it could last be read.
    pub model: Option<Model>,
    /// Why it cannot be read as it is now.
    pub problem: Option<String>,
    /// The number of the movement that is shown.
    pub movement: usize,
    /// The name of the movement that one chose and where in it one was, while the figure as
    /// it was read last has no such place.
    chosen: Option<(String, Player)>,
    pub player: Player,
    pub orbit: Orbit,
    pub screen: Screen,
    /// Whether the names of the parts are shown where they turn.
    pub names: bool,
    /// Where the pointer was last during a drag.
    grip: Option<[i32; 2]>,
    floor: Mesh,
    /// Changes when the model does.
    pub read: u64,
}

impl State {
    pub(super) fn new(root: PathBuf, path: String) -> State {
        let mut state = State {
            root,
            path,
            watched: Watched::default(),
            model: None,
            problem: None,
            movement: 0,
            chosen: None,
            player: Player::default(),
            orbit: Orbit::new(),
            screen: Screen::default(),
            names: false,
            grip: None,
            floor: floor(),
            read: 0,
        };
        state.reload();
        state
    }

    /// Reads the figure and its files again. The last one that could be read stays if this one
    /// cannot, as other programs write a file after the other.
    fn reload(&mut self) {
        let watched = RefCell::new(Watched::default());
        let files = |path: &str| watched.borrow_mut().read(&self.root, path);
        let model = Model::read(&files, &self.path);
        self.watched = watched.into_inner();
        self.read += 1;
        match model {
            Ok(model) => {
                self.problem = None;
                self.take(model);
            }
            Err(problem) => self.problem = Some(problem),
        }
    }

    /// Shows another state of the figure, in the same movement. That may be missing or too
    /// short only now, as when a file was read before it was written to its end.
    fn take(&mut self, model: Model) {
        let shown = self.movement().map(|one| (one.name.clone(), self.player));
        let chosen = self.chosen.take().or_else(|| shown.clone());
        let is_first = self.model.is_none();
        let number = |(name, _): &(String, Player)| {
            let mut moves = model.moves().iter();
            moves.position(|one| one.name == *name)
        };
        if let Some((number, (_, player))) = chosen.as_ref().and_then(|c| Some((number(c)?, c))) {
            let speed = self.player.speed;
            (self.movement, self.player) = (number, *player);
            self.player.speed = speed;
        } else if let Some(number) = shown.as_ref().and_then(number) {
            // What is shown instead goes on.
            self.movement = number;
        } else {
            self.movement = 0;
            self.player.start();
        }
        let one = &model.moves()[self.movement];
        self.player.keep_in(one);
        self.chosen = chosen.filter(|(name, player)| {
            let is_there = *name == one.name && player.at() == self.player.at();
            !is_there
        });
        self.model = Some(model);
        if is_first {
            self.show();
        }
    }

    /// Reads the files again if another program wrote one, and says whether it did.
    pub(super) fn check(&mut self) -> bool {
        let is_other = self.watched.has_changed();
        if is_other {
            self.reload();
        }
        is_other
    }

    /// The movement that is shown.
    pub(super) fn movement(&self) -> Option<&Move> {
        self.model.as_ref()?.moves().get(self.movement)
    }

    /// Lets `does` do what one asked for.
    pub(super) fn go(&mut self, does: impl FnOnce(&mut Player, &Move)) {
        self.chosen = None;
        self.play(does);
    }

    /// Lets time go by. In a movement that plays there is no place to go back to.
    pub(super) fn pass(&mut self, seconds: f64) {
        let shown = self.movement().map(|one| &one.name);
        if self.chosen.as_ref().map(|(name, _)| name) == shown {
            self.chosen = None;
        }
        self.play(|player, one| player.pass(seconds, one));
    }

    /// Lets `does` change where in the movement the figure is.
    fn play(&mut self, does: impl FnOnce(&mut Player, &Move)) {
        let model = self.model.as_ref();
        if let Some(one) = model.and_then(|model| model.moves().get(self.movement)) {
            does(&mut self.player, one);
        }
    }

    /// Plays another movement.
    pub(super) fn choose(&mut self, movement: usize) {
        let count = self.model.as_ref().map_or(0, |model| model.moves().len());
        if movement < count {
            self.movement = movement;
            self.chosen = None;
            self.player.start();
        }
    }

    /// The pose that is shown: the movement that it is of, and its number there.
    pub(super) fn pose(&self) -> Option<(usize, usize)> {
        Some((self.movement, self.player.pose(self.movement()?)))
    }

    /// Looks at all of the movement.
    pub(super) fn show(&mut self) {
        if let Some(model) = &self.model {
            let (middle, reach) = model.around(self.movement);
            self.orbit.show(middle, reach);
        }
    }

    /// Something of the canvas's pointer. Says whether the camera sees something else then.
    pub(super) fn pointer(&mut self, pointer: Pointer) -> bool {
        match pointer {
            Pointer::Down { x, y, button } if button != MouseButton::Middle => {
                self.grip = Some([x, y]);
                return false;
            }
            Pointer::Move { x, y } => {
                let Some([from, over]) = self.grip else {
                    return false;
                };
                self.grip = Some([x, y]);
                let turn = |pixels: i32| pixels * TURN / self.screen.0[0].max(1);
                self.orbit.turn(turn(x - from), turn(y - over));
            }
            Pointer::Wheel { notch, .. } => self.orbit.nearer(notch),
            Pointer::Up | Pointer::Cancel => {
                self.grip = None;
                return false;
            }
            Pointer::Down { .. } | Pointer::Leave => return false,
        }
        true
    }

    /// What the camera shows.
    pub(super) fn view(&self) -> View {
        self.screen.view(self.orbit.eye())
    }

    /// Draws the figure in the light that a new level has, but from the camera's side.
    pub(super) fn picture(&self, view: &View) -> rivet_raster::Picture {
        let mut level = Level::begun();
        if let Some(light) = level.light() {
            let way = place(view.eye.turn().of(LIGHT));
            level.set(Setting::Light(Light { way, ..light }));
        }
        let mut bodies = vec![Body::floor(&self.floor)];
        let mut textures: &[_] = &[];
        if let (Some(model), Some((movement, pose))) = (&self.model, self.pose()) {
            bodies.extend(model.bodies(movement, pose));
            textures = model.textures();
        }
        let shot = Shot {
            level: &level,
            textures,
            closer: self.orbit.closer(),
        };
        shot.draw(view, &bodies, false)
    }
}
