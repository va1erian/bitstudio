//! The ROM's data, as assembly blocks. Each block is placed whole in one bank.

use std::fmt::Write as _;

use rivet_mir::assets::SpriteImage;
use rivet_mir::{Program, Ty};

use crate::alloc::{Allocation, GLOBALS};
use crate::codegen::table_label;
use crate::sound;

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

fn bytes(label: &str, data: &[u8]) -> String {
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
fn sprites(images: &[SpriteImage]) -> Result<String, String> {
    let mut words_out = vec![0u16; images.len() * 6];
    for (i, image) in images.iter().enumerate() {
        let pieces = image.frames.first().map_or(0, Vec::len);
        if image.frames.iter().any(|f| f.len() != pieces) {
            return Err(format!("sprite {i}: frames differ in piece count"));
        }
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
                    piece.tile,
                ]);
            }
        }
        // Priority 2 is in front of BG cells and behind their priority cells.
        let attributes = 0x2000 | u16::from(image.palette & 3) << 9;
        words_out[i * 6..i * 6 + 6].copy_from_slice(&[
            image.width.into(),
            image.height.into(),
            attributes,
            pieces as u16,
            (frame_table * 2) as u16,
            image.frames.len() as u16,
        ]);
        if words_out.len() > 0x7000 {
            return Err("too much sprite data".into());
        }
    }
    Ok(words("sprite_data", words_out.into_iter()))
}

/// The routine that gives globals their initial values, and the block it
/// copies arrays from.
pub(crate) fn initial_globals(program: &Program, alloc: &Allocation) -> (String, String) {
    let mut code = String::from("init_globals:\n");
    let mut image = vec![0u8; alloc.globals_end.saturating_sub(u32::from(GLOBALS)) as usize];
    let mut used = 0;
    for (i, global) in program.globals.iter().enumerate() {
        let at = usize::from(alloc.global(rivet_mir::GlobalId(i as u16)));
        let len = usize::from(global.len.unwrap_or(1));
        let wide = global.ty == Ty::I32;
        for (j, &value) in global.init.iter().take(len).enumerate() {
            if value == 0 {
                continue;
            }
            let low = (value as u16).to_le_bytes();
            let high = ((value >> 16) as u16).to_le_bytes();
            if at < usize::from(GLOBALS) {
                // A scalar in the direct page.
                let value = value as u16;
                let _ = writeln!(code, "    lda #{value}\n    sta.b {at}");
                if wide {
                    let top = u16::from_le_bytes(high);
                    let _ = writeln!(code, "    lda #{top}\n    sta.b {}", at + 2);
                }
                continue;
            }
            let offset = at - usize::from(GLOBALS);
            let mut put = |offset: usize, word: [u8; 2]| {
                image[offset..offset + 2].copy_from_slice(&word);
                used = used.max(offset + 2);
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
    let mut blocks = String::new();
    if used > 0 {
        image.truncate(used);
        let _ = writeln!(
            code,
            "    ldx #globals_image & $FFFF\n    ldy #${GLOBALS:04X}\n    lda #{}\n    mvn ^globals_image,$7E",
            used - 1
        );
        // MVN leaves the data bank at $7E, where it already is.
        blocks = bytes("globals_image", &image);
    }
    code.push_str("    rtl\n");
    (code, blocks)
}

/// Every data block of the ROM, and the constants the runtime needs.
pub(crate) fn blocks(program: &Program) -> Result<(String, Vec<String>), String> {
    let assets = &program.assets;
    if !assets.tiles.len().is_multiple_of(32) || assets.tiles.len() > 0x8000 {
        return Err("background tiles must be whole and at most 1024".into());
    }
    if !assets.sprite_tiles.len().is_multiple_of(32) || assets.sprite_tiles.len() > 0x4000 {
        return Err("sprite tiles must be whole and at most 512".into());
    }
    if assets.palette.len() > 64 || assets.sprites.len() > 256 {
        return Err("too many colours or sprite images".into());
    }
    if program.tables.iter().any(|t| t.data.len() > 0x8000) {
        return Err("a table has more than 32768 elements".into());
    }
    let mut palette = assets.palette.clone();
    palette.resize(64, 0);
    let spc = crate::spc::blob()?;
    let init = sound::dsp_init();
    let constants = format!(
        "TILES_LEN = {}\nSPRITE_TILES_LEN = {}\nSPRITE_COUNT = {}\nSPC_LEN = {}\nDSP_INIT_LEN = {}\n",
        assets.tiles.len(),
        assets.sprite_tiles.len(),
        assets.sprites.len(),
        spc.len(),
        init.len() * 2,
    );
    let mut blocks = vec![
        bytes("tiles", &assets.tiles),
        bytes("sprite_tiles", &assets.sprite_tiles),
        words("palette_data", palette.into_iter()),
        sprites(&assets.sprites)?,
        bytes("spc_blob", &spc),
        words("dsp_init", init.into_iter()),
        words("pitch_table", sound::pitches().into_iter()),
        words("volume_table", sound::VOLUMES.into_iter()),
    ];
    blocks.extend(tables(program));
    Ok((constants, blocks))
}
