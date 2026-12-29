//! Writing the little-endian file format.

use rivet_mir::Kind;
use rivet_mir::assets::{Assets, Canvas, SpriteImage, Stream};
use rivet_mir::instruments::{FmPatch, Operator, Sample, Timbre};

use super::{Image, MAGIC, VERSION};

#[derive(Default)]
pub(super) struct Writer(Vec<u8>);

impl Writer {
    pub(super) fn u8(&mut self, v: u8) {
        self.0.push(v);
    }

    pub(super) fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    /// Writes a length. Validated images are far below 4 GiB.
    fn count(&mut self, len: usize) {
        self.u32(len as u32);
    }

    pub(super) fn bytes(&mut self, v: &[u8]) {
        self.count(v.len());
        self.0.extend_from_slice(v);
    }

    pub(super) fn list<T>(&mut self, items: &[T], mut item: impl FnMut(&mut Writer, &T)) {
        self.count(items.len());
        for value in items {
            item(self, value);
        }
    }

    fn assets(&mut self, assets: &Assets) {
        self.bytes(&assets.tiles);
        self.list(&assets.palette, |w, &c| w.u16(c));
        self.list(&assets.stages, |w, stage| {
            w.list(&stage.palette, |w, &c| w.u16(c));
            w.list(&stage.tiles, |w, load| {
                for part in [load.from, load.to, load.count] {
                    w.u16(part);
                }
            });
            // No picture has 0 rows.
            w.u8(stage.still.as_ref().map_or(0, |still| still.rows));
            if let Some(still) = &stage.still {
                w.bytes(&still.pixels);
            }
        });
        self.list(&assets.sprites, Writer::sprite);
        self.bytes(&assets.streamed);
        self.list(&assets.streams, Writer::stream);
        self.bytes(&assets.lettering.pictures);
        self.u8(assets.lettering.palette);
        self.u16(assets.lettering.first);
        self.u16(assets.lettering.tiles);
        let Canvas {
            width,
            height,
            first,
            palette,
        } = assets.canvas;
        for part in [width, height, first, palette] {
            self.u16(part);
        }
        self.list(&assets.instruments, Writer::instrument);
        self.list(&assets.lines, |w, &line| w.u16(line));
    }

    pub(super) fn instrument(&mut self, instrument: &Timbre) {
        match instrument {
            Timbre::Noise => self.u8(0),
            Timbre::Patch(patch) => self.patch(patch),
            Timbre::Sample(sample) => self.sample(sample),
        }
    }

    fn sample(&mut self, sample: &Sample) {
        self.u8(2);
        self.u32(sample.rate);
        self.u16(sample.root);
        self.u8(sample.release);
        // One more, so that 0 stands for none.
        self.u32(sample.repeat.map_or(0, |from| from + 1));
        self.list(&sample.samples, |w, &s| w.u16(s as u16));
    }

    fn patch(&mut self, patch: &FmPatch) {
        for byte in [1, patch.algorithm, patch.feedback] {
            self.u8(byte);
        }
        for operator in &patch.operators {
            self.operator(operator);
        }
    }

    fn operator(&mut self, o: &Operator) {
        let detune = o.detune.to_le_bytes()[0];
        for byte in [
            o.attack, o.decay, o.sustain, o.fade, o.release, o.level, o.multiple, detune, o.scaling,
        ] {
            self.u8(byte);
        }
    }

    fn stream(&mut self, stream: &Stream) {
        self.u8(stream.image);
        self.bytes(stream.name.as_bytes());
        for word in 0..4 {
            self.u32((stream.stages >> (32 * word)) as u32);
        }
        self.list(&stream.frames, |w, &frame| w.u16(frame));
    }

    fn sprite(&mut self, sprite: &SpriteImage) {
        self.u8(sprite.width);
        self.u8(sprite.height);
        self.u8(sprite.palette);
        self.list(&sprite.frames, |w, frame| {
            w.list(frame, |w, piece| {
                for byte in [piece.dx, piece.dy, piece.w, piece.h] {
                    w.u8(byte);
                }
                w.u16(piece.tile);
            });
        });
    }
}

impl Image {
    /// The contents of the `.rvx` file for this program.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::default();
        let magic = MAGIC.iter().find(|(target, _)| *target == self.target);
        w.0.extend(magic.iter().flat_map(|(_, magic)| magic));
        w.u16(VERSION);
        w.bytes(self.title.as_bytes());
        w.list(&self.files, |w, f| w.bytes(f.as_bytes()));
        w.u32(self.memory_len);
        w.u32(self.entry);
        w.list(&self.init, |w, &v| w.u32(v as u32));
        w.list(&self.code, |w, op| {
            let (code, words) = op.encode();
            w.u8(code);
            for word in words {
                w.u32(word);
            }
        });
        w.list(&self.regions, |w, region| {
            w.bytes(region.name.as_bytes());
            w.u32(region.base);
            w.u32(region.len);
        });
        w.list(&self.funcs, |w, func| {
            w.bytes(func.name.as_bytes());
            w.u32(func.entry);
        });
        w.list(&self.messages, |w, m| w.bytes(m.as_bytes()));
        w.list(&self.lines, |w, entry| {
            w.u32(entry.pc);
            w.u16(entry.at.file);
            w.u32(entry.at.line);
        });
        match self.target.kind() {
            Kind::Flat => w.assets(&self.assets),
            Kind::Space => w.space(&self.assets),
        }
        w.0
    }
}
