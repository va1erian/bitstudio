//! Runs a Rivet game for the PC in a window: the one attached to this program
//! by an export, or the `.rvx` file given as argument.

// An exported game is not a console program.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rivet_machine::SaveFile;
use rivet_machine::window::{SettingsFile, run_window};
use rivet_pc::{Image, PcMachine, bundle};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            if let Ok(program) = std::env::current_exe() {
                write_log(&log_places(&program), &problem.to_string());
            }
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let program = std::env::current_exe()?;
    let own = std::fs::read(&program)?;
    let (image, file) = match (bundle::attached(&own), std::env::args_os().nth(1)) {
        (Some(game), _) => (Image::from_bytes(game)?, program),
        (None, Some(path)) => (Image::from_bytes(&std::fs::read(&path)?)?, path.into()),
        (None, None) => return Err("usage: rivet-player <game.rvx>".into()),
    };
    let title = image.title().to_owned();
    let machine = Box::new(PcMachine::new(image));
    let saves = SaveFile::beside(&file);
    let settings = SettingsFile::beside(&file);
    run_window(machine, &title, 3, Some(saves), settings)?;
    Ok(())
}

/// Where the reason for a failure may be kept: `<program>.log` beside the
/// program, or in the temporary folder when that cannot be written.
fn log_places(program: &Path) -> [PathBuf; 2] {
    let beside = program.with_extension("log");
    let name = beside.file_name().unwrap_or("rivet-game.log".as_ref());
    let temporary = std::env::temp_dir().join(name);
    [beside, temporary]
}

/// Writes `problem` to the first of `places` that takes it: a release build
/// has no console to say it on.
fn write_log(places: &[PathBuf], problem: &str) {
    let _ = places
        .iter()
        .find(|place| std::fs::write(place, format!("{problem}\n")).is_ok());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_goes_to_the_first_place_that_takes_it() {
        let folder = std::env::temp_dir().join(format!("rivet-player-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let places = [folder.join("none/game.log"), folder.join("game.log")];
        write_log(&places, "index out of range");
        let written = std::fs::read_to_string(&places[1]).unwrap();
        assert_eq!(written, "index out of range\n");
        assert_eq!(log_places(&folder.join("game.exe"))[0], places[1]);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
