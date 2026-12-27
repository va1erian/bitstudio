//! A level with its history: every change is one undoable step.

use std::collections::VecDeque;

use rivet_space::Level;

/// The most steps kept for undo.
const MAX_STEPS: usize = 100;

/// A level being edited.
#[derive(Debug)]
pub struct Document {
    level: Level,
    /// The text of its file, but for how lines end.
    saved: String,
    /// The level before each step.
    undo: VecDeque<Level>,
    redo: Vec<Level>,
    /// What the last step did, while more of the same joins it.
    run: Option<String>,
}

impl Document {
    /// A document that matches its file.
    pub fn new(level: Level) -> Document {
        Document {
            saved: level.to_text(),
            level,
            undo: VecDeque::new(),
            redo: Vec::new(),
            run: None,
        }
    }

    /// The level as it is now.
    pub fn level(&self) -> &Level {
        &self.level
    }

    /// Whether the level differs from the one last saved.
    pub fn is_dirty(&self) -> bool {
        self.level.to_text() != self.saved
    }

    /// Records that the level is now in its file.
    pub fn mark_saved(&mut self) {
        self.saved = self.level.to_text();
        self.end_run();
    }

    /// Makes the next change a step of its own, even if it goes on with the last one.
    pub fn end_run(&mut self) {
        self.run = None;
    }

    /// Changes the level. Changes in a row with the same name are one step, so that typing
    /// is not undone letter by letter, nor a drag pixel by pixel.
    pub fn change(&mut self, run: Option<&str>, change: impl FnOnce(&mut Level)) {
        let before = self.level.clone();
        change(&mut self.level);
        if self.level == before {
            return;
        }
        self.redo.clear();
        if run.is_none() || self.run.as_deref() != run {
            self.undo.push_back(before);
            self.run = run.map(str::to_owned);
            if self.undo.len() > MAX_STEPS {
                self.undo.pop_front();
            }
        } else if self.undo.back() == Some(&self.level) {
            // Back where it began, there is nothing left to undo.
            self.undo.pop_back();
            self.end_run();
        }
    }

    /// Takes the last step back.
    pub fn undo(&mut self) {
        self.end_run();
        if let Some(before) = self.undo.pop_back() {
            self.redo.push(std::mem::replace(&mut self.level, before));
        }
    }

    /// Does the last undone step again.
    pub fn redo(&mut self) {
        self.end_run();
        if let Some(after) = self.redo.pop() {
            self.undo
                .push_back(std::mem::replace(&mut self.level, after));
        }
    }
}
