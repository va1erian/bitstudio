//! Compiles small programs and runs them on the reference interpreter.

mod assets;
mod boards;
mod computed;
mod computed_checks;
mod computed_taken;
mod debug;
mod declarations;
mod errors;
mod figures;
mod inline;
mod instruments;
mod lacks;
mod lamps;
mod levels;
mod limits;
mod listing;
mod meshes;
mod mixing;
mod names;
mod raster;
mod review;
mod rooms;
mod sampled;
mod saved;
mod scripts;
mod sound_files;
mod space;
mod space_sounds;
mod spotlight;
mod stages;
mod structs;
mod tables;
mod things;
mod unused;
mod values;
mod vectors;
mod world;

use rivet_assets::Picture;
use rivet_mir::interp::{Hal, Interp};
use rivet_mir::{HalOp, Program, Target};
use rivet_syntax::Diagnostic;

use crate::{Files, Font, Options, Source, compile};

/// A face with a picture on it, and one without.
const SQUARE: &str = "texture skin a.png
point a -1 1 0
point b 1 1 0
point c 1 -1 0
point d -1 -1 0
face a:0,0 b:32,0 c:32,8 d:0,8 texture=skin
face d c b a #00ff00
";

/// One face of the same, as other programs write it.
const BOX: &str = "mtllib box.mtl
v -1 1 0
v -1 -1 0
v 1 -1 0
v 1 1 0
vt 0 1
vt 0 0
vt 1 0
vt 1 1
usemtl skin
f 1/1 2/2 3/3 4/4
";

/// A project with one picture, one map and two recordings.
struct Project;

impl Files for Project {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        match path {
            "a.png" => {
                let pixels = (0..256).map(|i| [if i % 3 == 0 { 255 } else { 0 }, 0, 0, 255]);
                let picture = Picture {
                    width: 32,
                    height: 8,
                    pixels: pixels.collect(),
                };
                picture.encode_png().map_err(|e| e.to_string())
            }
            "a.map" => Ok(b"map 3 2\n0 1 .\n2 . 3\n".to_vec()),
            "square.mesh" => Ok(SQUARE.into()),
            "mirrored.mesh" => {
                let [square, mirrored] = [":0,0 b:32,0 c:32,8 d:0,8", ":32,8 b:0,8 c:0,0 d:32,0"];
                Ok(SQUARE.replace(square, mirrored).into())
            }
            "water.mesh" => {
                let square = SQUARE.replace("a.png", "a.png 8 4 5");
                Ok(square.replace("32", "8").replace(",8", ",4").into())
            }
            "models/box.obj" => Ok(BOX.into()),
            "models/box.mtl" => Ok(b"newmtl skin\nKd 1 1 1\nmap_Kd ../a.png\n".to_vec()),
            "lost.obj" => Ok(b"\nmtllib gone.mtl\n".to_vec()),
            "wrong.obj" => Ok(b"mtllib lost.mesh\nmtllib wrong.mtl\n".to_vec()),
            "wrong.mtl" => Ok(b"newmtl a\nKd red\n".to_vec()),
            "line.mesh" => Ok(b"point a 0 0 0\nface a a a\n".to_vec()),
            "lost.mesh" => Ok(b"\ntexture skin gone.png\n".to_vec()),
            "tone.wav" => Ok(sampled::tone().to_bytes()),
            "bad.wav" => Ok(b"RIFF????WAVE".to_vec()),
            _ => Err("no such file".into()),
        }
    }
}

fn options(target: Target) -> Options {
    Options {
        target,
        title: "Test".into(),
        entities: 16,
        font: Font::default(),
        canvas: None,
        rate: Default::default(),
        pack_pictures: false,
    }
}

fn try_with(source: &str, options: &Options) -> Result<Program, Vec<Diagnostic>> {
    let sources = [Source {
        name: "main.rv".into(),
        text: source.into(),
    }];
    compile(&sources, &Project, options)
}

fn try_compile(source: &str, target: Target) -> Result<Program, Vec<Diagnostic>> {
    try_with(source, &options(target))
}

/// The sources of a program with a sound file beside its code.
fn with_sounds(sounds: &str, code: &str) -> [Source; 2] {
    let source = |name: &str, text: &str| Source {
        name: name.into(),
        text: text.into(),
    };
    [source("main.rv", code), source("sound.snd", sounds)]
}

fn try_sounds(sounds: &str, code: &str, target: Target) -> Result<Program, Vec<Diagnostic>> {
    compile(&with_sounds(sounds, code), &Project, &options(target))
}

fn sound_messages(sounds: &str, code: &str) -> Vec<String> {
    let problems = try_sounds(sounds, code, Target::Pc).expect_err("it has a problem");
    problems.into_iter().map(|p| p.message).collect()
}

fn compiled(source: &str) -> Program {
    try_compile(source, Target::Pc).unwrap_or_else(|problems| panic!("{problems:#?}"))
}

/// Records what a program does for a number of frames.
#[derive(Default)]
struct Recorder {
    frames: u32,
    logs: Vec<i32>,
    calls: Vec<(HalOp, Vec<i32>)>,
    /// The buttons held in each frame.
    pads: Vec<u16>,
    frame: usize,
}

impl Hal for Recorder {
    fn call(&mut self, op: HalOp, args: &[i32]) -> Option<i32> {
        match op {
            HalOp::EndFrame => {
                self.frame += 1;
                self.frames = self.frames.checked_sub(1)?;
                return Some(1);
            }
            HalOp::Pad if args[0] == 0 => {
                return Some(self.pads.get(self.frame - 1).copied().unwrap_or(0).into());
            }
            HalOp::Log => self.logs.push(args[0]),
            _ => self.calls.push((op, args.to_vec())),
        }
        Some(0)
    }
}

fn run_with(source: &str, frames: u32, pads: &[u16]) -> Recorder {
    run(&compiled(source), frames, pads)
}

fn run(program: &Program, frames: u32, pads: &[u16]) -> Recorder {
    let recorder = Recorder {
        frames,
        pads: pads.to_vec(),
        ..Recorder::default()
    };
    let mut interp = Interp::new(program, recorder);
    assert_eq!(
        interp.call(program.entry, &[]),
        None,
        "a program never returns"
    );
    interp.hal
}

/// What `on start { body }` logs, with some declarations before it.
fn logs(declarations: &str, body: &str) -> Vec<i32> {
    run_with(&format!("{declarations}\non start {{ {body} }}"), 0, &[]).logs
}

fn messages(source: &str) -> Vec<String> {
    let problems = try_compile(source, Target::Pc).expect_err("it has a problem");
    problems.into_iter().map(|p| p.message).collect()
}
