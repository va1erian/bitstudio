//! Writes `shots/font.png`: the font sheet and sample lines, four times as big.

use rivet_assets::{Picture, font};

const SCALE: usize = 4;
const SAMPLES: [&str; 3] = [
    "SCORE 0123456789  LIVES 3",
    "THE QUICK BROWN FOX JUMPS!",
    "Pack my box with jugs; gyp?",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sheet = font();
    let width = SAMPLES.iter().map(|s| s.len() * 8).max().unwrap_or(0) + 8;
    let height = sheet.height as usize + SAMPLES.len() * 10 + 16;
    let mut canvas = vec![[72, 120, 168, 255]; width * height];
    let mut blit = |tile: usize, left: usize, top: usize| {
        for y in 0..8 {
            for x in 0..8 {
                let at = (tile / 16 * 8 + y) * sheet.width as usize + tile % 16 * 8 + x;
                if sheet.pixels[at][3] != 0 {
                    canvas[(top + y) * width + left + x] = sheet.pixels[at];
                }
            }
        }
    };
    for tile in 0..96 {
        blit(tile, 4 + tile % 16 * 8, 4 + tile / 16 * 8);
    }
    for (line, text) in SAMPLES.iter().enumerate() {
        for (column, byte) in text.bytes().enumerate() {
            let top = sheet.height as usize + 10 + line * 10;
            blit(usize::from(byte - 32), 4 + column * 8, top);
        }
    }
    let pixels = (0..height * SCALE)
        .flat_map(|y| (0..width * SCALE).map(move |x| (x, y)))
        .map(|(x, y)| canvas[y / SCALE * width + x / SCALE])
        .collect();
    let picture = Picture {
        width: (width * SCALE) as u32,
        height: (height * SCALE) as u32,
        pixels,
    };
    std::fs::create_dir_all("shots")?;
    std::fs::write("shots/font.png", picture.encode_png()?)?;
    Ok(())
}
