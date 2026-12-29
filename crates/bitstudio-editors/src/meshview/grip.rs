//! What the pointer does on the mesh.

use xui_core::message::{Modifiers, MouseButton};

use super::state::State;
use crate::mesh::{Chosen, One};
use crate::widgets::Pointer;

/// How far the pointer may move in a click, in pixels.
const STILL: i32 = 3;

/// How far one goes around the mesh when the pointer goes over the whole width.
const TURN: i32 = 0x8000;

/// How far from a point or an edge one can click to choose it, in pixels.
const REACH: f64 = 9.0;

/// A button that is down.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grip {
    does: Does,
    from: [i32; 2],
    last: [i32; 2],
    /// Whether it went farther than in a click.
    moved: bool,
}

/// What dragging does.
#[derive(Clone, Copy, Debug)]
enum Does {
    /// Moves what is chosen. A click chooses only `one`.
    Move { one: One, at: [f64; 3] },
    /// Chooses what is in a box, with `more` beside what is chosen already.
    Box { more: bool },
    /// Goes around the mesh.
    Turn,
    /// Moves the camera to the side.
    Pan,
    /// Nothing more.
    Rest,
}

impl State {
    /// Something of the canvas's pointer.
    pub(super) fn pointer(&mut self, pointer: Pointer) {
        match pointer {
            Pointer::Down {
                x,
                y,
                button,
                modifiers,
            } => self.press([x, y], button, modifiers),
            Pointer::Move { x, y } => self.move_to([x, y]),
            Pointer::Up => self.release(),
            Pointer::Wheel { notch, .. } => self.orbit.nearer(notch),
            Pointer::Leave => self.hover = None,
            // The canvas also loses the pointer to a field, which must keep what it got.
            Pointer::Cancel if self.is_held() => {
                self.let_go();
                self.touch();
            }
            Pointer::Cancel => {}
        }
    }

    fn press(&mut self, at: [i32; 2], button: MouseButton, modifiers: Modifiers) {
        // Another button during a drag does nothing.
        if self.grip.is_some() {
            return;
        }
        self.hover = Some(at);
        self.message = None;
        let does = match button {
            MouseButton::Left => self.take(at, modifiers.shift || modifiers.ctrl),
            MouseButton::Middle => Does::Pan,
            _ => Does::Turn,
        };
        self.grip = Some(Grip {
            does,
            from: at,
            last: at,
            moved: false,
        });
    }

    /// What is under a pixel of the canvas, and where that is.
    pub(super) fn under(&self, at: [i32; 2]) -> Option<(One, [f64; 3])> {
        let reach = REACH / f64::from(self.screen.zoom());
        let kind = self.editor.chosen().kind();
        self.sight().pick(kind, self.screen.pixel(at), reach)
    }

    fn take(&mut self, at: [i32; 2], more: bool) -> Does {
        let Some((one, spot)) = self.under(at) else {
            return Does::Box { more };
        };
        if more {
            self.editor.choose(Some(one), true);
            self.touch();
            return Does::Rest;
        }
        // All that is chosen moves when one takes hold of a part of it.
        if !self.editor.chosen().has(one) {
            self.editor.choose(Some(one), false);
            self.touch();
        }
        Does::Move { one, at: spot }
    }

    fn move_to(&mut self, at: [i32; 2]) {
        self.hover = Some(at);
        let Some(mut grip) = self.grip else { return };
        let is_far = (0..2).any(|axis| (at[axis] - grip.from[axis]).abs() > STILL);
        if is_far && !grip.moved {
            grip.moved = true;
            if let Does::Move { at: spot, .. } = grip.does {
                let ray = self.view().ray(self.screen.pixel(grip.from));
                self.editor.hold(spot, &ray, &self.orbit.eye());
            }
        }
        if grip.moved {
            let way = [0, 1].map(|axis| at[axis] - grip.last[axis]);
            grip.last = at;
            self.drag(grip.does, at, way);
        }
        self.grip = Some(grip);
    }

    fn drag(&mut self, does: Does, at: [i32; 2], way: [i32; 2]) {
        match does {
            Does::Move { .. } => {
                let ray = self.view().ray(self.screen.pixel(at));
                self.editor.drag_to(&ray);
                self.touch();
            }
            Does::Turn => {
                let [right, down] = way.map(|pixels| pixels * TURN / self.screen.0[0].max(1));
                self.orbit.turn(right, down);
            }
            Does::Pan => {
                let unit = self.view().scale(self.orbit.middle()) * f64::from(self.screen.zoom());
                let [right, down] = way.map(|pixels| f64::from(pixels) / unit);
                self.orbit.shift(-right, down);
            }
            Does::Box { .. } | Does::Rest => {}
        }
    }

    /// The corners of the box on the canvas that one draws around what to choose.
    pub(super) fn frame(&self) -> Option<[[i32; 2]; 2]> {
        let grip = self.grip.filter(|grip| grip.moved)?;
        matches!(grip.does, Does::Box { .. }).then_some([grip.from, grip.last])
    }

    fn release(&mut self) {
        let Some(grip) = self.grip.take() else {
            return;
        };
        self.editor.let_go();
        match grip.does {
            Does::Move { one, .. } if !grip.moved => self.editor.choose(Some(one), false),
            Does::Box { more } => {
                let frame = [grip.from, grip.last].map(|at| self.screen.pixel(at));
                let kind = self.editor.chosen().kind();
                let there = match grip.moved {
                    true => self.sight().within(kind, frame),
                    false => Chosen::none(kind),
                };
                self.editor.choose_all(there, more);
            }
            _ => {}
        }
        self.touch();
    }
}
