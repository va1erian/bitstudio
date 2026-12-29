//! Sharing the palettes between everything a program shows, and saying what is
//! in the way if that cannot be done.

use std::collections::HashMap;
use std::ops::Range;

use super::{Packer, Stage, TileSetId};
use crate::AssetError;
use crate::palette::{self, Need, Packing, Place, Room};
use crate::sheet::PALETTE_COLORS;
use crate::stage_set::Stages;

/// How many stages a message names before it only counts the others.
const STAGES_NAMED: usize = 4;

/// How many shared sheets are left out in turn to find the one in the way. Each
/// takes a pass over all sheets, and an editor waits for the answer.
const MOST_SUSPECTS: usize = 64;

/// Colours of a sheet that have to be in one palette.
struct Set<'a> {
    sheet: &'a str,
    stages: Stages,
    colors: Vec<u16>,
    /// Whether it is a sprite sheet, which can have palettes of its own.
    is_sprite: bool,
    /// Whether it is in all stages only because none names it, which is easy
    /// to miss when its name is taken out of the one that did.
    unnamed: bool,
}

impl Set<'_> {
    fn label(&self) -> String {
        let why = if self.unnamed {
            ", in every stage as none names it"
        } else {
            ""
        };
        format!("`{}` ({} colours{why})", self.sheet, self.colors.len())
    }
}

/// Palettes with what has to share them.
struct Share<'a> {
    palettes: Range<usize>,
    /// What it is, for messages.
    what: &'static str,
    /// The sets with their numbers among all.
    sets: Vec<(usize, &'a Set<'a>)>,
}

impl Share<'_> {
    fn sets(&self) -> impl Iterator<Item = &Set<'_>> + Clone {
        self.sets.iter().map(|(_, set)| *set)
    }

    fn room(&self, stages: usize) -> Room {
        Room {
            palettes: self.palettes.len(),
            stages,
        }
    }
}

fn needs<'a>(sets: impl IntoIterator<Item = &'a Set<'a>>) -> Vec<Need<'a>> {
    let need = |set: &'a Set| Need {
        colors: &set.colors,
        stages: set.stages,
        twins: None,
    };
    sets.into_iter().map(need).collect()
}

impl Packer {
    /// Shares the palettes between the groups of the tile sheets, then the
    /// sprite sheets, then the canvas.
    pub(super) fn palettes(&self) -> Result<Packing, AssetError> {
        let sets = self.colour_sets();
        let mut copies = self.copies();
        copies.resize(sets.len(), None); // The canvas has none.
        let mut all = Packing {
            places: vec![Place::default(); sets.len()],
            stages: vec![Vec::new(); self.stage_count()],
        };
        for share in self.shares(&sets) {
            let mut needs = needs(share.sets());
            for (need, (number, _)) in needs.iter_mut().zip(&share.sets) {
                need.twins = copies[*number];
            }
            let packing = palette::pack(&needs, share.room(self.stage_count()));
            let packing = packing.ok_or_else(|| self.too_many(&share))?;
            for ((number, _), mut place) in share.sets.iter().zip(packing.places) {
                place.palette += share.palettes.start;
                all.places[*number] = place;
            }
            for (stage, palettes) in all.stages.iter_mut().zip(packing.stages) {
                stage.extend(palettes);
            }
        }
        Ok(all)
    }

    /// Who shares which palettes, those of cells first.
    fn shares<'a>(&self, sets: &'a [Set<'a>]) -> Vec<Share<'a>> {
        let (cells, sprites) = (self.target.cell_palettes(), self.target.sprite_palettes());
        let share = |palettes, what, wanted: &dyn Fn(&Set) -> bool| Share {
            palettes,
            what,
            sets: sets.iter().enumerate().filter(|(_, s)| wanted(s)).collect(),
        };
        if cells == sprites {
            return vec![share(cells, "graphics", &|_| true)];
        }
        vec![
            share(cells, "tiles", &|set| !set.is_sprite),
            share(sprites, "sprites", &|set| set.is_sprite),
        ]
    }

    /// For each colour set, a number it shares with the sets of the sheets
    /// that have the same pixels in other colours. Without stages every sheet
    /// is in video memory by itself, so there are none.
    fn copies(&self) -> Vec<Option<usize>> {
        let tiles = self.tile_sheets.iter().flat_map(|sheet| {
            let shape = |group| (&sheet.image.pixels, sheet.image.width, None, group);
            (0..sheet.groups.colors.len()).map(shape)
        });
        let sprites = self.sprite_sheets.iter().map(|sheet| {
            let frame = Some((sheet.width, sheet.height));
            (&sheet.image.pixels, sheet.image.width, frame, 0)
        });
        let shapes: Vec<_> = tiles.chain(sprites).collect();
        let mut alike = HashMap::new();
        for (i, shape) in shapes.iter().enumerate() {
            alike.entry(shape).or_insert_with(Vec::new).push(i);
        }
        let number = |shape| {
            let sets: &Vec<usize> = &alike[shape];
            let shared = !self.stages.is_empty() && sets.len() > 1;
            shared.then(|| sets[0])
        };
        shapes.iter().map(number).collect()
    }

    fn colour_sets(&self) -> Vec<Set<'_>> {
        let mut sets = Vec::new();
        let has_stages = !self.stages.is_empty();
        for (i, sheet) in self.tile_sheets.iter().enumerate() {
            let id = TileSetId(i);
            let named = |s: &Stage| s.tiles.contains(&id);
            let unnamed = has_stages && !sheet.is_font && !self.stages.iter().any(named);
            for group in &sheet.groups.colors {
                let colors = group
                    .iter()
                    .map(|&n| sheet.image.colors[usize::from(n) - 1]);
                sets.push(Set {
                    sheet: &sheet.name,
                    stages: self.stages_of_tiles(i),
                    colors: colors.collect(),
                    is_sprite: false,
                    unnamed,
                });
            }
        }
        for (i, sheet) in self.sprite_sheets.iter().enumerate() {
            let named = |s: &Stage| s.sprites.iter().any(|id| usize::from(id.0) == i);
            sets.push(Set {
                unnamed: has_stages && !self.stages.iter().any(named),
                sheet: &sheet.name,
                stages: self.stages_of_sprite(i),
                colors: sheet.image.colors.clone(),
                is_sprite: true,
            });
        }
        if let Some(canvas) = &self.canvas {
            sets.push(Set {
                sheet: "canvas",
                stages: self.all_stages(),
                colors: canvas.colors.clone(),
                is_sprite: false,
                unnamed: false,
            });
        }
        sets
    }

    /// Why the sets of `share` found no palettes.
    fn too_many(&self, share: &Share) -> AssetError {
        let (what, palettes) = (share.what, share.palettes.len());
        let sets = || share.sets();
        let need_more = format!("need more than {palettes} palettes of {PALETTE_COLORS} colours");
        if self.stages.is_empty() {
            let list: Vec<String> = sets().map(Set::label).collect();
            return AssetError::new(format!(
                "the {what} {need_more}; let these sheets share more colours: {}",
                list.join(", ")
            ));
        }
        // The first stage that is too much by itself, if there is one.
        let alone = |stage: usize| {
            let there = sets().filter(|set| set.stages.contains(stage));
            let mut needs = needs(there);
            for need in &mut needs {
                need.stages = Stages::one(0);
            }
            palette::pack(&needs, share.room(1)).is_none()
        };
        if let Some(stage) = (0..self.stages.len()).find(|&stage| alone(stage)) {
            let there = sets().filter(|set| set.stages.contains(stage));
            let list: Vec<String> = there.map(Set::label).collect();
            return AssetError::new(format!(
                "the {what} of stage `{}` {need_more}; let these sheets share more colours: {}",
                self.stages[stage].name,
                list.join(", ")
            ));
        }
        AssetError::new(format!(
            "each stage fits in {palettes} palettes of {PALETTE_COLORS} colours by itself, but no \
             way was found to fit them together, as a sheet has one palette in all its stages; {}",
            self.in_the_way(share)
        ))
    }

    /// Names the shared sheet that keeps the rest from fitting.
    fn in_the_way(&self, share: &Share) -> String {
        let sets: Vec<&Set> = share.sets().collect();
        let all = needs(share.sets());
        let room = share.room(self.stage_count());
        let mut shared: Vec<usize> = (0..sets.len())
            .filter(|&i| sets[i].stages.count() > 1)
            .collect();
        shared.sort_by_key(|&i| std::cmp::Reverse(sets[i].stages.count()));
        let fits_without = |&i: &usize| {
            let mut rest = all.clone();
            rest.remove(i);
            palette::packs_at_once(&rest, room)
        };
        let mut suspects = shared.into_iter().take(MOST_SUSPECTS);
        if let Some(i) = suspects.find(fits_without) {
            let set = sets[i];
            return format!(
                "{} is in the way, shown in {}: without it the rest fits, so give it colours \
                 the others have, or use another sheet for it in some of those stages",
                set.label(),
                self.stage_names(set.stages)
            );
        }
        // No single one of them is to blame: say which one is left over.
        let left = palette::stuck(&all, room).map(|i| {
            let set = sets[i];
            format!(
                "no palette is left for {}, shown in {}; ",
                set.label(),
                self.stage_names(set.stages)
            )
        });
        format!(
            "{}let the sheets that are in several stages share more colours",
            left.unwrap_or_default()
        )
    }

    fn stage_names(&self, stages: Stages) -> String {
        if stages == self.all_stages() || stages == self.stages_where(|s| s.still.is_none()) {
            return "every stage".to_string();
        }
        let mut names = self.stages.iter().enumerate();
        let named: Vec<String> = names
            .by_ref()
            .filter(|&(i, _)| stages.contains(i))
            .take(STAGES_NAMED)
            .map(|(_, stage)| format!("`{}`", stage.name))
            .collect();
        let others = stages.count() as usize - named.len();
        let and = match others {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        let stage = if stages.count() == 1 {
            "stage"
        } else {
            "stages"
        };
        format!("{stage} {}{and}", named.join(", "))
    }
}
