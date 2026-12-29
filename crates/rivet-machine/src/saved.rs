//! The file a host keeps a game's saved memory in.

use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The folder for the saves of games whose own folder cannot be written.
const FOLDER: &str = "Rivet games";

/// A file with what a game saved, in the first of some places that takes it.
#[derive(Clone, Debug)]
pub struct SaveFile {
    places: Vec<PathBuf>,
    /// What no place took yet.
    waiting: Option<Vec<u8>>,
    /// The places holding something that was not loaded, unreadable or older,
    /// which is copied before anything is written over it.
    unloaded: Vec<PathBuf>,
}

/// What [`SaveFile::read`] found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// What was saved last, of all that can be read.
    pub saved: Option<Vec<u8>>,
    /// Why something that is there could not be read, for people.
    pub problem: Option<String>,
}

impl SaveFile {
    /// The file `path`.
    pub fn at(path: impl Into<PathBuf>) -> SaveFile {
        SaveFile::of(vec![path.into()])
    }

    /// `<program>.sav` beside a program, or in the user's folder for the data of
    /// programs when that cannot be written.
    pub fn beside(program: &Path) -> SaveFile {
        SaveFile::of(places_beside(program, "sav"))
    }

    fn of(places: Vec<PathBuf>) -> SaveFile {
        SaveFile {
            places,
            waiting: None,
            unloaded: Vec::new(),
        }
    }

    /// What was saved last, if anything was. A file that is missing is no saved
    /// game; one that is there and cannot be read is a [`Found::problem`].
    pub fn read(&mut self) -> Found {
        let mut there = Vec::new();
        let mut problem = None;
        let mut unread = |place: &PathBuf, e: io::Error| {
            let place = place.display();
            problem = Some(format!("cannot read the saved game {place}: {e}"));
        };
        self.unloaded.clear();
        for place in &self.places {
            match rivet_files::fs::metadata(place) {
                // The place may have changed since: a folder can become read-only.
                Ok(data) => {
                    let written = data.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                    there.push((written, place));
                    self.unloaded.push(place.clone());
                }
                Err(e) if missing(&e) => {}
                Err(e) => {
                    self.unloaded.push(place.clone());
                    unread(place, e);
                }
            }
        }
        // Newest first; of two as old, the one of the earlier place.
        there.sort_by_key(|&(written, _)| std::cmp::Reverse(written));
        let mut saved = None;
        for (_, place) in there {
            match rivet_files::fs::read(place) {
                Ok(bytes) => {
                    saved = Some(bytes);
                    self.unloaded.retain(|unloaded| unloaded != place);
                    break;
                }
                Err(e) if missing(&e) => {}
                Err(e) => unread(place, e),
            }
        }
        Found { saved, problem }
    }

    /// Keeps `saved`, the result of [`Machine::take_save`](crate::Machine::take_save).
    ///
    /// # Errors
    ///
    /// When no place takes it, for people. [`SaveFile::finish`] tries again.
    pub fn keep(&mut self, saved: Option<Vec<u8>>) -> Result<(), String> {
        if saved.is_none() {
            return Ok(());
        }
        self.finish(saved)
    }

    /// The same when the game ends, for what could not be written before, too: the
    /// machine hands each save over only once.
    ///
    /// # Errors
    ///
    /// When no place takes it, for people.
    pub fn finish(&mut self, saved: Option<Vec<u8>>) -> Result<(), String> {
        let Some(bytes) = saved.or_else(|| self.waiting.take()) else {
            return Ok(());
        };
        let written = self.write(&bytes);
        self.waiting = written.is_err().then_some(bytes);
        written
    }

    fn write(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut problem = Ok(());
        for place in &self.places {
            if self.unloaded.contains(place) {
                if let Err(e) = set_aside(place) {
                    let place = place.display();
                    problem = Err(format!(
                        "cannot save to {place}: what is there cannot be copied first: {e}"
                    ));
                    continue;
                }
                self.unloaded.retain(|unloaded| unloaded != place);
            }
            match replace(place, bytes) {
                Ok(()) => return Ok(()),
                Err(e) => problem = Err(format!("cannot save to {}: {e}", place.display())),
            }
        }
        problem
    }
}

/// `<program>.<extension>` beside a program, and in the user's folder for the data
/// of programs, for when the first cannot be written.
pub(crate) fn places_beside(program: &Path, extension: &str) -> Vec<PathBuf> {
    let beside = program.with_extension(extension);
    let own = data_folder().zip(beside.file_name());
    let own = own.map(|(folder, name)| folder.join(FOLDER).join(name));
    std::iter::once(beside).chain(own).collect()
}

/// Whether there is no file, as opposed to one that cannot be reached.
pub(crate) fn missing(error: &io::Error) -> bool {
    // `NotADirectory`: a file stands where one of the folders would be.
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

/// Copies `path` to `<path>.bak`, or `.bak2` and on, so that no copy is lost.
fn set_aside(path: &Path) -> io::Result<()> {
    let old = match rivet_files::fs::read(path) {
        Ok(old) => old,
        Err(e) if missing(&e) => return Ok(()),
        Err(e) => return Err(e),
    };
    let mut number = 1;
    loop {
        let mut name = path.as_os_str().to_owned();
        name.push(".bak");
        if number > 1 {
            name.push(number.to_string());
        }
        match rivet_files::create_new(Path::new(&name), &old) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => number += 1,
            copied => return copied,
        }
    }
}

/// Saves into `path`, making its folder.
pub(crate) fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        rivet_files::fs::create_dir_all(folder)?;
    }
    rivet_files::replace(path, bytes)
}

/// Where programs keep the data of the user.
fn data_folder() -> Option<PathBuf> {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from);
    if cfg!(windows) {
        folder("APPDATA")
    } else if cfg!(target_os = "macos") {
        folder("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        folder("XDG_DATA_HOME").or_else(|| folder("HOME").map(|home| home.join(".local/share")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    #[test]
    fn a_save_goes_to_the_first_place_that_takes_it() {
        let root = std::env::temp_dir().join(format!("rivet-saved-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        // A file where the folder should be: nothing can be written in there.
        std::fs::write(root.join("blocked"), "").unwrap();
        let good = root.join("deep/game.sav");
        let mut file = SaveFile::of(vec![root.join("blocked/game.sav"), good.clone()]);
        // A missing file is no saved game, and nothing to report.
        assert_eq!(file.read(), Found::default());
        assert_eq!(file.keep(None), Ok(()));
        assert!(!good.exists());
        for bytes in [vec![1, 2, 3], vec![4]] {
            assert_eq!(file.keep(Some(bytes.clone())), Ok(()));
            assert_eq!(file.read().saved, Some(bytes));
        }
        assert_eq!(std::fs::read_dir(root.join("deep")).unwrap().count(), 1);
        let mut nowhere = SaveFile::at(root.join("blocked/game.sav"));
        let problem = nowhere.keep(Some(vec![1])).unwrap_err();
        assert!(problem.contains("game.sav"), "{problem}");
        // It is not lost when the place is free again before the game ends.
        std::fs::remove_file(root.join("blocked")).unwrap();
        assert_eq!(nowhere.keep(None), Ok(()));
        assert_eq!(nowhere.read().saved, None);
        assert_eq!(nowhere.finish(None), Ok(()));
        assert_eq!(nowhere.read().saved, Some(vec![1]));
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// An empty folder of this test's own.
    fn folder(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("rivet-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn a_save_that_cannot_be_read_is_copied_before_it_is_written_over() {
        let root = folder("unread");
        let path = root.join("game.sav");
        // A folder in the place of the file cannot be read, as a locked file cannot.
        std::fs::create_dir(&path).unwrap();
        let mut file = SaveFile::at(&path);
        let found = file.read();
        assert_eq!(found.saved, None);
        let problem = found.problem.unwrap();
        assert!(problem.contains("game.sav"), "{problem}");
        // While it cannot be copied, it is not written over.
        let problem = file.keep(Some(vec![2])).unwrap_err();
        assert!(problem.contains("cannot be copied"), "{problem}");
        assert!(path.is_dir());
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
        // The lock is gone, and the old game is there again.
        std::fs::remove_dir(&path).unwrap();
        std::fs::write(&path, [1]).unwrap();
        std::fs::write(root.join("game.sav.bak"), [0]).unwrap();
        assert_eq!(file.keep(None), Ok(()));
        assert_eq!(file.finish(None), Ok(()));
        let read = |name: &str| std::fs::read(root.join(name)).unwrap();
        assert_eq!(read("game.sav"), [2]);
        assert_eq!(read("game.sav.bak"), [0]);
        assert_eq!(read("game.sav.bak2"), [1]);
        // One copy is enough.
        assert_eq!(file.keep(Some(vec![3])), Ok(()));
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 3);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_older_save_is_read_when_the_newest_cannot_be() {
        let root = folder("older");
        let (first, second) = (root.join("a.sav"), root.join("b.sav"));
        std::fs::write(&second, [7]).unwrap();
        std::fs::create_dir(&first).unwrap();
        let mut file = SaveFile::of(vec![first, second]);
        let found = file.read();
        assert_eq!(found.saved, Some(vec![7]));
        assert!(found.problem.is_some());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_save_that_was_passed_over_is_copied_before_it_is_written_over() {
        let root = folder("passed-over");
        let (first, second) = (root.join("a.sav"), root.join("b.sav"));
        // The first place was locked last time, so that the newer game is in the second.
        std::fs::write(&first, [1]).unwrap();
        std::fs::write(&second, [2]).unwrap();
        let earlier = SystemTime::now() - std::time::Duration::from_secs(60);
        let old = File::options().write(true).open(&first).unwrap();
        old.set_modified(earlier).unwrap();
        drop(old);
        let mut file = SaveFile::of(vec![first.clone(), second]);
        assert_eq!(file.read().saved, Some(vec![2]));
        assert_eq!(file.keep(Some(vec![3])), Ok(()));
        assert_eq!(std::fs::read(&first).unwrap(), [3]);
        assert_eq!(std::fs::read(root.join("a.sav.bak")).unwrap(), [1]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_exported_game_saves_beside_itself_first() {
        let file = SaveFile::beside(Path::new("games/storm.exe"));
        assert_eq!(file.places[0], Path::new("games/storm.sav"));
        assert!(
            file.places[1..]
                .iter()
                .all(|p| p.ends_with("Rivet games/storm.sav"))
        );
    }
}
