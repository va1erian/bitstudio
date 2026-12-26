//! The watches the user asked for.

use rivet_pc::debug::{Path, Watch};

/// The most watches the list takes.
const MOST: usize = 64;

/// Adds a watch on what `text` names.
///
/// # Errors
///
/// A message for the user when `text` is no path, or is watched already.
pub fn add(watches: &mut Vec<Watch>, text: &str) -> Result<(), String> {
    let path = Path::parse(text)?;
    if watches.iter().any(|watch| watch.path == path) {
        return Err(format!("`{path}` is watched already"));
    }
    if watches.len() == MOST {
        return Err(format!("there can be {MOST} watches"));
    }
    watches.push(Watch { path, stop: false });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_and_repeated_paths_are_refused() {
        let mut watches = Vec::new();
        assert_eq!(add(&mut watches, " #1[Pos].y "), Ok(()));
        assert_eq!(watches[0].path.to_string(), "#1[Pos].y");
        assert_eq!(
            add(&mut watches, "#1[Pos].y"),
            Err("`#1[Pos].y` is watched already".to_owned())
        );
        assert!(add(&mut watches, "score + 1").is_err());
        assert!(add(&mut watches, "").is_err());
        for slot in 0..MOST {
            let _ = add(&mut watches, &format!("#{slot}"));
        }
        assert_eq!(watches.len(), MOST);
        assert!(add(&mut watches, "other").is_err());
    }
}
