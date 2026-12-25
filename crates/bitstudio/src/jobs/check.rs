//! Checking the project while it is typed. One thread, and only the newest
//! request is kept.

use super::guarded;
use crate::model::complete::Index;
use crate::model::document::read_text;
use crate::model::files;
use bitstudio_sound::Book;
use rivet_compiler::is_sound_file;
use rivet_project::{Problem, Project, Target, Unsaved};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

/// What to check.
#[derive(Clone, Debug)]
pub struct CheckRequest {
    /// Told back with the result, to drop results of older text.
    pub generation: u64,
    /// The project's folder.
    pub root: PathBuf,
    /// The machine to check for.
    pub target: Target,
    /// The open files.
    pub unsaved: Unsaved,
}

/// What was found.
#[derive(Clone, Debug)]
pub struct CheckResult {
    /// The request's generation.
    pub generation: u64,
    /// Everything wrong with the project.
    pub problems: Vec<Problem>,
    /// The names its sources declare, for completion.
    pub index: Index,
    /// Its songs and effects.
    pub book: Book,
}

#[derive(Default)]
struct Slot {
    next: Option<CheckRequest>,
    quit: bool,
}

#[derive(Default)]
struct Shared {
    slot: Mutex<Slot>,
    wake: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Slot> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The checking thread. Dropping it waits for the check in progress.
pub struct Checker {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Checker {
    /// Starts the thread; `report` is called on it with every result.
    pub fn new(report: impl Fn(CheckResult) + Send + 'static) -> Checker {
        let shared = Arc::new(Shared::default());
        let worker = shared.clone();
        let thread = std::thread::spawn(move || {
            loop {
                let request = {
                    let mut slot = worker.lock();
                    while slot.next.is_none() && !slot.quit {
                        slot = worker
                            .wake
                            .wait(slot)
                            .unwrap_or_else(PoisonError::into_inner);
                    }
                    if slot.quit {
                        return;
                    }
                    slot.next.take()
                };
                if let Some(request) = request {
                    report(check(&request));
                }
            }
        });
        Checker {
            shared,
            thread: Some(thread),
        }
    }

    /// Checks `request` next, in place of any that is still waiting.
    pub fn request(&self, request: CheckRequest) {
        self.shared.lock().next = Some(request);
        self.shared.wake.notify_one();
    }
}

impl Drop for Checker {
    fn drop(&mut self) {
        self.shared.lock().quit = true;
        self.shared.wake.notify_one();
        if let Some(thread) = self.thread.take() {
            // The thread only panics if `report` does.
            let _ = thread.join();
        }
    }
}

fn check(request: &CheckRequest) -> CheckResult {
    let outcome = guarded(|| {
        let project = Project::open(&request.root).map_err(|p| vec![p])?;
        project.check(request.target, &request.unsaved).map(drop)
    });
    let mut problems = outcome.err().unwrap_or_default();
    let index = guarded(|| Ok(index(request))).unwrap_or_else(|failed| {
        problems.extend(failed);
        Index::default()
    });
    // Why there are no sources is among the problems already.
    let book = guarded(|| Ok(book(request).unwrap_or_default()));
    let book = book.unwrap_or_else(|failed| {
        problems.extend(failed);
        Book::default()
    });
    CheckResult {
        generation: request.generation,
        problems,
        index,
        book,
    }
}

/// The songs and effects of the sources, as they are in the editors.
fn book(request: &CheckRequest) -> Result<Book, Problem> {
    let project = Project::open(&request.root)?;
    Ok(Book::read(&project.sources(&request.unsaved)?))
}

/// The names declared by the sources, as they are in the editors.
fn index(request: &CheckRequest) -> Index {
    let source = |name: &str| name.ends_with(".rv") || is_sound_file(name);
    let sources: Vec<(String, String)> = files::scan_folder(&request.root, "src")
        .unwrap_or_default()
        .0
        .into_iter()
        .filter(|node| !node.folder && source(&node.name))
        .filter_map(|node| {
            let text = match request.unsaved.get(&node.name) {
                Some(bytes) => String::from_utf8(bytes.clone()).ok(),
                None => read_text(&request.root, &node.name).ok(),
            };
            Some((node.name, text?))
        })
        .collect();
    Index::build(sources.iter().map(|(n, t)| (n.as_str(), t.as_str())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempFolder;
    use rivet_project::TEMPLATES;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn unsaved_text_is_checked() {
        let folder = TempFolder::new("check");
        TEMPLATES[0].create(folder.path(), "T").unwrap();
        let (send, results) = mpsc::channel();
        let checker = Checker::new(move |result| {
            let _ = send.send(result);
        });
        let request = |generation, text: &str| CheckRequest {
            generation,
            root: folder.path().to_owned(),
            target: Target::Pc,
            unsaved: Unsaved::from([("src/main.rv".to_owned(), text.as_bytes().to_vec())]),
        };
        checker.request(request(1, "on start { nope(); }"));
        let result = results.recv_timeout(Duration::from_secs(20)).unwrap();
        assert_eq!(result.generation, 1);
        let place = result.problems[0].place.as_ref().unwrap();
        assert_eq!((place.file.as_str(), place.line), ("src/main.rv", 1));
        checker.request(request(2, "on start { }"));
        let result = results.recv_timeout(Duration::from_secs(20)).unwrap();
        assert!(result.problems.is_empty(), "{:?}", result.problems);
    }
}
