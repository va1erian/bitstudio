//! Running a machine without a window: scripted input in, screenshots, sound
//! and log lines out.

use crate::script::Script;
use crate::{Machine, MachineError, picture_png, wav_bytes};
use std::path::{Path, PathBuf};

/// A picture to save during a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screenshot {
    /// The frame, counting from 0; the picture is taken after it ran.
    pub frame: u32,
    /// Where to write the PNG file. Its directory must exist.
    pub path: PathBuf,
}

/// What a run does.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// How many frames to run.
    pub frames: u32,
    /// The buttons held in each frame.
    pub script: Script,
    /// The pictures to save.
    pub screenshots: Vec<Screenshot>,
    /// Where to write the sound of the whole run as a WAV file.
    pub wav: Option<PathBuf>,
}

/// What a finished run produced.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The frames run.
    pub frames: u32,
    /// The lines the program logged.
    pub log: Vec<String>,
    /// The stereo samples written to the WAV file; 0 without one.
    pub audio_samples: usize,
}

/// Runs `machine` for `options.frames` frames from its current state.
///
/// The log is collected at the end of the run, so after an error the caller
/// finds it in [`Machine::take_log`]. Screenshots of frames that ran before
/// the error have been written.
///
/// # Errors
///
/// When a screenshot is asked of a frame outside the run, the machine fails,
/// or a file cannot be written.
pub fn run(machine: &mut dyn Machine, options: &Options) -> Result<Report, MachineError> {
    if let Some(shot) = options
        .screenshots
        .iter()
        .find(|s| s.frame >= options.frames)
    {
        return Err(MachineError(format!(
            "screenshot of frame {} in a run of {} frames",
            shot.frame, options.frames
        )));
    }
    let mut audio = Vec::new();
    for frame in 0..options.frames {
        machine
            .step(options.script.pads(frame))
            .map_err(|error| MachineError(format!("frame {frame}: {error}")))?;
        for shot in options.screenshots.iter().filter(|s| s.frame == frame) {
            write(&shot.path, &picture_png(machine)?)?;
        }
        machine.take_audio(&mut audio);
        if options.wav.is_none() {
            audio.clear();
        }
    }
    if let Some(path) = &options.wav {
        write(path, &wav_bytes(&audio))?;
    }
    Ok(Report {
        frames: options.frames,
        log: machine.take_log(),
        audio_samples: audio.len(),
    })
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), MachineError> {
    std::fs::write(path, bytes)
        .map_err(|error| MachineError(format!("cannot write {}: {error}", path.display())))
}
