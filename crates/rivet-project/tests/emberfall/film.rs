//! Pictures of a long run on a console, many on a sheet, and what never changes in it.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

use super::memory::Memory;

/// Frames from one picture to the next.
const EVERY: u32 = 300;
/// Pictures beside and above each other on a sheet.
const ACROSS: usize = 8;
const DOWN: usize = 6;
/// For how many frames a picture may stay as it is. The bot presses a button at least twice a
/// second, and nothing in the game waits longer.
const PATIENCE: u32 = 3000;

/// Looks at every frame of a run.
pub struct Film {
    /// Where the sheets go, if anybody wants them.
    folder: Option<PathBuf>,
    size: (usize, usize),
    frames: u32,
    /// The pictures of the sheet that is not full yet.
    shots: Vec<Vec<u8>>,
    sheets: u32,
    before: u64,
    still: u32,
    /// What has been running all the time, and for how long.
    runs: Vec<String>,
    runs_for: u32,
}

impl Film {
    pub fn new(folder: Option<PathBuf>, (width, height): (u32, u32)) -> Film {
        Film {
            folder,
            size: (width as usize, height as usize),
            frames: 0,
            shots: Vec::new(),
            sheets: 0,
            before: 0,
            still: 0,
            runs: Vec::new(),
            runs_for: 0,
        }
    }

    pub fn look(&mut self, memory: &Memory, picture: &[u8]) {
        self.frames += 1;
        if self.frames.is_multiple_of(50) {
            let mut hasher = DefaultHasher::new();
            picture.hash(&mut hasher);
            let now = hasher.finish();
            self.still = if now == self.before {
                self.still + 50
            } else {
                0
            };
            self.before = now;
            self.watch(memory);
            assert!(
                self.still <= PATIENCE,
                "the picture stands still at frame {}: {:?}",
                self.frames,
                memory.trace()
            );
        }
        if self.folder.is_some() && self.frames.is_multiple_of(EVERY) {
            self.shots.push(self.halved(picture));
            if self.shots.len() == ACROSS * DOWN {
                self.develop();
            }
        }
    }

    /// A window that asks for hours has not understood what the player presses.
    fn watch(&mut self, memory: &Memory) {
        let runs = memory.trace();
        if self.runs == runs {
            self.runs_for += 50;
        } else {
            self.runs = runs.iter().map(|&name| name.to_owned()).collect();
            self.runs_for = 0;
        }
        assert!(
            self.runs_for <= PATIENCE,
            "it does not go on at frame {}: {runs:?} {}",
            self.frames,
            memory.fight()
        );
    }

    /// Every other pixel of every other line.
    fn halved(&self, picture: &[u8]) -> Vec<u8> {
        let (width, _) = self.size;
        let lines = picture.chunks(width * 4).step_by(2);
        lines
            .flat_map(|line| line.chunks(8).flat_map(|pixels| &pixels[..4]))
            .copied()
            .collect()
    }

    /// Writes the sheet, and begins another.
    fn develop(&mut self) {
        let Some(folder) = &self.folder else { return };
        let (wide, high) = (self.size.0 / 2, self.size.1 / 2);
        let across = wide * ACROSS;
        let mut sheet = vec![0; across * high * DOWN * 4];
        for (i, shot) in self.shots.drain(..).enumerate() {
            let (left, top) = (i % ACROSS * wide, i / ACROSS * high);
            for (y, line) in shot.chunks(wide * 4).enumerate() {
                let at = ((top + y) * across + left) * 4;
                sheet[at..at + line.len()].copy_from_slice(line);
            }
        }
        let png = rivet_machine::encode_png(across as u32, (high * DOWN) as u32, &sheet)
            .expect("a sheet");
        std::fs::create_dir_all(folder).expect("a folder");
        let name = format!("{:03}.png", self.sheets);
        std::fs::write(folder.join(name), png).expect("a sheet");
        self.sheets += 1;
    }
}

impl Drop for Film {
    fn drop(&mut self) {
        if !self.shots.is_empty() {
            self.develop();
        }
    }
}
