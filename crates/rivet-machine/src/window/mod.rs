//! Playing a machine in a desktop window.
//!
//! Player one: arrows, Z/X/C for A/B/C, Enter for Start. Player two: WASD and
//! 1/2/3. F5 resets; Escape quits. Setting `RIVET_AUTOCLOSE_MS` closes the
//! window by itself after that long, for smoke tests.

mod audio;
mod keys;
mod pace;
mod queue;
mod resample;
mod view;

use crate::{Machine, MachineError};
use audio::Audio;
use minifb::{Key, KeyRepeat, Window, WindowOptions};
use pace::Pacer;
use std::time::{Duration, Instant};

/// The environment variable that closes the window after some milliseconds.
const AUTOCLOSE: &str = "RIVET_AUTOCLOSE_MS";

/// Opens a resizable window `scale` times the picture's size (1 to 8) and
/// runs `machine` in it at 60 frames a second until it is closed. Without a
/// sound device it runs silent. Logged lines go to standard output.
///
/// # Errors
///
/// When the window cannot be used or the machine fails.
pub fn run_window(
    mut machine: Box<dyn Machine>,
    title: &str,
    scale: u32,
) -> Result<(), MachineError> {
    let failed = |error: minifb::Error| MachineError(format!("window: {error}"));
    let size = machine.size();
    let scale = scale.clamp(1, 8) as usize;
    let options = WindowOptions {
        resize: true,
        ..WindowOptions::default()
    };
    let (width, height) = (size.0 as usize * scale, size.1 as usize * scale);
    let mut window = Window::new(title, width, height, options).map_err(failed)?;
    // `Pacer` times the frames.
    window.set_target_fps(0);
    let sound = Audio::open();
    let deadline =
        autoclose(std::env::var(AUTOCLOSE).ok().as_deref()).map(|after| Instant::now() + after);
    let mut samples = Vec::new();
    let mut screen = Vec::new();
    let mut pacer = Pacer::new(Instant::now());
    while window.is_open()
        && !window.is_key_down(Key::Escape)
        && deadline.is_none_or(|deadline| Instant::now() < deadline)
    {
        if window.is_key_pressed(Key::F5, KeyRepeat::No) {
            machine.reset();
        }
        let outcome = machine.step(keys::pads(|key| window.is_key_down(key)));
        for line in machine.take_log() {
            println!("{line}");
        }
        outcome?;
        machine.take_audio(&mut samples);
        if let Some(sound) = &sound {
            sound.push(&samples);
        }
        samples.clear();
        // A minimised window can report no size at all.
        let (width, height) = window.get_size();
        let shown = (width.max(1), height.max(1));
        view::blit(machine.picture(), size, shown, &mut screen);
        window
            .update_with_buffer(&screen, shown.0, shown.1)
            .map_err(failed)?;
        std::thread::sleep(pacer.wait(Instant::now()));
    }
    Ok(())
}

/// How long `RIVET_AUTOCLOSE_MS` asks the window to stay open.
fn autoclose(value: Option<&str>) -> Option<Duration> {
    value?.trim().parse().ok().map(Duration::from_millis)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autoclose_wants_a_number() {
        assert_eq!(autoclose(Some(" 250 ")), Some(Duration::from_millis(250)));
        assert_eq!(autoclose(Some("soon")), None);
        assert_eq!(autoclose(None), None);
    }
}
