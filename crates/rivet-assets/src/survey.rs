//! What a machine makes of one picture's colours, for an editor to show while
//! the picture is being drawn.

use std::collections::{HashMap, HashSet};

use rivet_mir::Target;

use crate::Picture;
use crate::groups::divide;
use crate::sheet::{Indexed, PALETTE_COLORS, screen_colors};

/// A colour as a machine shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownColor {
    /// What is seen on the machine.
    pub rgb: [u8; 3],
    /// The colours of the picture that become this one, in order of
    /// appearance.
    pub sources: Vec<[u8; 3]>,
}

/// The colours of a picture on one machine.
///
/// It is made by the same steps as a build, but of this picture alone: a build
/// shares the palettes between all pictures of a program.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Survey {
    /// How many different colours the picture has on the machine.
    pub count: usize,
    /// The first of them in order of appearance, at most as many as a screen
    /// can have.
    pub colors: Vec<ShownColor>,
    /// Which of `colors` each palette holds after its transparent entry; empty
    /// when they do not fit.
    pub palettes: Vec<Vec<usize>>,
    /// Why the picture does not fit in the machine's palettes.
    pub problem: Option<String>,
}

impl Survey {
    /// How many colours a palette holds besides transparency.
    pub const PALETTE_COLORS: usize = PALETTE_COLORS;

    /// Looks at the colours of `picture` on `target`.
    pub fn new(picture: &Picture, target: Target) -> Survey {
        let (count, colors) = shown_colors(picture, target);
        let mut survey = Survey {
            count,
            colors,
            ..Survey::default()
        };
        match palettes(picture, target) {
            Ok(palettes) => survey.palettes = palettes,
            Err(problem) => survey.problem = Some(problem),
        }
        survey
    }
}

/// How many colours `picture` has on `target`, and the first of them.
fn shown_colors(picture: &Picture, target: Target) -> (usize, Vec<ShownColor>) {
    let mut position: HashMap<u16, usize> = HashMap::new();
    let mut seen: HashSet<[u8; 3]> = HashSet::new();
    let mut colors: Vec<ShownColor> = Vec::new();
    for &[r, g, b, a] in &picture.pixels {
        // The build draws the line between solid and see-through here too.
        if a < 128 || !seen.insert([r, g, b]) {
            continue;
        }
        let native = target.color([r, g, b]);
        let next = position.len();
        let at = *position.entry(native).or_insert(next);
        if at == colors.len() && at < screen_colors(target) {
            colors.push(ShownColor {
                rgb: target.shown(native),
                sources: Vec::new(),
            });
        }
        if let Some(color) = colors.get_mut(at) {
            color.sources.push([r, g, b]);
        }
    }
    (position.len(), colors)
}

fn palettes(picture: &Picture, target: Target) -> Result<Vec<Vec<usize>>, String> {
    let image = Indexed::new("the picture", picture, target, screen_colors(target))
        .map_err(|error| error.to_string())?;
    let whole_tiles = picture.width.is_multiple_of(8) && picture.height.is_multiple_of(8);
    if image.colors.len() > PALETTE_COLORS && !whole_tiles {
        return Err(format!(
            "{} colours need more than one palette, which takes a picture with sides \
             that are multiples of 8",
            image.colors.len()
        ));
    }
    let groups = divide("the picture", &image, target).map_err(|error| error.to_string())?;
    let most = target.cell_palettes().len();
    if groups.colors.len() > most {
        return Err(format!(
            "the tiles need {} palettes; there are {most}",
            groups.colors.len()
        ));
    }
    let places = |group: Vec<u8>| group.iter().map(|&n| usize::from(n) - 1).collect();
    Ok(groups.colors.into_iter().map(places).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(width: u32, pixels: Vec<[u8; 4]>) -> Picture {
        let height = pixels.len() as u32 / width;
        Picture {
            width,
            height,
            pixels,
        }
    }

    /// The shade `n` of a ramp whose steps every machine tells apart.
    fn shade(n: u32) -> [u8; 4] {
        let level = |n: u32| [0, 87, 144, 206][n as usize % 4];
        [level(n), level(n / 4), level(n / 16), 255]
    }

    #[test]
    fn close_shades_become_one_colour() {
        let see_through = [9, 9, 9, 127];
        let pixels = vec![
            [255, 0, 0, 255],
            [250, 3, 0, 255],
            see_through,
            [0, 0, 0, 128],
        ];
        let survey = Survey::new(&picture(2, pixels), Target::MegaDrive);
        assert_eq!(survey.count, 2);
        assert_eq!(survey.palettes, [vec![0, 1]]);
        assert_eq!(survey.colors[0].rgb, [255, 0, 0]);
        assert_eq!(survey.colors[0].sources, [[255, 0, 0], [250, 3, 0]]);
        assert_eq!(survey.problem, None);
    }

    #[test]
    fn many_colours_are_divided_by_tile() {
        // Two tiles of 12 colours each.
        let pixels = |x: u32, y: u32| shade(x / 8 * 12 + (y * 8 + x % 8) % 12);
        let sheet = |width: u32, height: u32| {
            let at = (0..height).flat_map(|y| (0..width).map(move |x| pixels(x, y)));
            picture(width, at.collect())
        };
        let survey = Survey::new(&sheet(16, 8), Target::Snes);
        assert_eq!(survey.count, 24);
        assert_eq!(survey.palettes.len(), 2);
        assert!(survey.palettes.iter().all(|palette| palette.len() == 12));
        let odd = Survey::new(&sheet(16, 9), Target::Snes);
        assert!(odd.problem.unwrap().contains("multiples of 8"));
        assert!(odd.palettes.is_empty());
    }

    #[test]
    fn what_does_not_fit_is_a_problem_and_still_counted() {
        let one_tile = Survey::new(&picture(8, (0..64).map(shade).collect()), Target::MegaDrive);
        assert_eq!(one_tile.count, 64);
        assert_eq!(one_tile.colors.len(), 60);
        assert!(one_tile.problem.unwrap().contains("64 different colours"));
        let full = (0..64).map(|n| shade(n % 20)).collect();
        let crowded = Survey::new(&picture(8, full), Target::Pc);
        assert!(crowded.problem.unwrap().contains("tile 0 uses 20 colours"));
        let nothing = Survey::new(&picture(8, vec![[0; 4]; 64]), Target::Pc);
        assert_eq!((nothing.count, nothing.problem), (0, None));
    }
}
