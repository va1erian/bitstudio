//! Changing notes with the keyboard. The letters play, as on the piano; with
//! step entry on, what is played is also written.

use xui_core::message::{Key, Modifiers};

use super::SoundMsg;
use super::msg::NoteAction;
use super::piano::{moved, played};
use super::roll::RollFace;
use super::sheet::Sheet;
use super::surface::Reply;
use crate::text::Edit;

impl RollFace {
    pub(super) fn key_down(&mut self, key: Key, modifiers: Modifiers, repeat: u16) -> Reply {
        if modifiers.alt {
            return Reply::none();
        }
        if modifiers.ctrl {
            return match key {
                Key::D => self.change(NoteAction::Repeat),
                Key::LEFT | Key::RIGHT => self.walk(key, 4, modifiers.shift),
                _ => Reply::none(),
            };
        }
        let octave = if modifiers.shift { 12 } else { 1 };
        match key {
            Key::LEFT | Key::RIGHT => self.walk(key, 1, modifiers.shift),
            Key::HOME => self.walk_to(0, modifiers.shift),
            Key::END => self.walk_to(self.sheet.count(), modifiers.shift),
            Key::UP => self.change(NoteAction::Raise(octave)),
            Key::DOWN => self.change(NoteAction::Raise(-octave)),
            Key::DELETE => self.change(NoteAction::Clear),
            Key::BACK => {
                let edits = self.sheet.back();
                self.wrote(edits, None)
            }
            Key::RETURN => {
                let (edits, note) = self.sheet.enter_last();
                self.wrote(edits, note)
            }
            Key::SPACE if repeat <= 1 => {
                let frame = self.sheet.cursor as u32 * self.sheet.speed;
                Reply::say(SoundMsg::PlayFrom(frame))
            }
            Key::ESCAPE => {
                let reply = self.cancel();
                self.sheet.go(self.sheet.cursor, false);
                Reply {
                    redraw: true,
                    ..reply
                }
            }
            _ => {
                if let Some(octave) = moved(key, self.octave) {
                    self.octave = octave;
                    return Reply::redraw();
                }
                match played(key, self.octave) {
                    Some(played) if repeat <= 1 => {
                        self.held = Some(key);
                        Reply::say(SoundMsg::Key(Some(played)))
                    }
                    _ => Reply::none(),
                }
            }
        }
    }

    pub(super) fn key_up(&mut self, key: Key) -> Reply {
        if self.held != Some(key) {
            return Reply::none();
        }
        self.held = None;
        Reply::say(SoundMsg::Key(None))
    }

    pub(super) fn character(&mut self, c: char) -> Reply {
        let edits = match c {
            '.' if self.entry => self.sheet.enter_pause(false),
            '-' if self.entry => self.sheet.enter_pause(true),
            '<' => self.sheet.stretch(-1),
            '>' => self.sheet.stretch(1),
            _ => return Reply::none(),
        };
        self.wrote(edits, None)
    }

    /// Writes the note of a key that was played, if that is what keys do.
    pub(super) fn enter(&mut self, key: u8) -> Vec<Edit> {
        if !self.entry {
            return Vec::new();
        }
        let edits = self.sheet.enter(&Sheet::key(key));
        self.reveal_cursor();
        edits
    }

    fn walk(&mut self, key: Key, by: usize, extend: bool) -> Reply {
        let cursor = self.sheet.cursor;
        let to = match key {
            Key::LEFT => cursor.saturating_sub(by),
            _ => cursor + by,
        };
        self.walk_to(to, extend)
    }

    fn walk_to(&mut self, step: usize, extend: bool) -> Reply {
        self.sheet.go(step, extend);
        self.reveal_cursor();
        Reply::redraw()
    }

    fn change(&mut self, action: NoteAction) -> Reply {
        let (edits, note) = self.sheet.act(action);
        self.wrote(edits, note)
    }

    fn wrote(&mut self, edits: Vec<Edit>, note: Option<super::Struck>) -> Reply {
        self.reveal_cursor();
        if edits.is_empty() {
            return Reply::redraw();
        }
        Reply::say(SoundMsg::Edit {
            edits,
            done: true,
            note,
        })
    }
}
