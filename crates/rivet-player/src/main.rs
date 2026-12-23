//! Runs a Rivet game for the PC in a window: the one attached to this program
//! by an export, or the `.rvx` file given as argument.

// An exported game is not a console program.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rivet_pc::{Image, PcMachine, bundle};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let own = std::fs::read(std::env::current_exe()?)?;
    let image = match (bundle::attached(&own), std::env::args_os().nth(1)) {
        (Some(game), _) => Image::from_bytes(game)?,
        (None, Some(path)) => Image::from_bytes(&std::fs::read(path)?)?,
        (None, None) => return Err("usage: rivet-player <game.rvx>".into()),
    };
    let title = image.title().to_owned();
    rivet_machine::window::run_window(Box::new(PcMachine::new(image)), &title, 3)?;
    Ok(())
}
