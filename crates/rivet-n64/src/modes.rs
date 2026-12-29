//! How the drawing chip works for each kind of batch.

use rivet_mips::Item;
use rivet_mir::space::Mix;

use crate::rdp::{Blend, Colors, Modes, Palette, SYNC_PIPE, blend, combine, from};
use crate::texture::command;

/// How many commands there are for one of them.
const WORDS: usize = 3;

/// A way to draw the faces of a batch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    pub is_textured: bool,
    pub mix: Option<Mix>,
}

/// What is drawn of faces. What is added comes in two steps, because the chip begins anew at 0
/// where a sum is more than the brightest there is (parallel-rdp, `shaders/blender.h`): first
/// they take as much of the light behind them away as they bring themselves.
#[derive(Clone, Copy)]
enum Step {
    Seen(Option<Mix>),
    Dimmed,
}

impl Kind {
    /// Its number among [`commands`], without fog. With it, they are half of all farther on.
    /// The two after those of what is added are for its first step.
    pub fn number(self) -> usize {
        usize::from(Mix::number(self.mix)) * 2 + usize::from(self.is_textured)
    }
}

impl Step {
    fn all() -> impl Iterator<Item = Step> {
        let seen = [None].into_iter().chain(Mix::ALL.map(Some)).map(Step::Seen);
        seen.chain([Step::Dimmed])
    }

    fn commands(self, is_textured: bool, has_fog: bool) -> [u64; WORDS] {
        let modes = self.modes(is_textured, has_fog);
        [SYNC_PIPE, modes, self.colors(is_textured)]
    }

    /// A texture is as bright as it is where a face has half of the brightest colour.
    fn colors(self, is_textured: bool) -> u64 {
        use from::{LAST, NO_A, NO_ALPHA, NO_B, NO_C, NO_D, ONE, OTHER, SHADE, TEXTURE};
        let stays = Colors {
            a: NO_A,
            b: NO_B,
            c: NO_C,
            d: LAST,
        };
        let twice = Colors {
            a: ONE,
            b: NO_B,
            c: LAST,
            d: LAST,
        };
        let shaded = Colors {
            a: TEXTURE,
            b: NO_B,
            c: SHADE,
            d: NO_D,
        };
        let plain = Colors { d: SHADE, ..stays };
        let clear = Colors::as_clear_as;
        match (self, is_textured) {
            (Step::Seen(_), true) => combine([shaded, twice], [clear(TEXTURE), clear(LAST)]),
            (Step::Seen(_), false) => combine([plain, stays], [clear(ONE), clear(LAST)]),
            (Step::Dimmed, true) => {
                let shaded = Colors {
                    a: TEXTURE,
                    c: SHADE,
                    ..clear(NO_ALPHA)
                };
                let twice = Colors {
                    a: LAST,
                    c: OTHER,
                    ..clear(LAST)
                };
                combine([stays; 2], [shaded, twice])
            }
            (Step::Dimmed, false) => combine([stays; 2], [clear(SHADE), clear(LAST)]),
        }
    }

    /// In the first step of the chip the fog comes, and in the second what is behind. The fog
    /// of what is added has no colour, and so it only takes some of it away.
    fn modes(self, is_textured: bool, has_fog: bool) -> u64 {
        use blend::{ALL, BLACK, FOG, MEMORY, OF_FOG, OF_PIXEL, OF_SHADE, PIXEL, REST};
        let stays = Blend {
            p: PIXEL,
            a: OF_PIXEL,
            m: PIXEL,
            b: REST,
        };
        let fog = |m| Blend {
            p: PIXEL,
            a: OF_SHADE,
            m,
            b: REST,
        };
        let first = match self {
            Step::Seen(mix) if has_fog => fog(if mix == Some(Mix::Add) { BLACK } else { FOG }),
            _ => stays,
        };
        let over = |p, a, b| Blend { p, a, m: MEMORY, b };
        let second = match self {
            Step::Seen(None) => stays,
            Step::Seen(Some(Mix::Half)) => over(PIXEL, OF_FOG, REST),
            Step::Seen(Some(Mix::Add)) => over(PIXEL, OF_PIXEL, ALL),
            Step::Dimmed => over(BLACK, OF_PIXEL, REST),
        };
        let is_dimmed = matches!(self, Step::Dimmed);
        let is_mixed = !matches!(self, Step::Seen(None));
        let modes = Modes {
            is_double: true,
            palette: is_textured.then_some(if is_dimmed {
                Palette::Clear
            } else {
                Palette::Colors
            }),
            is_deep: is_textured,
            // Nothing may be brighter than what was calculated once light is added to it.
            is_dithered: !is_dimmed,
            depth: [true, !is_mixed],
            is_mixed,
            blend: [first, second],
        };
        modes.command()
    }
}

/// The commands for all kinds as `modes`, without fog and then with it.
pub fn items() -> Vec<Item> {
    let label = Item::Label("modes".into());
    let commands = commands().into_iter().flat_map(command);
    [Item::Align(8), label]
        .into_iter()
        .chain(commands)
        .collect()
}

/// Those for all kinds, without fog and then with it.
fn commands() -> Vec<u64> {
    let fogs = [false, true].into_iter();
    let all = fogs.flat_map(|has_fog| Step::all().map(move |step| (has_fog, step)));
    let both = |(has_fog, step): (bool, Step)| {
        [false, true].map(|is_textured| step.commands(is_textured, has_fog))
    };
    all.flat_map(both).flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_are_where_their_numbers_say() {
        let commands = commands();
        assert_eq!(commands.len(), 16 * WORDS);
        for mix in [None, Some(Mix::Half), Some(Mix::Add)] {
            for is_textured in [false, true] {
                let kind = Kind { is_textured, mix };
                let wanted = Step::Seen(mix).commands(is_textured, false);
                assert_eq!(commands[kind.number() * WORDS..][..WORDS], wanted);
                let wanted = Step::Seen(mix).commands(is_textured, true);
                assert_eq!(commands[(kind.number() + 8) * WORDS..][..WORDS], wanted);
            }
        }
    }
}
