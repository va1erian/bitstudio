//! A compiled game, traced: every hardware operation the machine code asks for
//! must be the one the reference interpreter asks for, with the same
//! arguments, frame after frame.

mod common;

use std::collections::HashMap;

use common::Machine;
use rivet_compiler::{Canvas, Files, Font, Ink, Options, Source, compile};
use rivet_mir::interp::{Hal, Interp};
use rivet_mir::{HalOp, Program, Target, Ty};

const SOURCE: &str = r#"
let DOT = image("dot.png", 8, 8);

struct Vel { x: fix = 0.75, y: fix = -0.5 }

let mut score: i32 = 0;
let mut angle: u8 = 0;

fn bounced(who: Entity);

on start {
    front.text(1, 1, "SCORE");
    for i in 0..24 {
        spawn(
            Pos { x: random(300) as fix, y: random(200) as fix },
            Sprite { image: DOT },
            Vel { x: (i as fix) * 0.375 - 3.0, y: 1.0 + (random(8) as fix) / 3.0 },
        );
    }
}

system move_all {
    for (e: Entity, pos: mut Pos, vel: mut Vel) {
        pos.x += vel.x;
        pos.y += vel.y * 1.5;
        if pos.x < 0.0 || pos.x > 312.0 {
            vel.x = -vel.x;
            bounced(e);
        }
        if pos.y < 0.0 || pos.y > 216.0 {
            vel.y = -vel.y;
            bounced(e);
        }
    }
}

system show {
    angle += 3;
    back.scroll((sin(angle) * 40.0) as i16, (cos(angle) * 40.0) as i16);
    front.number(7, 1, score, 6);
    front.write_number(angle as i16 & 7, 3, score);
    canvas.clear();
    canvas.camera(angle, 20, 9.5);
    canvas.row(0, 2, -0.75, 0.5, 0.0, 1.5, 0.25, 0.5);
    canvas.point(2, 0.25, -3.5, 1.0);
    canvas.face(0, 1, 2, 2, 1);
    canvas.wire(1, 0, 2);
    back.canvas(4, 5);
    log(score * 1000003 / 7);
    log(score % 10);
}

on bounced(who) {
    score += 7 * (who[Pos].x as i32 + 1);
    play(PING);
}
"#;

const SOUNDS: &str =
    "sound PING { instrument: lead, volume: 11, speed: 3, decay: 1, notes: \"E5 B5\" }";

const FRAMES: u32 = 120;

struct Dot;

impl Files for Dot {
    fn read(&self, _path: &str) -> Result<Vec<u8>, String> {
        rivet_machine::encode_png(8, 8, &[255; 256]).map_err(|e| e.to_string())
    }
}

type Trace = Vec<(HalOp, Vec<i32>)>;

#[derive(Default)]
struct Recorder {
    frames: u32,
    trace: Trace,
    /// The playfields: what a cell shows decides which tile a letter gets.
    cells: HashMap<[i32; 3], i32>,
}

impl Hal for Recorder {
    fn call(&mut self, op: HalOp, args: &[i32]) -> Option<i32> {
        // The console has no log.
        if op != HalOp::Log {
            self.trace.push((op, args.to_vec()));
        }
        match op {
            HalOp::EndFrame => {}
            HalOp::SetCell => {
                self.cells.insert(cell(args), args[3]);
                return Some(0);
            }
            HalOp::GetCell => return Some(self.cells.get(&cell(args)).copied().unwrap_or(0)),
            _ => return Some(0),
        }
        self.frames += 1;
        (self.frames < FRAMES).then_some(1)
    }
}

/// The cell a position means; positions wrap.
fn cell(args: &[i32]) -> [i32; 3] {
    [args[0], args[1] & 63, args[2] & 31]
}

fn routine(op: HalOp) -> &'static str {
    match op {
        HalOp::EndFrame => "hal_end_frame",
        HalOp::Sprite => "hal_sprite",
        HalOp::SpriteOver => "hal_sprite_over",
        HalOp::SetCell => "hal_set_cell",
        HalOp::GetCell => "hal_get_cell",
        HalOp::Scroll => "hal_scroll",
        HalOp::SetColor => "hal_set_color",
        HalOp::Fade => "hal_fade",
        HalOp::Stage => "hal_stage",
        HalOp::Pad => "hal_pad",
        HalOp::Voice => "hal_voice",
        HalOp::Lines => "hal_lines",
        // Not on this console, or not in the program.
        HalOp::Log
        | HalOp::Effect
        | HalOp::Song
        | HalOp::Volume
        | HalOp::ReadSave
        | HalOp::WriteSave => "",
        HalOp::MapLine
        | HalOp::Letter
        | HalOp::Transform
        | HalOp::Mesh
        | HalOp::Lens
        | HalOp::Light
        | HalOp::Backdrop
        | HalOp::Fog
        | HalOp::Picture
        | HalOp::Paint
        | HalOp::Lamp
        | HalOp::Glow
        | HalOp::Sides
        | HalOp::Spans
        | HalOp::Spotlight
        | HalOp::Stick
        | HalOp::Lack
        | HalOp::Card
        | HalOp::TestTurn
        | HalOp::TestValue
        | HalOp::TestFail => "",
        HalOp::DrawLetter => "hal_draw_letter",
        HalOp::ClearCanvas => "hal_clear_canvas",
        HalOp::CanvasEdge => "hal_canvas_edge",
        HalOp::FillCanvas => "hal_fill_canvas",
        HalOp::FlipCanvas => "hal_flip_canvas",
        HalOp::ShowCanvas => "hal_show_canvas",
        HalOp::CanvasLeft => "hal_canvas_left",
    }
}

const OPS: [HalOp; 17] = [
    HalOp::EndFrame,
    HalOp::Sprite,
    HalOp::SetCell,
    HalOp::GetCell,
    HalOp::Scroll,
    HalOp::SetColor,
    HalOp::Fade,
    HalOp::Stage,
    HalOp::Pad,
    HalOp::Voice,
    HalOp::DrawLetter,
    HalOp::ClearCanvas,
    HalOp::CanvasEdge,
    HalOp::FillCanvas,
    HalOp::FlipCanvas,
    HalOp::ShowCanvas,
    HalOp::CanvasLeft,
];

fn build(entities: u16) -> Program {
    let source = |name: &str, text: &str| Source {
        name: name.into(),
        text: text.into(),
    };
    let sources = [source("game.rv", SOURCE), source("game.snd", SOUNDS)];
    let options = Options {
        target: Target::MegaDrive,
        title: "Trace".into(),
        entities,
        font: Font {
            file: None,
            letters: Some(20),
        },
        canvas: Some(Canvas {
            width: 32,
            height: 24,
            inks: vec![Ink([255, 0, 0]), Ink([0, 0, 255])],
        }),
        rate: Default::default(),
        pack_pictures: false,
    };
    compile(&sources, &Dot, &options).unwrap_or_else(|p| panic!("{p:#?}"))
}

#[test]
fn a_game_asks_the_hardware_what_the_interpreter_does() {
    let program = build(32);
    let mut interp = Interp::new(&program, Recorder::default());
    assert_eq!(interp.call(program.entry, &[]), None);
    let expected = interp.hal.trace;

    let rom = rivet_m68k::build(&program).unwrap_or_else(|e| panic!("{e}"));
    let mut machine = Machine::new(&rom);
    machine.bus.io = true;
    machine.call("sound_init");
    machine.call("game_init");
    let entries: Vec<(u32, HalOp)> = OPS
        .iter()
        .map(|&op| (rom.symbols[routine(op)], op))
        .collect();
    let mut trace = Trace::new();
    machine.run("game_entry", |pc, bus| {
        if let Some(&(_, op)) = entries.iter().find(|e| e.0 == pc) {
            let args = op.params().iter().enumerate().map(|(i, &ty)| {
                let word = bus.read(0x00FF_8000 + 2 * i as u32, 2) as u16;
                match ty {
                    Ty::I16 => i32::from(word as i16),
                    _ => i32::from(word),
                }
            });
            trace.push((op, args.collect()));
        }
        trace.len() < expected.len()
    });
    for (i, (actual, expected)) in trace.iter().zip(&expected).enumerate() {
        assert_eq!(actual, expected, "operation {i} of {}", trace.len());
    }
    assert_eq!(trace.len(), expected.len());
    for wanted in [HalOp::Voice, HalOp::DrawLetter, HalOp::FillCanvas] {
        assert!(trace.iter().any(|(op, _)| *op == wanted));
    }
    for (i, values) in interp.globals.iter().enumerate() {
        let name = &program.globals[i].name;
        assert_eq!(
            &machine.global(&program, i),
            values,
            "global {i} {name}\n{program}"
        );
    }
}
