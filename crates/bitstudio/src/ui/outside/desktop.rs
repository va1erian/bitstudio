//! What lies outside the window on a desktop: other programs, and the user's folders.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use xui::widget::{FileSystem, StdFileSystem};

/// Whether there are other programs, such as emulators, to open a file in.
pub(super) const PROGRAMS: bool = true;

/// The files that dialogs show.
pub(super) fn files() -> Rc<dyn FileSystem> {
    Rc::new(StdFileSystem)
}

/// Where new projects are suggested to go.
pub(super) fn projects_folder() -> PathBuf {
    let home = ["USERPROFILE", "HOME"].iter().find_map(std::env::var_os);
    let home = home.map(PathBuf::from).unwrap_or_default();
    home.join("rivet-games")
}

/// The folder that is meant by what the user typed for a new project.
pub(super) fn project_folder(typed: &str) -> PathBuf {
    typed.into()
}

/// The folder with the players: they are next to the program.
pub(super) fn players() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    program.parent().map(PathBuf::from)
}

/// Shows a web address in the browser.
pub(super) fn visit(address: &str) -> Result<(), String> {
    open(address)
}

/// Shows a project's folder in the file manager.
pub(super) fn take_folder(root: &Path) -> Result<(), String> {
    open(std::path::absolute(root).unwrap_or_default())
}

/// Gives the user a file that was made in the project. It is there already.
pub(super) fn take_file(_: &Path) -> Result<(), String> {
    Ok(())
}

/// Hands a folder or a web address to the program the desktop has for it.
fn open(what: impl AsRef<OsStr>) -> Result<(), String> {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let started = std::process::Command::new(program).arg(what).spawn();
    started.map_err(|error| format!("cannot start {program}: {error}"))?;
    Ok(())
}
