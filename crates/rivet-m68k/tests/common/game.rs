//! Compiles an example game from its folder.

use std::path::{Path, PathBuf};

use rivet_compiler::{Files, Options, Source, compile};
use rivet_mir::{Program, Target};

struct Folder(PathBuf);

impl Files for Folder {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        std::fs::read(self.0.join(path)).map_err(|e| e.to_string())
    }
}

/// The program in `examples/<name>`, whose manifest is not read.
pub fn example(name: &str, target: Target, entities: u16) -> Program {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let folder = Folder(root.join(name));
    let mut sources: Vec<Source> = std::fs::read_dir(folder.0.join("src"))
        .expect("the game's sources")
        .map(|entry| {
            let path = entry.expect("a readable folder").path();
            Source {
                name: format!("src/{}", path.file_name().unwrap().to_string_lossy()),
                text: std::fs::read_to_string(path).expect("a source"),
            }
        })
        .collect();
    sources.sort_by_key(|s| (s.name != "src/main.rv", s.name.clone()));
    let options = Options {
        target,
        title: name.into(),
        entities,
        font: Default::default(),
        canvas: None,
        rate: Default::default(),
        pack_pictures: false,
    };
    compile(&sources, &folder, &options).unwrap_or_else(|p| panic!("{p:#?}"))
}
