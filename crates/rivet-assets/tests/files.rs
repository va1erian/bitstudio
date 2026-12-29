//! PNG and map files, well formed and hostile.

mod common;

use common::{picture, shade};
use rivet_assets::{Map, Picture};

/// The CRC of PNG chunks (PNG specification, annex D).
fn crc(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0, |crc, &b| {
        (0..8).fold(crc ^ u32::from(b), |c, _| c >> 1 ^ (0xEDB8_8320 * (c & 1)))
    })
}

/// Encodes a PNG of the given colour type and depth.
fn png_of(
    (width, height): (u32, u32),
    color: png::ColorType,
    depth: png::BitDepth,
    palette: Option<(&[u8], &[u8])>,
    data: &[u8],
) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(color);
    encoder.set_depth(depth);
    if let Some((colors, alpha)) = palette {
        encoder.set_palette(colors.to_vec());
        encoder.set_trns(alpha.to_vec());
    }
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(data).unwrap();
    writer.finish().unwrap();
    bytes
}

fn pixels(png: &[u8]) -> Vec<[u8; 4]> {
    Picture::decode_png(png).unwrap().pixels
}

#[test]
fn every_colour_type_becomes_rgba() {
    use png::BitDepth::{Eight, One, Sixteen, Two};
    use png::ColorType::{Grayscale, GrayscaleAlpha, Indexed, Rgb, Rgba};

    let gray = png_of((8, 1), Grayscale, One, None, &[0b1000_0000]);
    assert_eq!(pixels(&gray)[..2], [[255, 255, 255, 255], [0, 0, 0, 255]]);
    let gray = png_of((2, 1), Grayscale, Sixteen, None, &[0x80, 0, 0, 0]);
    assert_eq!(pixels(&gray)[0], [128, 128, 128, 255]);
    let gray = png_of((1, 1), GrayscaleAlpha, Eight, None, &[9, 7]);
    assert_eq!(pixels(&gray), [[9, 9, 9, 7]]);
    let rgb = png_of((1, 1), Rgb, Eight, None, &[1, 2, 3]);
    assert_eq!(pixels(&rgb), [[1, 2, 3, 255]]);
    let rgb = png_of((1, 1), Rgb, Sixteen, None, &[1, 0, 2, 0, 3, 0]);
    assert_eq!(pixels(&rgb), [[1, 2, 3, 255]]);
    let rgba = png_of((1, 1), Rgba, Eight, None, &[1, 2, 3, 4]);
    assert_eq!(pixels(&rgba), [[1, 2, 3, 4]]);
    let indexed = png_of(
        (2, 1),
        Indexed,
        Two,
        Some((&[10, 20, 30, 40, 50, 60], &[0])),
        &[0b0001_0000],
    );
    assert_eq!(pixels(&indexed), [[10, 20, 30, 0], [40, 50, 60, 255]]);
}

#[test]
fn a_transparent_colour_key_becomes_alpha() {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 2, 1);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_trns(vec![0, 1, 0, 2, 0, 3]);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[1, 2, 3, 4, 5, 6]).unwrap();
    writer.finish().unwrap();
    assert_eq!(pixels(&bytes), [[1, 2, 3, 0], [4, 5, 6, 255]]);
}

#[test]
fn pictures_round_trip_through_png() {
    let source = picture(24, 16, |x, y| shade(x + y));
    let png = source.encode_png().unwrap();
    assert_eq!(Picture::decode_png(&png), Ok(source));
}

#[test]
fn huge_sizes_are_refused_before_decoding() {
    let mut png = picture(1, 1, |_, _| shade(1)).encode_png().unwrap();
    // IHDR: length at 8, type at 12, width at 16, height at 20, CRC at 29.
    for side in [1025, 100_000, 0x7FFF_FFFF] {
        png[16..20].copy_from_slice(&u32::to_be_bytes(side));
        png[20..24].copy_from_slice(&u32::to_be_bytes(side));
        let sum = crc(&png[12..29]);
        png[29..33].copy_from_slice(&sum.to_be_bytes());
        let message = Picture::decode_png(&png).unwrap_err().to_string();
        assert!(message.contains("sides must be 1 to 1024"), "{message}");
    }
    let wide = png_of(
        (1025, 1),
        png::ColorType::Grayscale,
        png::BitDepth::Eight,
        None,
        &[0; 1025],
    );
    assert!(Picture::decode_png(&wide).is_err());
}

#[test]
fn damaged_pngs_never_panic() {
    let png = picture(16, 16, |x, y| shade(x * y)).encode_png().unwrap();
    for end in 0..png.len() - 12 {
        assert!(Picture::decode_png(&png[..end]).is_err(), "prefix {end}");
    }
    for at in 0..png.len() {
        for value in [0, 1, 0x7F, 0xFF, png[at] ^ 0x10] {
            let mut damaged = png.clone();
            damaged[at] = value;
            // Also with the header checksum repaired, to get past it.
            let mut repaired = damaged.clone();
            repaired[29..33].copy_from_slice(&crc(&damaged[12..29]).to_be_bytes());
            for bytes in [damaged, repaired] {
                if let Ok(picture) = Picture::decode_png(&bytes) {
                    let count = picture.width * picture.height;
                    assert_eq!(picture.pixels.len(), count as usize);
                }
            }
        }
    }
}

#[test]
fn maps_parse_with_comments_and_round_trip() {
    let text = "\u{feff}# a level\n\nmap 3 2\r\n1 . 16383 # first\n\n.  2\t3\n";
    let map = Map::parse(text).unwrap();
    assert_eq!((map.width, map.height), (3, 2));
    assert_eq!(map.cells, [1, Map::EMPTY, 16383, Map::EMPTY, 2, 3]);
    assert_eq!(
        map.to_text(),
        "# a level\n\nmap 3 2\n    1     . 16383 # first\n\n    .     2     3\n"
    );
    assert_eq!(Map::parse(&map.to_text()), Ok(map));
    let largest = Map::new(256, 256);
    assert_eq!(Map::parse(&largest.to_text()), Ok(largest));
}

#[test]
fn map_cells_are_read_and_written_by_position() {
    let mut map = Map::new(4, 2);
    assert_eq!(map.get(3, 1), Some(Map::EMPTY));
    assert!(map.set(3, 1, 7));
    assert_eq!((map.get(3, 1), map.cells[7]), (Some(7), 7));
    assert_eq!(map.get(4, 0), None);
    assert!(!map.set(0, 2, 1));
    let clamped = Map::new(u16::MAX, 0);
    assert_eq!((clamped.width, clamped.height), (1024, 1));
}

#[test]
fn map_errors_name_the_line() {
    let cases = [
        ("", "line 1: the map is empty"),
        ("\nmop 1 1", "line 2: expected `map"),
        ("map 1", "line 1: expected `map"),
        ("map 1 1 1", "line 1: expected `map"),
        ("map 0 1", "line 1: a map is 1 to 1024"),
        ("map 1 257", "line 1: a map is"),
        ("map 1025 1", "line 1: a map is"),
        ("map 99999999 1", "line 1: a map is"),
        ("map 2 1\n1", "line 2: this row has 1 cells"),
        ("map 2 1\n1 2 3", "line 2: this row has more"),
        ("map 1 1\n16384", "line 2: `16384` is not a tile number"),
        ("map 1 1\n+1", "line 2: `+1` is not"),
        ("map 1 1\n-1", "line 2: `-1` is not"),
        ("map 1 1\néééééééééééééééééééééééé", "line 2: `é"),
        ("map 1 2\n1\n# end", "line 2: the map ends after 1 of its 2"),
        (
            "map 1 1\n1\n\n2",
            "line 4: the map has more than the 1 rows",
        ),
    ];
    for (text, expected) in cases {
        let message = Map::parse(text).unwrap_err().to_string();
        assert!(message.starts_with(expected), "{text:?}: {message}");
    }
}

#[test]
fn a_tiles_comment_survives_reading_and_writing() {
    let map = Map::parse("map 2 1\n# tiles gfx/bricks.png\n1 .\n").unwrap();
    assert_eq!(map.tiles.as_deref(), Some("gfx/bricks.png"));
    let text = map.to_text();
    assert_eq!(text.lines().nth(1), Some("# tiles gfx/bricks.png"));
    assert_eq!(Map::parse(&text), Ok(map));

    // It may stand above the header, with Windows separators.
    let map = Map::parse("# tiles gfx\\a.png\nmap 1 1\n.\n").unwrap();
    assert_eq!(map.tiles.as_deref(), Some("gfx/a.png"));

    // A path that leaves the project is only a comment, as is one among rows.
    for text in [
        "map 1 1\n# tiles ../a.png\n.\n",
        "map 1 1\n# tiles C:/a.png\n.\n",
        "map 1 1\n# tiles /a.png\n.\n",
        "map 1 2\n.\n# tiles a.png\n.\n",
    ] {
        assert_eq!(Map::parse(text).unwrap().tiles, None, "{text:?}");
    }
}

#[test]
fn comments_survive_reading_and_writing() {
    let text = "# Level one\n\nmap 2 3  # small\n# tiles gfx/a.png\n# the sky\n\
                . . # empty\n\n# the ground\n1 2\t# grass\n3 4\n# the end\n";
    let map = Map::parse(text).unwrap();
    assert_eq!(map.tiles.as_deref(), Some("gfx/a.png"));
    assert_eq!(map.to_text(), text);

    // What stood with a row goes only when the row does.
    let mut cut = Map::new(2, 1);
    cut.cells.copy_from_slice(&map.cells[..2]);
    cut.tiles = map.tiles.clone();
    cut.notes = map.notes.resized(1);
    assert_eq!(
        cut.to_text(),
        "# Level one\n\nmap 2 1  # small\n# tiles gfx/a.png\n# the sky\n. . # empty\n# the end\n"
    );
}
