//! Reading the file format from untrusted bytes. This module checks the shape;
//! `validate` checks the meaning.

use rivet_mir::assets::{
    Assets, Canvas, Lettering, Load, Piece, SpriteImage, Stage, Still, Stream,
};
use rivet_mir::census::Census;
use rivet_mir::instruments::{FmPatch, Operator, Sample, Timbre};
use rivet_mir::score::Score;
use rivet_mir::space::Space;
use rivet_mir::{Kind, SourceLine};

use super::{FuncInfo, Image, ImageError, LineEntry, MAGIC, Region, VERSION};
use crate::op::{OPERANDS, Op};

pub(super) struct Reader<'a>(&'a [u8]);

pub(super) type Result<T> = std::result::Result<T, ImageError>;

fn truncated() -> ImageError {
    ImageError("the file is truncated".into())
}

impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(len).ok_or_else(truncated)?;
        self.0 = rest;
        Ok(head)
    }

    pub(super) fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut out = [0; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    pub(super) fn u8(&mut self) -> Result<u8> {
        Ok(self.array::<1>()?[0])
    }

    pub(super) fn u16(&mut self) -> Result<u16> {
        self.array().map(u16::from_le_bytes)
    }

    fn u32(&mut self) -> Result<u32> {
        self.array().map(u32::from_le_bytes)
    }

    /// A list length, rejected when the rest of the file cannot hold that many
    /// items, so that a bad length never causes a large allocation.
    fn count(&mut self, item_size: usize) -> Result<usize> {
        let count = self.u32()? as usize;
        if count.saturating_mul(item_size) > self.0.len() {
            return Err(truncated());
        }
        Ok(count)
    }

    pub(super) fn list<T>(
        &mut self,
        item_size: usize,
        mut item: impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<Vec<T>> {
        let count = self.count(item_size)?;
        (0..count).map(|_| item(self)).collect()
    }

    pub(super) fn bytes(&mut self) -> Result<Vec<u8>> {
        let len = self.count(1)?;
        self.take(len).map(<[u8]>::to_vec)
    }

    fn string(&mut self) -> Result<String> {
        let len = self.count(1)?;
        let text = std::str::from_utf8(self.take(len)?);
        let text = text.map_err(|_| ImageError("a name is not UTF-8".into()))?;
        Ok(text.to_owned())
    }

    fn op(&mut self) -> Result<Op> {
        let code = self.u8()?;
        let mut words = [0; OPERANDS];
        for word in &mut words {
            *word = self.u32()?;
        }
        Op::decode(code, words).ok_or_else(|| ImageError(format!("bad instruction {code}")))
    }

    fn assets(&mut self) -> Result<Assets> {
        Ok(Assets {
            tiles: self.bytes()?,
            packed: false,
            sprite_tiles: Vec::new(),
            palette: self.list(2, Reader::u16)?,
            stages: self.list(9, Reader::stage)?,
            sprites: self.list(7, Reader::sprite)?,
            streamed: self.bytes()?,
            streams: self.list(17, Reader::stream)?,
            lettering: self.lettering()?,
            canvas: self.canvas()?,
            instruments: self.list(1, Reader::instrument)?,
            ranges: Vec::new(),
            score: Score::default(),
            lines: self.list(2, Reader::u16)?,
            // Only consoles read maps by themselves.
            maps: None,
            census: Census::default(),
            space: Space::default(),
        })
    }

    pub(super) fn instrument(&mut self) -> Result<Timbre> {
        match self.u8()? {
            0 => Ok(Timbre::Noise),
            1 => Ok(Timbre::Patch(FmPatch {
                algorithm: self.u8()?,
                feedback: self.u8()?,
                operators: [
                    self.operator()?,
                    self.operator()?,
                    self.operator()?,
                    self.operator()?,
                ],
            })),
            2 => Ok(Timbre::Sample(Sample {
                rate: self.u32()?,
                root: self.u16()?,
                release: self.u8()?,
                repeat: self.u32()?.checked_sub(1),
                samples: self.list(2, |r| Ok(r.u16()? as i16))?.into(),
            })),
            kind => Err(ImageError(format!("bad instrument {kind}"))),
        }
    }

    fn operator(&mut self) -> Result<Operator> {
        let [
            attack,
            decay,
            sustain,
            fade,
            release,
            level,
            multiple,
            detune,
            scaling,
        ] = self.array()?;
        Ok(Operator {
            attack,
            decay,
            sustain,
            fade,
            release,
            level,
            multiple,
            detune: i8::from_le_bytes([detune]),
            scaling,
        })
    }

    fn lettering(&mut self) -> Result<Lettering> {
        Ok(Lettering {
            pictures: self.bytes()?,
            palette: self.u8()?,
            first: self.u16()?,
            tiles: self.u16()?,
            layer: None,
            tightest: None,
        })
    }

    fn canvas(&mut self) -> Result<Canvas> {
        Ok(Canvas {
            width: self.u16()?,
            height: self.u16()?,
            first: self.u16()?,
            palette: self.u16()?,
        })
    }

    fn stage(&mut self) -> Result<Stage> {
        Ok(Stage {
            palette: self.list(2, Reader::u16)?,
            tiles: self.list(6, |r| {
                let (from, to, count) = (r.u16()?, r.u16()?, r.u16()?);
                Ok(Load { from, to, count })
            })?,
            sprite_tiles: Vec::new(),
            still: self.still()?,
        })
    }

    fn still(&mut self) -> Result<Option<Still>> {
        Ok(match self.u8()? {
            0 => None,
            rows => Some(Still {
                rows,
                colors: Vec::new(),
                pixels: self.bytes()?,
            }),
        })
    }

    fn stream(&mut self) -> Result<Stream> {
        Ok(Stream {
            image: self.u8()?,
            name: self.string()?,
            stages: self.stages()?,
            frames: self.list(2, Reader::u16)?,
        })
    }

    /// A bit for each stage, the first the lowest.
    fn stages(&mut self) -> Result<u128> {
        let mut stages = 0;
        for word in 0..4 {
            stages |= u128::from(self.u32()?) << (32 * word);
        }
        Ok(stages)
    }

    fn sprite(&mut self) -> Result<SpriteImage> {
        Ok(SpriteImage {
            width: self.u8()?,
            height: self.u8()?,
            palette: self.u8()?,
            frames: self.list(4, |r| r.list(6, Reader::piece))?,
        })
    }

    fn piece(&mut self) -> Result<Piece> {
        let [dx, dy, w, h] = self.array()?;
        let tile = self.u16()?;
        Ok(Piece { dx, dy, w, h, tile })
    }
}

impl Image {
    /// Reads a `.rvx` file.
    ///
    /// # Errors
    ///
    /// When the bytes are not a program this version understands, or the
    /// program is inconsistent.
    pub fn from_bytes(bytes: &[u8]) -> Result<Image> {
        let mut r = Reader(bytes);
        let found = r.array::<4>()?;
        let known = MAGIC.iter().find(|(_, magic)| *magic == found);
        let &(target, _) = known.ok_or_else(|| ImageError("not a Rivet program".into()))?;
        let version = r.u16()?;
        if version != VERSION {
            return Err(ImageError(format!(
                "program format {version} is not supported (this is {VERSION})"
            )));
        }
        let title = r.string()?;
        let files = r.list(4, Reader::string)?;
        let memory_len = r.u32()?;
        let entry = r.u32()?;
        let image = Image {
            target,
            title,
            files,
            memory_len,
            entry,
            init: r.list(4, |r| Ok(r.u32()? as i32))?,
            code: r.list(1 + 4 * OPERANDS, Reader::op)?,
            regions: r.list(12, |r| {
                let name = r.string()?;
                let (base, len) = (r.u32()?, r.u32()?);
                Ok(Region { name, base, len })
            })?,
            funcs: r.list(8, |r| {
                let name = r.string()?;
                Ok(FuncInfo {
                    name,
                    entry: r.u32()?,
                })
            })?,
            messages: r.list(4, Reader::string)?,
            lines: r.list(10, |r| {
                let pc = r.u32()?;
                let (file, line) = (r.u16()?, r.u32()?);
                Ok(LineEntry {
                    pc,
                    at: SourceLine { file, line },
                })
            })?,
            assets: match target.kind() {
                Kind::Flat => r.assets()?,
                Kind::Space => r.space()?,
            },
        };
        if !r.0.is_empty() {
            return Err(ImageError("unexpected data after the program".into()));
        }
        image.validate()?;
        Ok(image)
    }
}
