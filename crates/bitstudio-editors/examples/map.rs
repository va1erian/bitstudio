//! Opens the map editor on a file:
//!
//! ```text
//! cargo run -p bitstudio-editors --example map -- <project folder> <map file>
//! ```
//!
//! The map path is relative to the project folder.

use std::path::PathBuf;
use std::process::ExitCode;

use bitstudio_editors::{MapFile, MapWindow};
use xui::prelude::Result;

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(root), Some(map)) = (arguments.next(), arguments.next()) else {
        eprintln!("usage: map <project folder> <map file, relative to it>");
        return ExitCode::FAILURE;
    };
    let file = match MapFile::load(&root, root.join(map)) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    match run(file) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(file: MapFile) -> Result<()> {
    xui::app("Map")
        .size(1100, 720)
        .run(|ui| MapWindow::build(ui, file, |path| println!("saved {}", path.display())))
}
