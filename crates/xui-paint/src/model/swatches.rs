//! The palette one paints with: an ordered list of opaque colours, and its
//! file format, GIMP's `.gpl`, which most pixel art programs read.
//!
//! A file is a `GIMP Palette` line, optional `Name:` and `Columns:` lines, `#`
//! comments, then one `R G B name` line for each colour.

use super::Pixel;

/// The most colours a palette holds: four hardware palettes of sixteen.
pub const MOST_SWATCHES: usize = 64;

/// The first line of the file format.
const MAGIC: &str = "GIMP Palette";

/// The colours a new editor offers, eight to a row: the 16 classic paint
/// colours first, then tints and extra hues.
pub const DEFAULT_SWATCHES: [Pixel; 32] = [
    [0, 0, 0, 255],
    [128, 128, 128, 255],
    [128, 0, 0, 255],
    [255, 0, 0, 255],
    [255, 128, 0, 255],
    [255, 255, 0, 255],
    [0, 128, 0, 255],
    [0, 255, 0, 255],
    [0, 128, 128, 255],
    [0, 255, 255, 255],
    [0, 0, 255, 255],
    [0, 0, 128, 255],
    [128, 0, 128, 255],
    [255, 0, 255, 255],
    [128, 64, 0, 255],
    [255, 255, 255, 255],
    [64, 64, 64, 255],
    [192, 192, 192, 255],
    [255, 160, 192, 255],
    [255, 128, 128, 255],
    [255, 204, 0, 255],
    [255, 255, 128, 255],
    [128, 255, 128, 255],
    [160, 255, 208, 255],
    [128, 200, 255, 255],
    [128, 128, 255, 255],
    [75, 0, 130, 255],
    [200, 160, 255, 255],
    [160, 64, 255, 255],
    [255, 128, 192, 255],
    [210, 180, 140, 255],
    [64, 32, 0, 255],
];

/// An ordered set of at most [`MOST_SWATCHES`] opaque colours.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swatches(Vec<Pixel>);

impl Default for Swatches {
    fn default() -> Swatches {
        Swatches(DEFAULT_SWATCHES.to_vec())
    }
}

impl Swatches {
    /// The first [`MOST_SWATCHES`] different colours of `colors`, made opaque.
    pub fn new(colors: impl IntoIterator<Item = Pixel>) -> Swatches {
        let mut swatches = Swatches(Vec::new());
        for color in colors {
            swatches.add(color);
        }
        swatches
    }

    /// The colours in order.
    pub fn colors(&self) -> &[Pixel] {
        &self.0
    }

    /// Whether another colour fits.
    pub fn has_room(&self) -> bool {
        self.0.len() < MOST_SWATCHES
    }

    /// Adds `color` at the end; `false` if it is there already or the palette
    /// is full.
    pub fn add(&mut self, color: Pixel) -> bool {
        let color = opaque(color);
        let fits = self.has_room() && !self.0.contains(&color);
        if fits {
            self.0.push(color);
        }
        fits
    }

    /// Changes the colour at `index`.
    pub fn set(&mut self, index: usize, color: Pixel) {
        if let Some(swatch) = self.0.get_mut(index) {
            *swatch = opaque(color);
        }
    }

    /// Takes the colour at `index` out.
    pub fn remove(&mut self, index: usize) {
        if index < self.0.len() {
            self.0.remove(index);
        }
    }

    /// The colour that looks most like `pixel`, with `pixel`'s own alpha.
    pub fn nearest(&self, pixel: Pixel) -> Pixel {
        // Green counts most and blue least, roughly as the eye weighs them.
        let distance = |color: &Pixel| {
            let part = |c: usize, weight: i32| {
                let apart = i32::from(color[c]) - i32::from(pixel[c]);
                weight * apart * apart
            };
            part(0, 3) + part(1, 4) + part(2, 2)
        };
        match self.0.iter().min_by_key(|color| distance(color)) {
            Some(&[r, g, b, _]) => [r, g, b, pixel[3]],
            None => pixel,
        }
    }

    /// The palette as a `.gpl` file called `name`.
    pub fn to_gpl(&self, name: &str) -> String {
        let name: String = name.chars().filter(|c| !c.is_control()).collect();
        let mut text = format!("{MAGIC}\nName: {name}\nColumns: 8\n#\n");
        for [r, g, b, _] in &self.0 {
            text.push_str(&format!("{r:3} {g:3} {b:3}\t#{r:02X}{g:02X}{b:02X}\n"));
        }
        text
    }

    /// Reads a `.gpl` file. An error names the line it is on.
    pub fn from_gpl(text: &str) -> Result<Swatches, String> {
        let mut lines = text.trim_start_matches('\u{feff}').lines().zip(1..);
        if lines.next().is_none_or(|(line, _)| line.trim() != MAGIC) {
            return Err(format!("line 1: a palette file starts with \"{MAGIC}\""));
        }
        let mut colors = Vec::new();
        for (line, number) in lines {
            let line = line.trim();
            let header = line.starts_with("Name:") || line.starts_with("Columns:");
            if line.is_empty() || line.starts_with('#') || header {
                continue;
            }
            colors.push(
                color_of(line).ok_or_else(|| {
                    format!("line {number}: expected three numbers from 0 to 255")
                })?,
            );
        }
        if colors.is_empty() {
            return Err("the palette has no colours".to_string());
        }
        Ok(Swatches::new(colors))
    }
}

fn opaque([r, g, b, _]: Pixel) -> Pixel {
    [r, g, b, 255]
}

/// The colour on a line of a palette file.
fn color_of(line: &str) -> Option<Pixel> {
    let mut parts = line.split_whitespace().map(|part| part.parse::<u8>().ok());
    let mut part = || parts.next().flatten();
    Some([part()?, part()?, part()?, 255])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_palette_has_different_opaque_colours() {
        assert_eq!(Swatches::new(DEFAULT_SWATCHES), Swatches::default());
        assert_eq!(DEFAULT_SWATCHES[0], [0, 0, 0, 255], "black first");
        assert_eq!(
            DEFAULT_SWATCHES[15], [255; 4],
            "white closes the classic 16"
        );
    }

    #[test]
    fn a_palette_holds_each_colour_once_and_only_so_many() {
        let mut swatches = Swatches::new([[1, 2, 3, 0], [1, 2, 3, 255], [4, 5, 6, 255]]);
        assert_eq!(swatches.colors(), [[1, 2, 3, 255], [4, 5, 6, 255]]);
        assert!(!swatches.add([4, 5, 6, 9]));
        swatches.remove(0);
        swatches.remove(7);
        swatches.set(0, [7, 7, 7, 0]);
        swatches.set(7, [9, 9, 9, 0]);
        assert_eq!(swatches.colors(), [[7, 7, 7, 255]]);
        let full = Swatches::new((0..=255).map(|n| [n, 0, 0, 255]));
        assert_eq!(full.colors().len(), MOST_SWATCHES);
        assert!(!full.has_room());
    }

    #[test]
    fn the_nearest_colour_keeps_the_alpha() {
        let swatches = Swatches::new([[0, 0, 0, 255], [250, 0, 0, 255]]);
        assert_eq!(swatches.nearest([200, 30, 30, 90]), [250, 0, 0, 90]);
        assert_eq!(swatches.nearest([20, 30, 30, 255]), [0, 0, 0, 255]);
        let none = Swatches::new([]);
        assert_eq!(none.nearest([1, 2, 3, 4]), [1, 2, 3, 4]);
    }

    #[test]
    fn a_saved_palette_reads_back() {
        let swatches = Swatches::default();
        let text = swatches.to_gpl("forest\nnight");
        assert!(text.starts_with("GIMP Palette\nName: forestnight\n"));
        assert_eq!(Swatches::from_gpl(&text), Ok(swatches));
        let other = "GIMP Palette\r\n# made elsewhere\r\n\r\n 12 0 255 Deep  blue\r\n";
        let read = Swatches::from_gpl(other).unwrap();
        assert_eq!(read.colors(), [[12, 0, 255, 255]]);
    }

    #[test]
    fn a_bad_palette_file_is_refused_with_its_line() {
        for (text, error) in [
            ("", "line 1: "),
            ("JASC-PAL\n0100\n", "line 1: "),
            ("GIMP Palette\n1 2 3\n1 2 300\n", "line 3: "),
            ("GIMP Palette\n1 2\n", "line 2: "),
            ("GIMP Palette\nName: x\n#\n", "the palette has no colours"),
        ] {
            let refused = Swatches::from_gpl(text).unwrap_err();
            assert!(refused.starts_with(error), "{text:?}: {refused}");
        }
    }
}
