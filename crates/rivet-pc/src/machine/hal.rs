//! The hardware operations.

use rivet_mir::space::{Lack, Mix};
use rivet_mir::{HalOp, Kind, Target};
use rivet_raster::Part;

use super::{Display, LOG_LIMIT, State};
use crate::image::{Image, TILE_BYTES};
use crate::space::Scene;
use crate::video::{CHANNELS, Look, Span, Video, WINDOWS};
use crate::vm::HalCall;

fn index_below(value: i32, len: usize, what: &str) -> Result<usize, String> {
    usize::try_from(value)
        .ok()
        .filter(|&i| i < len)
        .ok_or_else(|| format!("there is no {what} {value}"))
}

impl State {
    /// The playfields. A program is only valid if it has what it calls for.
    fn video(&mut self) -> Result<&mut Video, String> {
        match &mut self.display {
            Display::Flat(video) => Ok(video),
            Display::Space(_) => Err("a 3D program has no playfields".into()),
        }
    }

    /// The meshes and letters, of which the same is true.
    fn scene(&mut self) -> Result<&mut Scene, String> {
        match &mut self.display {
            Display::Space(scene) => Ok(scene),
            Display::Flat(_) => Err("a 2D program has no meshes".into()),
        }
    }

    /// Performs the operation the program is waiting for, and returns whether
    /// it ended the frame.
    pub(super) fn hardware(&mut self, image: &Image, call: &HalCall) -> Result<bool, String> {
        use HalOp as H;
        let mut args = [0; HalOp::MOST_PARAMS];
        let types = call.op.params();
        let words = &self.vm.memory[call.args.at()..][..types.len()];
        // A hand-made image can leave anything in the slots; narrow each
        // argument to its type, as compiled programs already do.
        for ((arg, &ty), &word) in args.iter_mut().zip(types).zip(words) {
            *arg = ty.wrap(i64::from(word));
        }
        let [a, b, c, d, e, ..] = args;
        let result = match call.op {
            // One blank always passes: the PC never misses a frame.
            H::EndFrame => {
                if let Display::Flat(video) = &mut self.display {
                    video.finish_lines()?;
                }
                Some(1)
            }
            H::Sprite | H::SpriteOver => {
                let look = Look {
                    flip_x: e & 1 != 0,
                    flip_y: e & 2 != 0,
                    over: call.op == H::SpriteOver,
                };
                self.video()?
                    .add_sprite(&image.assets, a as usize, b as usize, (c, d), look)?;
                None
            }
            H::SetCell => {
                let layer = index_below(a, 2, "layer")?;
                self.video()?.set_cell(layer, b as u16, c as u16, d as u16);
                None
            }
            H::GetCell => {
                let layer = index_below(a, 2, "layer")?;
                Some(i32::from(self.video()?.cell(layer, b as u16, c as u16)))
            }
            H::Scroll => {
                let layer = index_below(a, 2, "layer")?;
                self.video()?.set_scroll(layer, b, c);
                None
            }
            H::SetColor => {
                self.video()?
                    .set_color(index_below(a, Target::Pc.colors(), "colour")?, b as u16);
                None
            }
            H::Fade => {
                self.video()?.set_fade(a.clamp(0, 30) as u8);
                None
            }
            H::Stage => {
                let assets = &image.assets;
                let count = assets.stages.len().max(assets.space.stages.len());
                let stage = index_below(a, count.max(1), "stage")?;
                match image.target.kind() {
                    Kind::Flat => self.video()?.load_stage(assets, stage),
                    Kind::Space => self.scene()?.load_stage(stage),
                }
                None
            }
            H::Pad => Some(i32::from(self.pads[index_below(a, 2, "player")?].buttons())),
            H::Stick => Some(i32::from(
                self.pads[index_below(a, 2, "player")?].stick_bits(),
            )),
            H::Voice => {
                let voice = index_below(a, self.synth.voices(), "voice")?;
                if d == 0 {
                    self.synth.release(voice);
                } else {
                    let instrument = index_below(b, self.synth.instruments(), "instrument")?;
                    self.synth.play(voice, instrument, c as u16, d as u8);
                }
                None
            }
            H::Sides => {
                let voice = index_below(a, self.synth.voices(), "voice")?;
                self.synth.set_sides(voice, [b as u16, c as u16]);
                None
            }
            // The front end makes the program play its notes itself here.
            H::MapLine => return Err("this machine draws no maps by itself".into()),
            H::Effect | H::Song | H::Volume => return Err("this machine plays no scores".into()),
            H::Card => return Err("this machine has no memory card".into()),
            H::Log => {
                if self.log.len() == LOG_LIMIT {
                    self.log.pop_front();
                }
                self.log.push_back(a.to_string());
                None
            }
            H::Letter => {
                self.scene()?.add_letter(a as u8, b, c);
                None
            }
            H::Transform => {
                let turn = [0, 3, 6].map(|row| [0, 1, 2].map(|n| args[row + n] as i16));
                let place = [args[9], args[10], args[11]];
                self.scene()?.meshes.transform(turn, place);
                None
            }
            H::Mesh => {
                if !self
                    .scene()?
                    .add_mesh(a as usize, b as u16, c as u16, d != 0)
                {
                    return Err(format!("there is no mesh {a}"));
                }
                None
            }
            H::Lens => {
                self.scene()?.meshes.lens(a as u16);
                None
            }
            H::Light => {
                let from = [a, b, c].map(|at| at as i16);
                self.scene()?.meshes.light(from, d as u16, e as u16);
                None
            }
            H::Lamp => {
                let at = [a, b, c].map(|at| at as i16);
                self.scene()?.meshes.lamp(at, d as u16, e as u16);
                None
            }
            H::Glow => {
                let from = [a, b, c].map(|at| at as i16);
                self.scene()?.meshes.glow(from, d as u16);
                None
            }
            H::Backdrop => {
                self.scene()?.meshes.backdrop(a as u16);
                None
            }
            H::Fog => {
                self.scene()?.meshes.fog(a as u16, b as u16);
                None
            }
            H::Picture => {
                let part = Part {
                    corner: [b, c].map(|at| at as usize),
                    size: [d, e].map(|side| side as usize),
                };
                let (at, tint) = ([args[5], args[6]], args[7] as u16);
                let mix = Mix::numbered(args[8] as u8).ok_or("there is no such mix")?;
                if !self.scene()?.add_picture(a as usize, part, at, tint, mix) {
                    return Err(format!("there is no {part:?} of texture {a}"));
                }
                None
            }
            H::Paint => {
                if !self.scene()?.paint(a as usize, [b as u16, c as u16]) {
                    return Err(format!("texture {a} that moves has no frame {b}, {c}"));
                }
                None
            }
            H::Lack => {
                let what = Lack::numbered(a as u8).ok_or("there is nothing such to lack")?;
                self.scene()?.lack(what);
                None
            }
            H::DrawLetter => {
                let letters = &image.assets.lettering;
                let tile = index_below(a, letters.tiles.into(), "tile for letters")?;
                let letter = index_below(b, letters.pictures.len() / TILE_BYTES, "letter")?;
                let offset = c.clamp(-7, 7);
                self.video()?.draw_letter(letters, tile, letter, offset);
                None
            }
            H::Lines => {
                let channel = index_below(a, CHANNELS, "channel for lines")?;
                let (y, count, from) = (b as usize, c as usize, d as usize);
                let source = image.assets.lines.get(from..from + count);
                let source = source
                    .ok_or_else(|| format!("there are no {count} values for lines from {from}"))?;
                if !self.video()?.lines(channel).write(y, source, e as u16) {
                    return Err(format!("{count} lines from {y} leave the picture"));
                }
                None
            }
            H::Spans => {
                let window = index_below(a, WINDOWS, "window")?;
                let (y, count, from) = (b as usize, c as usize, d as usize);
                // From 0 on there are no widths.
                let widths = (from != 0).then(|| image.assets.lines.get(from..from + count));
                let widths = widths.map(|widths| {
                    widths.ok_or_else(|| format!("there are no {count} widths from {from}"))
                });
                let part = Span {
                    lines: y..y + count,
                    widths: widths.transpose()?,
                    x: e,
                    within: args[5]..args[6],
                };
                self.video()?.spotlight.set(window, part)?;
                None
            }
            H::Spotlight => {
                self.video()?.spotlight.on = a != 0;
                None
            }
            H::ClearCanvas => {
                self.video()?.canvas.clear();
                None
            }
            H::CanvasEdge => {
                self.video()?.canvas.edge([(a, b), (c, d)])?;
                None
            }
            H::FillCanvas => {
                let color = index_below(a, 16, "colour")?;
                self.video()?.canvas.fill(color as u8);
                None
            }
            H::FlipCanvas => {
                let bits = index_below(a, 16, "colour")?;
                self.video()?.canvas.flip(bits as u8);
                None
            }
            H::ShowCanvas => {
                let layer = index_below(a, 2, "layer")?;
                self.video()?.canvas.show(layer, b as u16, c as u16);
                None
            }
            H::CanvasLeft => Some(self.video()?.canvas.left()),
            H::TestTurn | H::TestValue | H::TestFail => {
                return Err("only `rivet test` runs programs with tests".into());
            }
            H::ReadSave => Some(self.saved.read(a as usize)),
            H::WriteSave => {
                self.saved.write(a as usize, b as u8);
                None
            }
        };
        if let Some(result) = result {
            self.vm.memory[call.dst.at()] = result;
        }
        Ok(call.op == H::EndFrame)
    }
}
