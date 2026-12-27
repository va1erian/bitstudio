//! What the machines Rivet builds for make of a picture's colours.

use std::rc::Rc;

use rivet_assets::{Picture, Survey};
use rivet_mir::Target;
use xui_paint::Machine;
use xui_paint::machine::{FinalColor, FinalColors};
use xui_paint::model::Bitmap;

/// Every machine, `first` before the others.
pub(super) fn machines(first: Target) -> Vec<Rc<dyn Machine>> {
    let others = Target::FLAT.into_iter().filter(|&target| target != first);
    let all = [first].into_iter().chain(others);
    all.map(|target| Rc::new(Console(target)) as Rc<dyn Machine>)
        .collect()
}

/// A machine as the build sees it.
struct Console(Target);

impl Machine for Console {
    fn name(&self) -> String {
        self.0.title().to_string()
    }

    fn finish(&self, picture: &Bitmap) -> FinalColors {
        let picture = Picture {
            width: picture.width(),
            height: picture.height(),
            pixels: picture.pixels().as_chunks().0.to_vec(),
        };
        let survey = Survey::new(&picture, self.0);
        let color = |color: rivet_assets::ShownColor| {
            let [r, g, b] = color.rgb;
            FinalColor {
                shown: [r, g, b, 255],
                sources: color.sources,
            }
        };
        FinalColors {
            count: survey.count,
            colors: survey.colors.into_iter().map(color).collect(),
            palettes: survey.palettes,
            limit: Some(Survey::PALETTE_COLORS),
            problem: survey.problem.map(sentence),
        }
    }
}

/// `text` with a capital, as the status bar shows it.
fn sentence(text: String) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_machine_is_the_chosen_one() {
        let names = |first| -> Vec<String> {
            let machines = machines(first);
            machines.iter().map(|machine| machine.name()).collect()
        };
        assert_eq!(names(Target::Snes)[0], Target::Snes.title());
        assert_eq!(names(Target::Snes).len(), Target::FLAT.len());
    }

    #[test]
    fn colours_are_those_of_the_machine() {
        let mut picture = Bitmap::transparent(8, 8);
        picture.put(0, 0, [255, 0, 0, 255]);
        picture.put(1, 0, [250, 2, 0, 255]);
        picture.put(2, 0, [0, 0, 9, 20]);
        let colors = Console(Target::MegaDrive).finish(&picture);
        assert_eq!((colors.count, colors.limit), (1, Some(15)));
        assert_eq!(colors.colors[0].sources.len(), 2);
        assert_eq!(colors.palettes, [[0]]);
    }
}
