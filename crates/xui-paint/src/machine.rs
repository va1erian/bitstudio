//! What becomes of a picture's colours: the seam for a host whose pictures end
//! up on a machine with palettes of its own.
//!
//! The editor counts and shows the colours of the finished picture; a
//! [`Machine`] says what they are. Without one the editor counts the colours as
//! they are drawn ([`AsDrawn`]).

use std::collections::HashSet;

use crate::model::{Bitmap, MOST_SWATCHES, Pixel};

/// A colour of the finished picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinalColor {
    /// The colour as it will be seen.
    pub shown: Pixel,
    /// The drawn colours that become it.
    pub sources: Vec<[u8; 3]>,
}

/// The colours of a finished picture.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FinalColors {
    /// How many there are.
    pub count: usize,
    /// The first of them, as many as are worth showing.
    pub colors: Vec<FinalColor>,
    /// Which of `colors` share a palette; empty when they do not fit.
    pub palettes: Vec<Vec<usize>>,
    /// How many colours fit in one palette, if there is a limit.
    pub limit: Option<usize>,
    /// What is wrong with the colours, as a sentence.
    pub problem: Option<String>,
}

/// Where pictures end up.
pub trait Machine {
    /// The name shown to people.
    fn name(&self) -> String;

    /// The colours `picture` has there.
    fn finish(&self, picture: &Bitmap) -> FinalColors;
}

/// The colours exactly as they are drawn, with no limit.
pub struct AsDrawn;

impl Machine for AsDrawn {
    fn name(&self) -> String {
        "As drawn".to_string()
    }

    fn finish(&self, picture: &Bitmap) -> FinalColors {
        let mut seen: HashSet<[u8; 3]> = HashSet::new();
        let mut colors = Vec::new();
        for &[r, g, b, a] in picture.pixels().as_chunks::<4>().0 {
            let new = a != 0 && seen.insert([r, g, b]);
            if new && colors.len() < MOST_SWATCHES {
                colors.push(FinalColor {
                    shown: [r, g, b, 255],
                    sources: vec![[r, g, b]],
                });
            }
        }
        FinalColors {
            count: seen.len(),
            palettes: vec![(0..colors.len()).collect()],
            colors,
            limit: None,
            problem: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_are_counted_as_drawn() {
        let mut picture = Bitmap::transparent(4, 1);
        picture.put(0, 0, [9, 8, 7, 255]);
        picture.put(1, 0, [9, 8, 7, 40]);
        picture.put(2, 0, [9, 8, 6, 255]);
        let colors = AsDrawn.finish(&picture);
        assert_eq!(colors.count, 2, "alpha makes no colour of its own");
        assert_eq!(colors.colors[1].sources, [[9, 8, 6]]);
        assert_eq!(colors.palettes, [[0, 1]]);
    }
}
