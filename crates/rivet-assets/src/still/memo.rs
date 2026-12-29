//! What pictures became before. To convert one for a Mega Drive takes half a second, and
//! an editor checks its project, for all machines, whenever something was typed.

use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Mutex, PoisonError};

use rivet_mir::Target;

use super::{Converted, Kept, Screen};
use crate::AssetError;

/// How many are known at most. One takes up to 64 KiB.
const MOST: usize = 128;

/// Those used last are at the end. A key is the hash of all that a result depends on.
static KNOWN: Mutex<VecDeque<(u64, Converted)>> = Mutex::new(VecDeque::new());

/// What `convert` makes of `screen` for `target` beside what is `kept`, or has made.
pub(super) fn known_or(
    screen: &Screen,
    target: Target,
    kept: &Kept,
    convert: impl FnOnce() -> Result<Converted, AssetError>,
) -> Result<Converted, AssetError> {
    let mut hasher = DefaultHasher::new();
    (screen, target, kept).hash(&mut hasher);
    let key = hasher.finish();
    if let Some(known) = find(key) {
        return Ok(known);
    }
    // Others may look and convert meanwhile.
    let converted = convert()?;
    add(key, converted.clone());
    Ok(converted)
}

fn find(key: u64) -> Option<Converted> {
    // Nobody leaves the list half changed, so one that panicked elsewhere does no harm.
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let at = known.iter().position(|(other, _)| *other == key)?;
    let entry = known.remove(at)?;
    let found = entry.1.clone();
    known.push_back(entry);
    Some(found)
}

fn add(key: u64, converted: Converted) {
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if known.len() == MOST {
        known.pop_front();
    }
    known.push_back((key, converted));
}
