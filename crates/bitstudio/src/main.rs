//! `bitstudio [--project <folder>]`

// Without this Windows opens a console beside the window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let mut open = None;
    while let Some(argument) = arguments.next() {
        if argument == "--project" {
            open = arguments.next().map(PathBuf::from);
            if open.is_none() {
                eprintln!("--project needs a folder");
                return ExitCode::FAILURE;
            }
        } else {
            eprintln!("usage: bitstudio [--project <folder>]");
            return ExitCode::FAILURE;
        }
    }
    match bitstudio::run(open) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
