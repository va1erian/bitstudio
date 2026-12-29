//! `rivet map`: pictures of whole areas, which the tours of a project take in the running game.

use std::collections::HashSet;
use std::path::Path;

use rivet_machine::Panorama;
use rivet_pc::debug::{Report, TestOptions};
use rivet_project::{Project, run_tours};

use crate::args::Args;
use crate::{Outcome, listed};

/// Runs the tours, and writes what each has seen as a picture with the name of the tour.
pub fn map(project: &Project, args: &Args) -> Outcome {
    let image = project.build_tours().map_err(listed)?;
    let folder = match &args.out {
        Some(folder) => folder.clone(),
        None => project.output_folder("maps"),
    };
    let tours = run_tours(&image, args.filter.as_deref(), &TestOptions::default());
    if tours.is_empty() {
        return Err("there is no such tour in the folder `tours`".into());
    }
    std::fs::create_dir_all(&folder)
        .map_err(|e| format!("cannot make {}: {e}", folder.display()))?;
    let mut names = HashSet::new();
    let mut failed = 0;
    for (report, seen) in &tours {
        match save(report, seen, &folder, &mut names) {
            Ok(saved) => println!("{saved}"),
            Err(why) => {
                println!("{why}");
                failed += 1;
            }
        }
    }
    match failed {
        0 => Ok(()),
        _ => Err(format!("{failed} of {} tours failed", tours.len()).into()),
    }
}

/// Writes the picture of a tour, and tells its file and its size. `names` are those of the
/// files that are there already.
fn save(
    report: &Report,
    seen: &Panorama,
    folder: &Path,
    names: &mut HashSet<String>,
) -> Result<String, String> {
    if report.failure.is_some() {
        return Err(report.to_string());
    }
    let failed = |why: &str| format!("FAILED {}: {why}", report.name);
    if seen.is_empty() {
        return Err(failed("it has no `shot`"));
    }
    let name = file_name(&report.name);
    let path = folder.join(&name);
    if !names.insert(name) {
        let why = format!("another tour has written {} already", path.display());
        return Err(failed(&why));
    }
    let png = seen.png().map_err(|e| failed(&e.to_string()))?;
    std::fs::write(&path, png)
        .map_err(|e| failed(&format!("cannot write {}: {e}", path.display())))?;
    let (width, height) = seen.size();
    Ok(format!("{} ({width}x{height})", path.display()))
}

/// A name that every file system takes: `The King's Landing` is in `the_king_s_landing.png`.
fn file_name(tour: &str) -> String {
    let words = tour.split(|c: char| !c.is_alphanumeric());
    let words: Vec<String> = words
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    format!("{}.png", words.join("_"))
}

#[cfg(test)]
mod tests {
    use super::file_name;

    #[test]
    fn names_of_tours_become_names_of_files() {
        assert_eq!(file_name("The King's Landing"), "the_king_s_landing.png");
        assert_eq!(file_name("../a: b/c"), "a_b_c.png");
    }
}
