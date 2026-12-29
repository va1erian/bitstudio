//! The recordings that a book's instruments play, kept for its previews.

use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;

use rivet_compiler::Files;

/// Files by their path in the project. A clone shares them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recordings(Arc<BTreeMap<String, Arc<[u8]>>>);

impl Files for Recordings {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let found = self.0.get(path).map(|bytes| bytes.to_vec());
        found.ok_or_else(|| "it could not be read when the project was".into())
    }
}

type Read = Result<Arc<[u8]>, String>;

/// Reads each file only once, though it is checked for every machine, and keeps it.
pub(super) struct Keeper<'a> {
    files: &'a dyn Files,
    read: RefCell<BTreeMap<String, Read>>,
}

impl<'a> Keeper<'a> {
    pub fn new(files: &'a dyn Files) -> Keeper<'a> {
        Keeper {
            files,
            read: RefCell::default(),
        }
    }

    /// Those that could be read.
    pub fn kept(self) -> Recordings {
        let read = self.read.into_inner().into_iter();
        let good = read.filter_map(|(path, bytes)| Some((path, bytes.ok()?)));
        Recordings(Arc::new(good.collect()))
    }
}

impl Files for Keeper<'_> {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let mut read = self.read.borrow_mut();
        let bytes = read
            .entry(path.to_owned())
            .or_insert_with(|| self.files.read(path).map(Arc::from));
        bytes.clone().map(|bytes| bytes.to_vec())
    }
}
