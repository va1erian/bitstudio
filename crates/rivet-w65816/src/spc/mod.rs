//! The sound processor's side: what is in its memory when the console starts.
//!
//! It gets everything at once, and then plays by itself: the directory of the
//! recordings, the driver, the tables, the songs and the recordings, in this order.

mod asm;
mod score;
mod tables;
#[cfg(test)]
mod tests;

use rivet_mir::assets::Assets;
use rivet_mir::footprint::{self, Area};
use rivet_mir::instruments::MAX_RECORDINGS;
use rivet_mir::score::LOWEST_NOTE;
use rivet_record::{Quality, zones};

use crate::samples::{self, Dsp, Zones};
use asm::Symbols;
pub(crate) use tables::ZONE_BYTES;

/// Where the directory of the recordings is, on a page boundary for the DSP's `DIR`
/// register, and where all that is sent begins.
const DIRECTORY: u16 = 0x0200;
/// Where the driver is and starts.
const DRIVER_AT: u16 = DIRECTORY + 4 * MAX_RECORDINGS as u16;
/// The bytes set aside for it.
const DRIVER_ROOM: u16 = 0x3C0;
/// The end of what can be loaded: the IPL ROM lies over the last 64 bytes while it
/// is (fullsnes, "SNES APU Main CPU Communication Port").
const END: u16 = 0xFFC0;
/// The size of the memory (fullsnes, "SNES APU Memory and I/O Map").
const CAPACITY: u32 = 0x1_0000;

const DRIVER: &str = concat!(
    include_str!("../runtime/driver.s"),
    include_str!("../runtime/voice.s"),
);

/// What a command is about.
const KIND_EFFECT: u16 = 1;
const KIND_SONG: u16 = 2;
const KIND_VOLUME: u16 = 3;

/// What the console has to send, and what it has to know about it.
pub(crate) struct Image {
    /// The memory from [`DIRECTORY`] on.
    pub(crate) bytes: Vec<u8>,
    /// Where the effects are, by their numbers in a program. 0 is none.
    pub(crate) effects: Vec<u16>,
    /// Where the songs are.
    pub(crate) songs: Vec<u16>,
    /// How many of the bytes are recordings.
    recordings: usize,
    /// How good those are, if there are any of instruments.
    quality: Option<Quality>,
}

impl Image {
    /// What is in the memory while the game runs.
    pub(crate) fn memory(&self) -> Area {
        let rest = usize::from(DIRECTORY) + self.bytes.len() - self.recordings;
        let parts = [
            ("Recordings of instruments", self.recordings as u32),
            ("Driver, sounds and songs", rest as u32),
        ];
        Area {
            remarks: self.quality.map_or(Vec::new(), Quality::remarks),
            ..Area::new(footprint::Memory::SoundRam, CAPACITY, parts)
        }
    }

    /// The constants of `runtime/apu.s`.
    pub(crate) fn constants(&self) -> String {
        format!(
            "SPC_BASE = {DIRECTORY}\nSPC_ENTRY = {DRIVER_AT}\nSPC_LEN = {}\n\
             KIND_EFFECT = {KIND_EFFECT}\nKIND_SONG = {KIND_SONG}\n\
             KIND_VOLUME = {KIND_VOLUME}\n",
            self.bytes.len(),
        )
    }
}

/// Memory that is being filled, from [`DIRECTORY`] on, and the names of its places.
struct Memory {
    bytes: Vec<u8>,
    symbols: Symbols,
}

impl Memory {
    /// Where the next thing goes.
    fn end(&self) -> Result<u16, String> {
        let end = usize::from(DIRECTORY) + self.bytes.len();
        let end = u16::try_from(end).ok().filter(|end| *end <= END);
        end.ok_or_else(|| "the songs and sounds do not fit in the sound memory".into())
    }

    fn put(&mut self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let at = self.end()?;
        self.symbols.insert(name.into(), at);
        self.bytes.extend(bytes);
        Ok(())
    }

    /// Writes over what is at an address.
    fn set(&mut self, at: u16, bytes: &[u8]) {
        let from = usize::from(at - DIRECTORY);
        self.bytes[from..from + bytes.len()].copy_from_slice(bytes);
    }
}

/// Puts together what the instruments, sounds and songs of a program need. Errors
/// say what there is too much of.
pub(crate) fn image(assets: &Assets) -> Result<Image, String> {
    build(assets).map(|(image, _)| image)
}

/// The image, and the zones of the instruments in it.
fn build(assets: &Assets) -> Result<(Image, Zones), String> {
    let instruments = assets.instruments.len();
    let mut memory = Memory {
        bytes: vec![0; usize::from(DRIVER_AT + DRIVER_ROOM - DIRECTORY)],
        symbols: Symbols::new(),
    };
    put_tables(&mut memory)?;
    let packed = score::pack(&assets.score, memory.end()?, &assets.ranges)?;
    memory.put("score", &packed.bytes)?;
    memory.symbols.insert("hits".into(), packed.hits);
    let firsts = memory.end()?;
    memory.put("zones_low", &vec![0; instruments])?;
    memory.put("zones_high", &vec![0; instruments])?;
    let room = usize::from(END - memory.end()?);
    let (zones, quality) = zones::<Dsp>(&assets.instruments, &assets.ranges, room)?;
    let [low, high] = put_zones(&mut memory, &zones)?;
    memory.set(firsts, &[low, high].concat());
    let before = memory.bytes.len();
    put_recordings(&mut memory, &zones)?;
    let recordings = memory.bytes.len() - before;
    let driver = asm::assemble(DRIVER, DRIVER_AT, &mut memory.symbols)?;
    if driver.len() > usize::from(DRIVER_ROOM) {
        return Err(format!("the sound driver has {} bytes", driver.len()));
    }
    memory.set(DRIVER_AT, &driver);
    let image = Image {
        bytes: memory.bytes,
        effects: packed.effects,
        songs: packed.songs,
        recordings,
        quality,
    };
    Ok((image, zones))
}

fn put_tables(memory: &mut Memory) -> Result<(), String> {
    let init = tables::dsp_init(DIRECTORY);
    let (low, high) = tables::pitches();
    memory.put("dsp_init", &init)?;
    memory.put("pitches_low", &low)?;
    memory.put("pitches_high", &high)?;
    memory.put("volumes", &tables::volumes())?;
    memory.put("swings", &tables::SWINGS)?;
    memory.put("bits", &[1, 2, 4, 8, 16, 32])?;
    memory.symbols.extend([
        ("DSP_INIT_LEN".into(), init.len() as u16),
        ("PITCH_END".into(), tables::PITCH_END),
        ("KIND_SONG".into(), KIND_SONG),
        ("KIND_VOLUME".into(), KIND_VOLUME),
        ("HOLD".into(), score::HOLD.into()),
        ("LOWEST_NOTE".into(), LOWEST_NOTE.into()),
    ]);
    Ok(())
}

/// Puts down the zones of all instruments, and returns the low and high bytes of
/// where those of each begin.
fn put_zones(memory: &mut Memory, zones: &Zones) -> Result<[Vec<u8>; 2], String> {
    let mut firsts = [Vec::new(), Vec::new()];
    let mut sample = 0;
    for zones in zones {
        let at = memory.end()?.to_le_bytes();
        firsts[0].push(at[0]);
        firsts[1].push(at[1]);
        for (number, zone) in zones.iter().enumerate() {
            // Slides may leave the notes that are written.
            let last = number + 1 == zones.len();
            let highest = if last { u16::MAX } else { zone.highest };
            memory.put("zone", &tables::zone(zone, highest, sample))?;
            sample += u8::from(zone.recording.is_some());
        }
    }
    Ok(firsts)
}

/// Puts down the recordings in the order of the zones, and what the directory says
/// of them. There is always one, for noise to play over.
fn put_recordings(memory: &mut Memory, zones: &Zones) -> Result<(), String> {
    let recordings = zones.iter().flatten().filter_map(|z| z.recording.as_ref());
    let mut samples: Vec<(Vec<u8>, usize)> = recordings.map(samples::encoded).collect();
    if samples.is_empty() {
        samples.push((samples::silence(), 0));
    }
    for (entry, (bytes, repeat)) in (DIRECTORY..DRIVER_AT).step_by(4).zip(samples) {
        let at = memory.end()?;
        memory.put("recording", &bytes)?;
        memory.set(entry, &at.to_le_bytes());
        memory.set(entry + 2, &(at + repeat as u16).to_le_bytes());
    }
    memory.end().map(|_| ())
}
