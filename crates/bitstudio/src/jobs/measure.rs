//! What a game takes of the consoles' memories. The only way to know is to build
//! it, which takes longer than checking.

use super::{CheckRequest, Job, guarded, internal};
use rivet_project::{Footprint, Game, Problem, Project, Target, size};
use serde::{Deserialize, Serialize};

/// What to measure.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MeasureRequest(pub CheckRequest);

impl Job for MeasureRequest {
    type Outcome = Measured;
    const ROLE: &'static str = "measure";

    fn run(&self) -> Measured {
        run(&self.0)
    }

    fn broken(&self, why: &str) -> Measured {
        let request = &self.0;
        Measured {
            generation: request.generation,
            rows: rows(request.target, Err(vec![internal(why)])),
        }
    }
}

/// How a game fills the consoles.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Measured {
    /// The request's generation.
    pub generation: u64,
    /// Rows for people: a memory or a part of it, its size, the size of the
    /// memory, and how full that is; or something else about it.
    pub rows: Vec<[String; 4]>,
}

/// Builds the project for each console, the chosen machine first.
fn run(request: &CheckRequest) -> Measured {
    let project = Project::open(&request.root);
    // Why it cannot be opened is among its problems.
    let mut consoles = project.map_or(Vec::new(), |p| p.manifest.targets.list().to_vec());
    consoles.retain(|target| target.is_console());
    consoles.sort_by_key(|&console| console != request.target);
    let measured = consoles.into_iter().flat_map(|console| {
        let built = guarded(|| {
            let project = Project::open(&request.root).map_err(|p| vec![p])?;
            let program = project.check(console, &request.unsaved)?;
            Game::build_with(&program, project.manifest.snes_chip).map_err(|p| vec![p])
        });
        rows(console, built)
    });
    Measured {
        generation: request.generation,
        rows: measured.collect(),
    }
}

/// The rows of one console, or why there are none.
fn rows(console: Target, built: Result<Game, Vec<Problem>>) -> Vec<[String; 4]> {
    let row = |name: String, used: String| [name, used, String::new(), String::new()];
    match built {
        Ok(game) => {
            let bytes = size(game.bytes.len() as u32);
            let what = match console {
                Target::Ps1 => "program",
                _ => "cartridge",
            };
            let title = format!("{} ({what} of {bytes})", console.title());
            let mut rows = vec![row(title, String::new())];
            rows.extend(game.footprint.iter().flat_map(memories));
            rows
        }
        Err(problems) => {
            let why = problems.first().map_or("", |problem| &problem.message);
            let what = format!("{}: cannot be built: {why}", console.title());
            vec![row(what, String::new())]
        }
    }
}

fn memories(footprint: &Footprint) -> Vec<[String; 4]> {
    let areas = footprint.areas.iter().flat_map(|area| {
        let full = format!("{}%", area.percent());
        let title = format!("    {}", area.memory.title());
        let total = [title, size(area.used()), size(area.capacity), full];
        let parts = area.parts.iter().map(|part| {
            let name = format!("        {}", part.name);
            [name, size(part.bytes), String::new(), String::new()]
        });
        let remarks = area.remarks.iter().map(|remark| {
            let name = format!("        {}", remark.name);
            [name, remark.value.clone(), String::new(), String::new()]
        });
        std::iter::once(total).chain(parts).chain(remarks)
    });
    areas.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempFolder;
    use rivet_project::{TEMPLATES, Unsaved};

    fn measured(text: &str) -> Vec<[String; 4]> {
        let folder = TempFolder::new("measure");
        TEMPLATES[1].create(folder.path(), "T").unwrap();
        let unsaved = Unsaved::from([("src/main.rv".to_owned(), text.as_bytes().to_vec())]);
        let request = CheckRequest {
            generation: 3,
            root: folder.path().to_owned(),
            target: Target::Snes,
            unsaved,
        };
        let measured = run(&request);
        assert_eq!(measured.generation, 3);
        measured.rows
    }

    #[test]
    fn the_text_in_the_editors_is_measured_for_the_chosen_console_first() {
        let with = |len: u32| {
            let text = format!("let mut a: [u8; {len}] = [0; {len}]; system s {{ a[0] = 1; }}");
            measured(&text)
        };
        let rows = with(4096);
        let consoles = rows.iter().filter(|row| !row[0].starts_with(' '));
        let consoles: Vec<&str> = consoles.map(|row| row[0].as_str()).collect();
        assert!(consoles[0].starts_with("Super Nintendo (cartridge of "));
        assert!(consoles[1].starts_with("Mega Drive (cartridge of "));
        let changed = with(1024);
        let differ = |name: &str| {
            let pairs = rows.iter().zip(&changed);
            let pairs = pairs.filter(|(row, _)| row[0].trim() == name);
            pairs.filter(|(row, other)| row[1] != other[1]).count()
        };
        assert_eq!(
            (differ("Arrays and components"), differ("Work RAM")),
            (2, 2)
        );
        assert_eq!(differ("Stack"), 0);
    }

    #[test]
    fn the_page_repeats_what_the_build_says_of_the_recordings() {
        let folder = TempFolder::new("measure-remark");
        TEMPLATES[0].create(folder.path(), "T").unwrap();
        let project = Project::open(folder.path()).unwrap();
        let game = project.build(Target::Snes).unwrap();
        let areas = game.footprint.iter().flat_map(|f| &f.areas);
        let remarks = areas.flat_map(|area| &area.remarks);
        let remarks = remarks.map(|r| (r.name.as_str(), r.value.as_str()));
        let remarks: Vec<_> = remarks
            .filter(|r| r.0.starts_with("Recordings: "))
            .collect();
        assert_eq!(remarks.len(), 3);
        let measured = run(&CheckRequest {
            generation: 1,
            root: folder.path().to_owned(),
            target: Target::Snes,
            unsaved: Unsaved::new(),
        });
        let rows = measured.rows.iter();
        let rows = rows.map(|row| (row[0].trim(), row[1].as_str()));
        let shown: Vec<_> = rows.filter(|r| r.0.starts_with("Recordings: ")).collect();
        assert_eq!(shown, remarks);
    }

    #[test]
    fn the_mega_drive_has_half_the_rom_for_a_game_that_saves() {
        let rom = |text: &str| {
            let rows = measured(text);
            let drive = rows.iter().position(|row| row[0].starts_with("Mega Drive"));
            let rows = &rows[drive.expect("it is measured")..];
            let rom = rows.iter().find(|row| row[0].trim() == "ROM");
            rom.expect("a cartridge has a ROM")[2].clone()
        };
        assert_eq!(rom("system s { }"), "4 MB");
        assert_eq!(rom("system s { if save.found(0, 1) { } }"), "2 MB");
    }

    #[test]
    fn a_game_that_is_too_big_says_so() {
        let rows = measured(
            "let mut a: [i32; 9000] = [0; 9000]; let mut b: [i32; 9000] = [0; 9000]; \
             system s { a[0] = 1; b[0] = 1; }",
        );
        let why = |console: &str| rows.iter().find(|row| row[0].starts_with(console)).unwrap();
        assert!(why("Mega Drive")[0].contains("cannot be built"), "{rows:?}");
        assert!(why("Super")[0].contains("cartridge of"), "{rows:?}");
    }
}
