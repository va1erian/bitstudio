//! What the pointer does on the canvas.

use xui_core::message::MouseButton;

use super::state::State;
use crate::level::{Tool, hits};
use crate::widgets::Pointer;

/// How far the pointer may move in a click, in pixels.
const STILL: i32 = 3;

/// How far the camera turns when the pointer goes over the whole width of the canvas.
const TURN: i32 = 0x3800;

/// How far the camera goes with a notch of the wheel, in units.
const NOTCH: f64 = 1.5;

/// How far away something is taken to be where there is nothing.
const NOTHING: f64 = 12.0;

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
    /// Moves what is chosen.
    Move,
    /// Turns the camera. A click with the secondary button picks.
    Look { picks: bool },
    /// Moves the camera, so far for each pixel.
    Pan(f64),
}

impl State {
    /// Something of the canvas's pointer.
    pub(super) fn pointer(&mut self, pointer: Pointer) {
        match pointer {
            Pointer::Down { x, y, button, .. } => self.press([x, y], button),
            Pointer::Move { x, y } => self.move_to([x, y]),
            Pointer::Up => self.release(),
            Pointer::Wheel { x, y, notch, .. } => {
                let ray = self.view().ray(self.screen.pixel([x, y]));
                let long = ray.way.iter().map(|part| part * part).sum::<f64>().sqrt();
                let there = ray.at(NOTCH * f64::from(notch) / long);
                self.eye.go_to(there);
                self.revision += 1;
            }
            Pointer::Leave => {
                self.hover = None;
                self.revision += 1;
            }
            Pointer::Cancel => self.let_go(),
        }
    }

    fn press(&mut self, at: [i32; 2], button: MouseButton) {
        // Another button during a drag does nothing.
        if self.grip.is_some() {
            return;
        }
        self.hover = Some(at);
        self.message = None;
        let does = match (button, self.editor.tool) {
            (MouseButton::Left, Tool::Place) => {
                self.put(at);
                return;
            }
            (MouseButton::Left, Tool::Choose) => self.take_hold(at),
            (MouseButton::Middle, _) => Does::Pan(self.unit_at(at)),
            (MouseButton::Left, Tool::Light) => Does::Look { picks: false },
            _ => Does::Look { picks: true },
        };
        self.grip = Some(Grip {
            does,
            from: at,
            last: at,
            moved: false,
        });
    }

    /// Chooses what is there, to move it. Where nothing is, dragging looks round.
    fn take_hold(&mut self, at: [i32; 2]) -> Does {
        let ray = self.view().ray(self.screen.pixel(at));
        let bodies = self.looks.bodies(self.editor.document.now(), &self.eye);
        self.editor.press(&ray, &bodies);
        self.touch();
        match self.editor.is_dragging() {
            true => Does::Move,
            false => Does::Look { picks: false },
        }
    }

    /// How many units one goes with a pixel of the canvas at what is under it.
    fn unit_at(&self, at: [i32; 2]) -> f64 {
        let view = self.view();
        let ray = view.ray(self.screen.pixel(at));
        let hit = hits(&ray, &self.bodies()).first().map(|(_, far)| *far);
        1.0 / (view.scale(ray.at(hit.unwrap_or(NOTHING))) * f64::from(self.screen.zoom()))
    }

    fn move_to(&mut self, at: [i32; 2]) {
        self.hover = Some(at);
        let Some(mut grip) = self.grip else {
            if self.editor.tool == Tool::Place {
                // What a click would place moves with the pointer.
                self.revision += 1;
            }
            return;
        };
        grip.moved |= (0..2).any(|axis| (at[axis] - grip.from[axis]).abs() > STILL);
        if grip.moved {
            let way = [0, 1].map(|axis| at[axis] - grip.last[axis]);
            grip.last = at;
            self.drag(grip.does, at, way);
        }
        self.grip = Some(grip);
        self.revision += 1;
    }

    fn drag(&mut self, does: Does, at: [i32; 2], way: [i32; 2]) {
        match does {
            Does::Move => {
                let ray = self.view().ray(self.screen.pixel(at));
                self.editor.drag_to(&ray);
                self.touch();
            }
            Does::Look { .. } => {
                let [right, down] = way.map(|pixels| pixels * TURN / self.screen.0[0].max(1));
                self.eye.look(right, down);
            }
            Does::Pan(unit) => {
                let [right, down] = way.map(|pixels| f64::from(pixels) * unit);
                self.eye.go([-right, down, 0.0]);
            }
        }
    }

    fn release(&mut self) {
        let Some(grip) = self.grip.take() else {
            return;
        };
        self.editor.release();
        if let Does::Look { picks: true } = grip.does
            && !grip.moved
        {
            let ray = self.view().ray(self.screen.pixel(grip.from));
            let bodies = self.looks.bodies(self.editor.document.now(), &self.eye);
            if let Some((index, _)) = hits(&ray, &bodies).first() {
                self.editor.pick(*index, &bodies);
            }
        }
        self.touch();
    }
}
