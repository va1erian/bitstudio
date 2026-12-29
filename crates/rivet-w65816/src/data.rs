//! The ROM's data, as assembly blocks. Each block is placed whole in one bank.

mod stages;
mod stills;

use std::fmt::Write as _;

use rivet_mir::assets::{SpriteImage, Stream};
use rivet_mir::{Program, Target, Ty};

use crate::alloc::{Allocation, COLOURS, GLOBALS};
use crate::canvas;
use crate::codegen::table_label;
use crate::letters;
use crate::spc::Image;
use crate::streams;

/// The tiles sprites can show.
pub(crate) const SPRITE_TILES: usize = 512;

/// What a block of data is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Pictures,
    Sounds,
    Tables,
}

/// Data that is placed whole in one bank.
pub(crate) struct Block {
    pub kind: Kind,
    /// Its assembly, starting with its label.
    pub text: String,
}

fn all(kind: Kind, texts: impl IntoIterator<Item = String>) -> impl Iterator<Item = Block> {
    texts.into_iter().map(move |text| Block { kind, text })
}

/// `label:` followed by values, sixteen to a line.
fn block(label: &str, directive: &str, values: impl Iterator<Item = u32>) -> String {
    let mut out = format!("{label}:\n");
    for (i, value) in values.enumerate() {
        let start = if i % 16 == 0 { directive } else { "," };
        let _ = write!(out, "{start} {value}");
        if i % 16 == 15 {
            out.push('\n');
        }
    }
    out.push('\n');
    out
}

pub(crate) fn bytes(label: &str, data: &[u8]) -> String {
    block(label, "    .byte", data.iter().map(|&b| b.into()))
}

fn words(label: &str, data: impl Iterator<Item = u16>) -> String {
    block(label, "    .word", data.map(u32::from))
}

fn tables(program: &Program) -> impl Iterator<Item = String> + '_ {
    program.tables.iter().enumerate().map(|(i, table)| {
        let label = table_label(i);
        let low = words(&label, table.data.iter().map(|&v| v as u16));
        if table.ty == Ty::I32 {
            let high = table.data.iter().map(|&v| (v >> 16) as u16);
            low + &words(&format!("{label}_hi"), high)
        } else {
            low
        }
    })
}

/// The sprite metadata, in the layout `runtime/sprite.s` documents.
fn sprites(images: &[SpriteImage], streams: &[Stream], records: &[u16]) -> Result<String, String> {
    let mut words_out = vec![0u16; images.len() * 8];
    for (i, image) in images.iter().enumerate() {
        let pieces = image.frames.first().map_or(0, Vec::len);
        if image.frames.iter().any(|f| f.len() != pieces) {
            return Err(format!("sprite {i}: frames differ in piece count"));
        }
        // Priority 2 is in front of BG cells and behind their priority cells.
        // `upload_palette` puts the palettes of sprites into the last 4, which are those
        // that `Fade` can add light to.
        let palettes = Target::Snes.sprite_palettes();
        let palette = usize::from(image.palette);
        if !palettes.contains(&palette) {
            return Err(format!("sprite {i}: there is no palette {palette}"));
        }
        let attributes = 0x2000 | ((palette - palettes.start + 4) << 9) as u16;
        let frame_table = words_out.len();
        words_out.resize(frame_table + image.frames.len(), 0);
        for (f, frame) in image.frames.iter().enumerate() {
            words_out[frame_table + f] = (words_out.len() * 2) as u16;
            for piece in frame {
                if !(1..=2).contains(&piece.w) || piece.h != piece.w || piece.tile >= 512 {
                    return Err(format!("sprite {i}: not a Super Nintendo piece"));
                }
                words_out.extend([
                    u16::from(piece.dx),
                    u16::from(piece.dy),
                    u16::from(piece.w) * 8,
                    piece.tile | attributes,
                ]);
            }
        }
        let stream = streams.iter().find(|s| usize::from(s.image) == i);
        let shown = stream.map_or(image.frames.len(), |s| s.frames.len());
        words_out[i * 8..i * 8 + 6].copy_from_slice(&[
            image.width.into(),
            image.height.into(),
            pieces as u16,
            (frame_table * 2) as u16,
            shown as u16,
            records[i],
        ]);
        if words_out.len() > 0x7000 {
            return Err("too much sprite data".into());
        }
    }
    Ok(words("sprite_data", words_out.into_iter()))
}

/// The routine that gives globals their initial values, and the block it
/// copies arrays from.
pub(crate) fn initial_globals(program: &Program, alloc: &Allocation) -> (String, Vec<Block>) {
    let mut code = String::from("init_globals:\n");
    // What to copy to `$7E` from `GLOBALS` up and to `$7F` from the start.
    let near_len = alloc.globals_end.saturating_sub(u32::from(GLOBALS));
    let mut images = [
        vec![0u8; near_len as usize],
        vec![0u8; alloc.far_end as usize],
    ];
    let mut used = [0; 2];
    for (i, global) in program.globals.iter().enumerate() {
        let id = rivet_mir::GlobalId(i as u16);
        let at = usize::from(alloc.global(id));
        let len = usize::from(global.len.unwrap_or(1));
        let wide = global.ty == Ty::I32;
        let far = usize::from(alloc.is_far(id));
        for (j, &value) in global.init.iter().take(len).enumerate() {
            if value == 0 {
                continue;
            }
            let low = (value as u16).to_le_bytes();
            let high = ((value >> 16) as u16).to_le_bytes();
            if far == 0 && at < usize::from(GLOBALS) {
                // A scalar in the direct page.
                let value = value as u16;
                let _ = writeln!(code, "    lda #{value}\n    sta.b {at}");
                if wide {
                    let top = u16::from_le_bytes(high);
                    let _ = writeln!(code, "    lda #{top}\n    sta.b {}", at + 2);
                }
                continue;
            }
            let offset = at - if far == 0 { usize::from(GLOBALS) } else { 0 };
            let mut put = |offset: usize, word: [u8; 2]| {
                images[far][offset..offset + 2].copy_from_slice(&word);
                used[far] = used[far].max(offset + 2);
            };
            match (global.len, wide) {
                (Some(_), true) => {
                    put(offset + j * 2, low);
                    put(offset + len * 2 + j * 2, high);
                }
                (None, true) => {
                    put(offset, low);
                    put(offset + 2, high);
                }
                (_, false) => put(offset + j * 2, low),
            }
        }
    }
    let mut blocks = Vec::new();
    // `$7F` first: MVN leaves the data bank at its destination, and the code
    // needs it at `$7E`.
    for (far, label, bank, to) in [
        (1, "globals_far", "FAR", 0),
        (0, "globals_image", "WORK", GLOBALS),
    ] {
        if used[far] == 0 {
            continue;
        }
        images[far].truncate(used[far]);
        let _ = writeln!(
            code,
            "    ldx #{label} & $FFFF\n    ldy #${to:04X}\n    lda #{}\n    mvn ^{label},^{bank}",
            used[far] - 1
        );
        if far == 1 {
            code.push_str("    pea #WORK_BANKS\n    plb\n    plb\n");
        }
        blocks.extend(all(Kind::Tables, [bytes(label, &images[far])]));
    }
    code.push_str("    rtl\n");
    (code, blocks)
}

/// Every data block of the ROM, and the constants the runtime needs.
pub(crate) fn blocks(program: &Program, sound: &Image) -> Result<(String, Vec<Block>), String> {
    let assets = &program.assets;
    let lettering = &assets.lettering;
    if assets.sprites.len() > 256 {
        return Err("too many sprite images".into());
    }
    if program.tables.iter().any(|t| t.data.len() > 0x8000) {
        return Err("a table has more than 32768 elements".into());
    }
    if !assets.has_valid_lines() {
        return Err("the values for lines are too many or begin without zeros".into());
    }
    let graphics = stages::blocks(assets)?;
    let mut constants = format!(
        "SPRITE_COUNT = {}\nCGSHADOW = {COLOURS}\nCELL_COLOURS = {}\nALL_COLOURS = {}\n",
        assets.sprites.len(),
        // In bytes: those of cells, and with those of sprites behind them.
        2 * 16 * Target::Snes.cell_palettes().len(),
        2 * Target::Snes.colors(),
    );
    constants.push_str(&letters::constants(lettering)?);
    constants.push_str(&canvas::constants(assets)?);
    constants.push_str(&sound.constants());
    let streams = streams::streams(assets, usize::from(GLOBALS))?;
    constants.push_str(&streams::constants(assets, usize::from(GLOBALS)));
    // Number 0 is silence.
    let places = |label: &str, places: &[u16]| {
        words(label, std::iter::once(0).chain(places.iter().copied()))
    };
    let mut blocks = Vec::new();
    let letters = bytes("letter_pictures", &lettering.pictures);
    let sprites = sprites(&assets.sprites, &assets.streams, &streams.records)?;
    blocks.extend(all(Kind::Pictures, [letters, sprites]));
    blocks.extend(all(Kind::Pictures, streams.blocks));
    let sounds = [
        bytes("spc_blob", &sound.bytes),
        places("effect_places", &sound.effects),
        places("song_places", &sound.songs),
    ];
    blocks.extend(all(Kind::Sounds, sounds));
    // A spotlight looks there even if all its spans are alike.
    if !assets.lines.is_empty() || program.has_spotlight() {
        let lines = words("line_values", assets.lines.iter().copied());
        blocks.extend(all(Kind::Pictures, [lines]));
    }
    blocks.extend(all(Kind::Pictures, graphics));
    blocks.extend(all(Kind::Tables, tables(program)));
    Ok((constants, blocks))
}
