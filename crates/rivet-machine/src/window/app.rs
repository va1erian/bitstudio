//! Answering the window system: keys, frames and redraws.

use super::game::Game;
use super::input::{Command, Keyboard, Stroke};
use super::surface::Screen;
use super::{MachineError, failed};
use crate::gamepad::Gamepads;
use crate::pace::Pacer;
use rivet_screen::Look;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::PhysicalKey;
use winit::window::{Fullscreen, Window, WindowId};

/// The game in its window.
pub(super) struct App {
    game: Game,
    title: String,
    scale: u32,
    /// Set for a smoke test: the window closes by itself after this long and
    /// takes no focus.
    autoclose: Option<Duration>,
    deadline: Option<Instant>,
    keyboard: Keyboard,
    gamepads: Gamepads,
    look: Look,
    pacer: Pacer,
    next_frame: Instant,
    window: Option<Arc<Window>>,
    screen: Option<Screen>,
    /// Why the window could not be opened.
    failure: Option<MachineError>,
}

impl App {
    pub(super) fn new(game: Game, title: &str, scale: u32, autoclose: Option<Duration>) -> App {
        let now = Instant::now();
        App {
            game,
            title: title.to_owned(),
            scale,
            autoclose,
            deadline: None,
            keyboard: Keyboard::default(),
            gamepads: Gamepads::open(),
            look: Look::default(),
            pacer: Pacer::new(now),
            next_frame: now,
            window: None,
            screen: None,
            failure: None,
        }
    }

    /// The failure of the window, or else of the machine.
    pub(super) fn into_result(self) -> Result<(), MachineError> {
        match self.failure {
            Some(failure) => Err(failure),
            None => self.game.into_result(),
        }
    }

    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<(), MachineError> {
        let (width, height) = self.game.size();
        let (width, height) = (width.max(1), height.max(1));
        let attributes = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(PhysicalSize::new(width * self.scale, height * self.scale))
            .with_min_inner_size(PhysicalSize::new(width, height))
            .with_active(self.autoclose.is_none());
        let window = Arc::new(event_loop.create_window(attributes).map_err(failed)?);
        let display = event_loop.owned_display_handle();
        self.screen = Some(Screen::new(display, window.clone(), self.game.size())?);
        self.window = Some(window);
        // Opening took a while; those frames are not owed.
        self.next_frame = Instant::now();
        self.pacer = Pacer::new(self.next_frame);
        self.deadline = self.autoclose.map(|after| self.next_frame + after);
        Ok(())
    }

    fn key(&mut self, event_loop: &ActiveEventLoop, event: &KeyEvent, synthetic: bool) {
        let PhysicalKey::Code(code) = event.physical_key else {
            return;
        };
        let stroke = Stroke {
            code,
            pressed: event.state == ElementState::Pressed,
            repeat: event.repeat,
            synthetic,
        };
        match self.keyboard.stroke(stroke) {
            Some(Command::Quit) => self.quit(event_loop),
            Some(Command::Reset) => self.game.reset(),
            Some(Command::ToggleCrt) => self.look.crt = !self.look.crt,
            Some(Command::ToggleWhole) => self.look.whole = !self.look.whole,
            Some(Command::ToggleFullscreen) => self.toggle_fullscreen(),
            None => {}
        }
    }

    /// Closes the window, unless there is something left to say.
    fn quit(&mut self, event_loop: &ActiveEventLoop) {
        if self.game.leave() {
            event_loop.exit();
        } else if let Some(window) = &self.window {
            // It may have been closed from the task bar, out of sight.
            window.set_minimized(false);
            window.request_redraw();
        }
    }

    fn toggle_fullscreen(&self) {
        if let Some(window) = &self.window {
            let full = window.fullscreen().is_none();
            window.set_fullscreen(full.then_some(Fullscreen::Borderless(None)));
        }
    }

    /// One step of the game, then asks for it to be shown.
    fn frame(&mut self) {
        let [one, two] = self.keyboard.pads();
        // Read even without the focus, so that nothing piles up for later.
        let mut held = self.gamepads.pads();
        if !self
            .window
            .as_ref()
            .is_some_and(|window| window.has_focus())
        {
            held = Default::default();
        }
        let pads = [one | held[0], two | held[1]];
        let stopped = self.game.step(pads).map(ToString::to_string);
        if let Some(window) = &self.window {
            if let Some(reason) = stopped {
                window.set_title(&format!("{} - stopped: {reason}", self.title));
            }
            window.request_redraw();
        }
        let now = Instant::now();
        self.next_frame = now + self.pacer.wait(now);
    }

    fn draw(&mut self) {
        // A message is to be read, not admired.
        let look = Look {
            crt: self.look.crt && !self.game.shows_message(),
            ..self.look
        };
        if let Some(screen) = &mut self.screen {
            screen.draw(self.game.picture(), look);
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        if let Err(failure) = self.open(event_loop) {
            self.failure = Some(failure);
            event_loop.exit();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.quit(event_loop),
            WindowEvent::Focused(false) => self.keyboard.unfocus(),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => self.key(event_loop, &event, is_synthetic),
            WindowEvent::RedrawRequested => self.draw(),
            _ => {}
        }
    }

    /// The last call on every system: on macOS, Command+Q ends the process without
    /// returning from the event loop (winit's `macos/menu.rs` sends `terminate:`).
    fn exiting(&mut self, _: &ActiveEventLoop) {
        // Too late for a screen: a failure has been printed.
        let _ = self.game.close();
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        if self.deadline.is_some_and(|deadline| now >= deadline) {
            event_loop.exit();
            return;
        }
        // Called after every batch of events, not only when a frame is due.
        if now >= self.next_frame {
            self.frame();
        }
        let wake = self
            .deadline
            .map_or(self.next_frame, |deadline| deadline.min(self.next_frame));
        event_loop.set_control_flow(ControlFlow::WaitUntil(wake));
    }
}
