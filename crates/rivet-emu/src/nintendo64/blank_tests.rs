//! When a program changes the picture. That is only seen with the core itself: a [`Machine`]
//! goes on by whole pictures.

use super::*;
use rivet_compiler::{Files, Font, Options, Source, compile};
use rivet_mir::Target;

/// The half lines of a picture, and the one that the first of its lines is in
/// (`runtime/frame.s` of `rivet-n64`).
const HALF_LINES: u64 = 0x20E;
const FIRST_SEEN: u32 = 0x25;

struct NoFiles;

impl Files for NoFiles {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        Err(format!("no `{path}`"))
    }
}

/// A program that holds a note with each of its sixteen voices, as a cartridge.
fn sixteen_voices() -> Vec<u8> {
    let track = "track { instrument: organ, volume: 9, notes: \"C4 -\" }".repeat(8);
    let mut sounds = format!("music SONG {{ speed: 60, {track} }}\n");
    let mut code = String::from("on start { play_music(SONG);");
    for n in 0..8 {
        sounds +=
            &format!("sound S{n} {{ instrument: organ, volume: 9, speed: 60, notes: \"E4 -\" }}\n");
        code += &format!(" play(S{n});");
    }
    code += " }";
    let source = |name: &str, text: String| Source {
        name: name.into(),
        text,
    };
    let sources = [source("main.rv", code), source("sound.snd", sounds)];
    let options = Options {
        target: Target::Nintendo64,
        title: "Test".into(),
        entities: 16,
        font: Font::default(),
        canvas: None,
        rate: Default::default(),
        pack_pictures: false,
    };
    let program = compile(&sources, &NoFiles, &options).expect("it compiles");
    rivet_n64::build(&program).expect("it fits").bytes
}

/// On a console a picture would come apart if its place changed while it is sent.
#[test]
fn the_picture_changes_before_its_first_line_however_much_is_heard() {
    let mut console = Nintendo64::new(sixteen_voices()).expect("it starts");
    for _ in 0..60 {
        console.step([Pad(0); 2]).expect("it runs");
    }
    let system = console.system.as_mut().expect("it runs");
    let mut shown = system.bus.vi.read(vi::VI_ORIGIN);
    let mut lines = Vec::new();
    for _ in 0..20 * HALF_LINES {
        let end = system.master_ticks() + PICTURE_TICKS / HALF_LINES;
        let _ = system.run_until_exec(end);
        let now = system.bus.vi.read(vi::VI_ORIGIN);
        if now != shown {
            lines.push(system.bus.vi.read(vi::VI_V_CURRENT));
        }
        shown = now;
    }
    assert!(lines.len() > 15, "it changes {} times", lines.len());
    assert!(lines.iter().all(|line| *line < FIRST_SEEN), "{lines:?}");
}
