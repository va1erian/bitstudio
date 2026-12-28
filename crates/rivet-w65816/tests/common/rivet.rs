//! Compiles Rivet source for the Super Nintendo.

// Each test binary uses its own part of this module.
#![allow(dead_code)]

use rivet_compiler::{Files, Font, Options, Source, compile};
use rivet_mir::{Program, Target};

struct NoFiles;

impl Files for NoFiles {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        Err(format!("no file {path}"))
    }
}

/// The files of a folder.
struct Folder(&'static str);

impl Files for Folder {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        std::fs::read(format!("{}/{path}", self.0)).map_err(|e| e.to_string())
    }
}

/// The same, for a program with pictures and maps from `folder`.
pub fn with_files(source: &str, folder: &'static str) -> Program {
    build(
        &[("main.rv", source)],
        &Folder(folder),
        Target::Snes,
        Font::default(),
    )
}

pub fn program(source: &str) -> Program {
    program_for(source, Target::Snes)
}

pub fn program_for(source: &str, target: Target) -> Program {
    with_font(source, target, Font::default())
}

/// A program with the declarations of a sound file beside its code.
pub fn with_sounds(sounds: &str, source: &str, target: Target) -> Program {
    build(
        &[("main.rv", source), ("sound.snd", sounds)],
        &NoFiles,
        target,
        Font::default(),
    )
}

/// The same, for a program that writes letters of their own width.
pub fn with_font(source: &str, target: Target, font: Font) -> Program {
    build(&[("main.rv", source)], &NoFiles, target, font)
}

fn build(files: &[(&str, &str)], assets: &dyn Files, target: Target, font: Font) -> Program {
    let source = |&(name, text): &(&str, &str)| Source {
        name: name.into(),
        text: text.into(),
    };
    let sources: Vec<Source> = files.iter().map(source).collect();
    let options = Options {
        target,
        title: "TEST".into(),
        entities: 128,
        font,
        canvas: None,
        rate: Default::default(),
        pack_pictures: false,
    };
    compile(&sources, assets, &options).unwrap_or_else(|problems| panic!("{problems:#?}"))
}
