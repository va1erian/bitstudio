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

pub fn program(source: &str) -> Program {
    program_for(source, Target::Snes)
}

pub fn program_for(source: &str, target: Target) -> Program {
    with_font(source, target, Font::default())
}

/// The same, for a program that writes letters of their own width.
pub fn with_font(source: &str, target: Target, font: Font) -> Program {
    let sources = [Source {
        name: "main.rv".into(),
        text: source.into(),
    }];
    let options = Options {
        target,
        title: "TEST".into(),
        entities: 128,
        font,
        canvas: None,
    };
    compile(&sources, &NoFiles, &options).unwrap_or_else(|problems| panic!("{problems:#?}"))
}
