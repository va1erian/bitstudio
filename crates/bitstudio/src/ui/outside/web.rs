//! What lies outside the window in a web page: the browser, which can download and
//! upload. The files are the page's own, see `rivet_files::tree`.

use super::msg::Msg;
use bitstudio_page::{archive, choose, download, visit as open};
use rivet_files::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use xui::Ui;
use xui::widget::{Entry, FileSystem};

/// Where the projects are. The page stores what is in it.
const PROJECTS: &str = "/projects";
/// Where the page puts the players.
const PLAYERS: &str = "/players";

/// Whether there are other programs, such as emulators, to open a file in.
pub(super) const PROGRAMS: bool = false;

/// The files that dialogs show.
pub(super) fn files() -> Rc<dyn FileSystem> {
    Rc::new(PageFiles)
}

struct PageFiles;

impl FileSystem for PageFiles {
    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>> {
        let entries = fs::read_dir(folder)?.map(|entry| {
            let entry = entry?;
            let data = fs::metadata(folder.join(entry.file_name()))?;
            Ok(Entry {
                name: entry.file_name(),
                is_dir: data.is_dir(),
                size: data.is_file().then(|| data.len()),
                modified: data.modified().ok(),
            })
        });
        entries.collect()
    }

    fn is_dir(&self, path: &Path) -> bool {
        rivet_files::is_folder(path)
    }

    fn exists(&self, path: &Path) -> bool {
        rivet_files::exists(path)
    }

    fn home(&self) -> Option<PathBuf> {
        Some(projects_folder())
    }

    fn roots(&self) -> Vec<PathBuf> {
        vec![projects_folder()]
    }
}

/// Where new projects are suggested to go.
pub(super) fn projects_folder() -> PathBuf {
    PROJECTS.into()
}

/// The folder that is meant by what the user typed for a new project: always one among
/// the projects, as no other is stored.
pub(super) fn project_folder(typed: &str) -> PathBuf {
    let typed = typed.replace('\\', "/");
    let named = Path::new(&typed)
        .components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(Path::new(name)),
            _ => None,
        });
    let named: PathBuf = named.collect();
    let inside = named.strip_prefix("projects").unwrap_or(&named);
    projects_folder().join(inside)
}

/// The folder with the players.
pub(super) fn players() -> Option<PathBuf> {
    Some(PLAYERS.into())
}

/// Shows a web address in a tab of its own.
pub(super) fn visit(address: &str) -> Result<(), String> {
    open(address)
}

/// Downloads a project, without what was built of it.
pub(super) fn take_folder(root: &Path) -> Result<(), String> {
    let packed = archive::pack(root, &|path| path != Path::new("build"))?;
    download(&format!("{}.zip", name_of(root)), &packed)
}

/// Gives the user a file that was made in the project: downloads it. The sheet of a disc is
/// worth nothing without the image that it names, so the two come packed.
pub(super) fn take_file(path: &Path) -> Result<(), String> {
    if path.extension().is_some_and(|end| end == "cue") {
        let folder = path.parent().ok_or("the disc is in no folder")?;
        let parts = [path.to_owned(), path.with_extension("bin")];
        let is_part = |file: &Path| parts.contains(&folder.join(file));
        let packed = archive::pack(folder, &is_part)?;
        return download(&name_of(&path.with_extension("zip")), &packed);
    }
    let bytes = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    download(&name_of(path), &bytes)
}

fn name_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

/// Lets the user choose an archive of a project, and opens what is in it.
pub(super) fn upload(ui: &Ui<Msg>) -> Result<(), String> {
    let proxy = ui.proxy();
    choose(".zip", move |name, bytes| {
        let _ = proxy.send(match unpacked(&name, &bytes) {
            Ok(root) => Msg::Open(root),
            Err(problem) => Msg::Notice(format!("Cannot open {name}\n{problem}")),
        });
    })
}

/// Unpacks a project into a folder of its own, and says which one is the project's.
fn unpacked(name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let name = name.strip_suffix(".zip").unwrap_or(name).trim();
    // The name comes from outside: only one folder may come of it.
    let name = Path::new(name).file_name().unwrap_or("project".as_ref());
    let folder = free(&projects_folder().join(name));
    archive::unpack(bytes, &folder)?;
    let root = project_in(&folder);
    root.ok_or_else(|| {
        let _ = fs::remove_dir_all(&folder);
        "There is no rivet.toml in it.".into()
    })
}

/// `path`, or with a number after it if there is such a folder already.
fn free(path: &Path) -> PathBuf {
    let numbered = |number: u32| path.with_file_name(format!("{}-{number}", name_of(path)));
    let mut all = std::iter::once(path.to_owned()).chain((2..).map(numbered));
    all.find(|path| !rivet_files::exists(path))
        .unwrap_or_default()
}

/// Archives often hold one folder with everything in it.
fn project_in(folder: &Path) -> Option<PathBuf> {
    let has_manifest = |folder: &Path| rivet_files::is_file(&folder.join("rivet.toml"));
    if has_manifest(folder) {
        return Some(folder.to_owned());
    }
    let inside = fs::read_dir(folder).ok()?.flatten();
    let mut inside = inside.map(|entry| folder.join(entry.file_name()));
    inside.find(|folder| has_manifest(folder))
}
