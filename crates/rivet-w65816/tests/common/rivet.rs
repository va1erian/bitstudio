//! Compiles Rivet source for the Super Nintendo.

// Each test binary uses its own part of this module.
#![allow(dead_code)]

use rivet_compiler::{Files, Options, Source, compile};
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
    let sources = [Source {
        name: "main.rv".into(),
        text: source.into(),
    }];
    let options = Options {
        target,
        title: "TEST".into(),
        entities: 128,
    };
    compile(&sources, &NoFiles, &options).unwrap_or_else(|problems| panic!("{problems:#?}"))
}
