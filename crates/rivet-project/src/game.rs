//! Built games.

use crate::Problem;
use rivet_machine::{Machine, MachineError};
use rivet_mir::footprint::Footprint;
use rivet_mir::{Program, Target};
use rivet_w65816::Chip;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};

/// A game built for one machine.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    /// The machine.
    pub target: Target,
    /// The bytecode image, cartridge or executable.
    pub bytes: Vec<u8>,
    /// The generated code, for people.
    pub listing: String,
    /// What takes the memories of a console; nothing on PC.
    pub footprint: Option<Footprint>,
    /// Whether it is the image of a disc.
    is_disc: bool,
}

impl Game {
    /// Runs the backend of the program's machine.
    ///
    /// # Errors
    ///
    /// When the program does not fit the machine.
    pub fn build(program: &Program) -> Result<Game, Problem> {
        Game::build_with(program, None)
    }

    /// The same, with `chip` on the cartridge if it is for the Super Nintendo.
    ///
    /// # Errors
    ///
    /// When the program does not fit the machine or the chip.
    pub fn build_with(program: &Program, chip: Option<Chip>) -> Result<Game, Problem> {
        let failed = |e: &dyn std::fmt::Display| Problem::backend(program.target, e);
        let mut is_disc = false;
        let (bytes, listing, footprint) = match program.target {
            Target::Pc | Target::Pc3d => {
                let image = rivet_pc::build(program).map_err(|e| failed(&e))?;
                (image.to_bytes(), image.listing(), None)
            }
            Target::MegaDrive => {
                let rom = rivet_m68k::build(program).map_err(|e| failed(&e))?;
                (rom.bytes, rom.listing, Some(rom.footprint))
            }
            Target::Snes => {
                let rom = rivet_w65816::build_with(program, chip).map_err(|e| failed(&e))?;
                (rom.bytes, rom.listing, Some(rom.footprint))
            }
            Target::Ps1 => {
                let exe = rivet_ps1::build(program).map_err(|e| failed(&e))?;
                is_disc = exe.is_disc;
                (exe.bytes, exe.listing, Some(exe.footprint))
            }
            Target::Nintendo64 => {
                let rom = rivet_n64::build(program).map_err(|e| failed(&e))?;
                (rom.bytes, rom.listing, Some(rom.footprint))
            }
        };
        Ok(Game {
            target: program.target,
            bytes,
            listing,
            footprint,
            is_disc,
        })
    }

    /// A machine about to start the game: the virtual machine on PC, an
    /// emulated console otherwise.
    ///
    /// # Errors
    ///
    /// When the machine refuses the game.
    pub fn machine(&self) -> Result<Box<dyn Machine>, MachineError> {
        if self.target.is_console() {
            return rivet_emu::load(self.target, self.bytes.clone());
        }
        let image =
            rivet_pc::Image::from_bytes(&self.bytes).map_err(|e| MachineError(e.to_string()))?;
        Ok(Box::new(rivet_pc::PcMachine::new(image)))
    }

    /// Writes the game to `path`, creating its folder. A disc is two files with the same
    /// name and other extensions. Returns the path of what emulators open.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn save(&self, path: &Path) -> io::Result<PathBuf> {
        if let Some(folder) = path.parent() {
            rivet_files::fs::create_dir_all(folder)?;
        }
        if !self.is_disc {
            rivet_files::fs::write(path, &self.bytes)?;
            return Ok(path.to_owned());
        }
        let (image, sheet) = (path.with_extension("bin"), path.with_extension("cue"));
        let name = image.file_name().unwrap_or_default().to_string_lossy();
        rivet_files::fs::write(&sheet, rivet_ps1::cue(&name))?;
        rivet_files::fs::write(&image, &self.bytes)?;
        Ok(sheet)
    }
}

/// What the name of a PC program ends in after the dot. A web page makes them for
/// Windows, whose players it has.
const PROGRAM: &str = match cfg!(target_arch = "wasm32") {
    true => "exe",
    false => std::env::consts::EXE_EXTENSION,
};

/// The file name of the player program that exported PC games are made of.
pub fn player_name() -> PathBuf {
    Path::new("rivet-player").with_extension(PROGRAM)
}

/// Makes a PC program out of the `.rvx` game saved at `game`: a copy of the
/// player at `player` with the game inside, next to the game. Returns its path.
///
/// # Errors
///
/// When a file cannot be read or written.
pub fn export_player(player: &Path, game: &Path) -> io::Result<PathBuf> {
    let program = rivet_pc::bundle::attach(
        &rivet_files::fs::read(player)?,
        &rivet_files::fs::read(game)?,
    );
    let path = game.with_extension(PROGRAM);
    // Copying first keeps the player's permissions, which make it a program.
    rivet_files::fs::copy(player, &path)?;
    rivet_files::fs::write(&path, program)?;
    Ok(path)
}
