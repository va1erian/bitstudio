//! Which four palettes a Mega Drive shows a picture best with, and which of them, in what
//! light, each tile has.

use rivet_mir::Target;

use super::Tile;
use super::colors::{Choice, Rgb, distance, few_for_many, nearest};
use super::dither::seen;
use super::shades::{Light, Palette, choices, levels, parts, shown};
use crate::sheet::PALETTE_COLORS;

/// Palettes the machine has, for all it shows.
const PALETTES: usize = Target::MegaDrive.cell_palettes().end;

/// A sprite is 4 tiles wide and 2 high: small enough to be where it is needed, and large
/// enough that the most sprites there can be cover all that memory has room for.
pub(super) const PIECE: (usize, usize) = (4, 2);

/// How often tiles choose palettes and palettes then follow their tiles.
const ROUNDS: usize = 14;
/// From this one on, some tiles have sprites. Before, the palettes are still too far from
/// what they will be.
const FIRST_WITH_SPRITES: usize = 4;
/// In the last ones, tiles choose by what they look like mixed, which takes longer.
const ROUNDS_SEEN: usize = 3;
/// How often the four middles of tiles that are alike move, before there are palettes.
const FIRST_ROUNDS: usize = 10;

/// The colours that are not the picture's to choose.
pub(super) type Fixed = [[Option<[u8; 3]>; PALETTE_COLORS]; PALETTES];

/// How a tile is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Look {
    pub palette: usize,
    pub light: Light,
}

/// How a picture is shown.
pub(super) struct Plan {
    pub palettes: [Palette; PALETTES],
    pub looks: Vec<Look>,
    /// Where sprites are, in pieces row by row.
    pub pieces: Vec<usize>,
}

/// A picture cut into tiles, of which there are `columns` in a row.
pub(super) struct Tiles<'a> {
    pub columns: usize,
    pub all: &'a [Tile],
}

impl Tiles<'_> {
    fn pieces(&self) -> usize {
        let rows = self.all.len() / self.columns;
        self.columns / PIECE.0 * rows.div_ceil(PIECE.1)
    }

    /// The tiles below a piece. One in an odd last row has only the upper ones.
    fn below(&self, piece: usize) -> impl Iterator<Item = usize> {
        let (x, y) = self.corner(piece);
        let rows = (y..y + PIECE.1).map(move |row| row * self.columns + x);
        let tiles = rows.flat_map(|first| first..first + PIECE.0);
        tiles.filter(|&tile| tile < self.all.len())
    }

    /// The column and row of a piece's first tile.
    pub fn corner(&self, piece: usize) -> (usize, usize) {
        let across = self.columns / PIECE.0;
        (piece % across * PIECE.0, piece / across * PIECE.1)
    }
}

/// What the colours of the four palettes are in each light.
struct Offers(Vec<(Look, Vec<Choice>)>);

impl Offers {
    fn new(palettes: &[Palette]) -> Offers {
        let lights = [Light::Shadow, Light::Normal, Light::Free];
        let looks =
            (0..palettes.len()).flat_map(|palette| lights.map(|light| Look { palette, light }));
        Offers(
            looks
                .map(|look| (look, choices(&palettes[look.palette], look.light)))
                .collect(),
        )
    }

    fn of(&self, look: Look) -> &[Choice] {
        let found = self.0.iter().find(|(known, _)| *known == look);
        found.map_or(&[], |(_, choices)| choices)
    }

    /// The best look of a tile among those of these lights, by `cost`, which may give up
    /// once it is more than its second argument.
    fn best(&self, lights: &[Light], cost: impl Fn(&[Choice], i64) -> i64) -> (i64, Look) {
        let mut best = (i64::MAX, self.0[0].0);
        for (look, choices) in &self.0 {
            if lights.contains(&look.light) {
                let far = cost(choices, best.0);
                if far < best.0 {
                    best = (far, *look);
                }
            }
        }
        best
    }
}

/// Finds the palettes and looks for `tiles`, with at most `most` sprites.
pub(super) fn search(tiles: &Tiles, fixed: &Fixed, most: usize) -> Plan {
    let mut palettes = first_palettes(tiles.all, fixed);
    let mut round = 0;
    loop {
        let offers = Offers::new(&palettes);
        let left = ROUNDS - round;
        let most = if round < FIRST_WITH_SPRITES { 0 } else { most };
        let (looks, pieces) = choose(tiles, &offers, most, left <= ROUNDS_SEEN);
        if left == 1 {
            return Plan {
                palettes,
                looks,
                pieces,
            };
        }
        follow(&mut palettes, tiles.all, &looks, &offers, fixed);
        round += 1;
    }
}

/// Palettes for four groups of tiles whose mean colours are near each other.
fn first_palettes(tiles: &[Tile], fixed: &Fixed) -> [Palette; PALETTES] {
    let means: Vec<Rgb> = tiles.iter().map(mean).collect();
    let mut middles = vec![means[0]];
    while middles.len() < PALETTES {
        // The one that is farthest from all there are.
        let far = |mean: &&Rgb| middles.iter().map(|&m| distance(m, **mean)).min();
        middles.extend(means.iter().max_by_key(far).copied());
    }
    let closest = |middles: &[Rgb], mean: Rgb| {
        let near = (0..PALETTES).min_by_key(|&i| distance(middles[i], mean));
        near.unwrap_or(0)
    };
    for _ in 0..FIRST_ROUNDS {
        let mut sums = [([0; 3], 0); PALETTES];
        for &mean in &means {
            let (sum, count) = &mut sums[closest(&middles, mean)];
            *sum = std::array::from_fn(|part| sum[part] + mean[part]);
            *count += 1;
        }
        for (middle, (sum, count)) in middles.iter_mut().zip(sums) {
            if count > 0 {
                *middle = sum.map(|part: i32| part / count);
            }
        }
    }
    std::array::from_fn(|number| {
        let own = tiles.iter().zip(&means);
        let own = own.filter(|(_, mean)| closest(&middles, **mean) == number);
        let pixels = own.flat_map(|(tile, _)| tile.iter().copied());
        let free = fixed[number].iter().filter(|color| color.is_none()).count();
        let mut found = few_for_many(pixels, free).into_iter().map(levels);
        fixed[number].map(|color| color.or_else(|| found.next()).unwrap_or([0; 3]))
    })
}

fn mean(tile: &Tile) -> Rgb {
    std::array::from_fn(|part| {
        let sum: i32 = tile.iter().map(|pixel| pixel[part]).sum();
        sum / tile.len() as i32
    })
}

/// The look of each tile, and the pieces with the most to gain from a sprite.
fn choose(tiles: &Tiles, offers: &Offers, most: usize, mixed: bool) -> (Vec<Look>, Vec<usize>) {
    let best = |tile: &Tile, lights: &[Light]| {
        if mixed {
            return offers.best(lights, |choices, _| seen(choices, tile));
        }
        offers.best(lights, |choices, limit| apart(choices, tile, limit))
    };
    let mut plain = Vec::new();
    for tile in tiles.all {
        plain.push(best(tile, &Light::PLAIN));
    }
    let mut looks: Vec<Look> = plain.iter().map(|&(_, look)| look).collect();
    if most == 0 {
        return (looks, Vec::new());
    }
    let free: Vec<(i64, Look)> = tiles.all.iter().map(|t| best(t, &[Light::Free])).collect();
    let gain = |piece: usize| -> i64 {
        let tiles = tiles.below(piece);
        tiles.map(|tile| plain[tile].0 - free[tile].0).sum()
    };
    let gains = (0..tiles.pieces()).map(|piece| (gain(piece), piece));
    let mut gains: Vec<(i64, usize)> = gains.filter(|(gain, _)| *gain > 0).collect();
    gains.sort_by_key(|&(gain, piece)| (std::cmp::Reverse(gain), piece));
    gains.truncate(most);
    for tile in gains.iter().flat_map(|&(_, piece)| tiles.below(piece)) {
        looks[tile] = free[tile].1;
    }
    (looks, gains.into_iter().map(|(_, piece)| piece).collect())
}

/// How far the pixels of a tile are from the nearest of `choices`. Every other one is
/// enough, and it ends once it is no less than `limit`.
fn apart(choices: &[Choice], tile: &Tile, limit: i64) -> i64 {
    let mut sum = 0;
    for (y, line) in tile.as_chunks::<{ super::SIDE }>().0.iter().enumerate() {
        for pixel in line.iter().skip(y % 2).step_by(2) {
            sum += nearest(choices, *pixel).0;
        }
        if sum >= limit {
            break;
        }
    }
    sum
}

/// The pixels that show an entry in one shade: how many, and the sum of their colours.
type Shown = (i64, [i64; 3]);

/// Moves each colour to where the pixels that show it are nearest to it in all shades. One
/// that nothing shows goes to a pixel that is far from what it is shown as.
fn follow(
    palettes: &mut [Palette; PALETTES],
    tiles: &[Tile],
    looks: &[Look],
    offers: &Offers,
    fixed: &Fixed,
) {
    for (number, palette) in palettes.iter_mut().enumerate() {
        let mut shown: [[Shown; 3]; 16] = Default::default();
        let mut far: Vec<(i64, Rgb)> = Vec::new();
        let own = tiles.iter().zip(looks);
        for (tile, look) in own.filter(|(_, look)| look.palette == number) {
            let choices = offers.of(*look);
            for &pixel in tile {
                let (apart, choice) = nearest(choices, pixel);
                let (entry, shade) = parts(choice.code);
                let (count, sums) = &mut shown[usize::from(entry)][usize::from(shade)];
                *count += 1;
                *sums = std::array::from_fn(|part| sums[part] + i64::from(pixel[part]));
                far.push((apart, pixel));
            }
        }
        far.sort_unstable_by_key(|&(apart, pixel)| (std::cmp::Reverse(apart), pixel));
        // Not all from one place, where the pixels are alike.
        let mut far = far.into_iter().step_by(FAR_STEP);
        for (entry, color) in palette.iter_mut().enumerate() {
            if fixed[number][entry].is_some() {
                continue;
            }
            let shown = &shown[entry + 1];
            if shown.iter().any(|(count, _)| *count > 0) {
                *color = std::array::from_fn(|part| best_level(shown, part));
            } else if let Some((_, pixel)) = far.next() {
                *color = levels(pixel);
            }
        }
    }
}

const FAR_STEP: usize = 97;

/// The level of red, green or blue that is nearest to the pixels in every shade.
fn best_level(pixels: &[Shown; 3], part: usize) -> u8 {
    let far = |&level: &u8| -> i64 {
        let shades = (0..).zip(pixels).map(|(shade, (count, sums))| {
            let light = i64::from(shown(shade, level));
            count * light * light - 2 * light * sums[part]
        });
        shades.sum()
    };
    (0..8).min_by_key(far).unwrap_or(0)
}
