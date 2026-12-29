//! `rivet map`: pictures of whole areas, which the tours of a project take in the running game.

use std::collections::HashSet;

use rivet_pc::debug::TestOptions;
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
        if report.failure.is_some() {
            println!("{report}");
            failed += 1;
            continue;
        }
        if seen.is_empty() {
            return Err(format!("the tour \"{}\" has no `shot`", report.name).into());
        }
        let name = file_name(&report.name);
        if !names.insert(name.clone()) {
            return Err(format!("two tours would both write {name}").into());
        }
        let path = folder.join(name);
        let png = seen
            .png()
            .map_err(|e| format!("the tour \"{}\": {e}", report.name))?;
        std::fs::write(&path, png).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        let (width, height) = seen.size();
        println!("{} ({width}x{height})", path.display());
    }
    match failed {
        0 => Ok(()),
        _ => Err(format!("{failed} of {} tours failed", tours.len()).into()),
    }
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
