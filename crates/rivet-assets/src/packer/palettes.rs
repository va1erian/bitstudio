//! Sharing the palettes between everything a program shows, and saying what is
//! in the way if that cannot be done.

use super::{Packer, Stage, TileSetId};
use crate::AssetError;
use crate::palette::{self, Need, PALETTES, Packing};
use crate::sheet::PALETTE_COLORS;
use crate::stage_set::Stages;

/// How many stages a message names before it only counts the others.
const STAGES_NAMED: usize = 4;

/// Colours of a sheet that have to be in one palette.
struct Set<'a> {
    sheet: &'a str,
    stages: Stages,
    colors: Vec<u16>,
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

fn needs<'a>(sets: impl IntoIterator<Item = &'a Set<'a>>) -> Vec<Need<'a>> {
    let need = |set: &'a Set| Need {
        colors: &set.colors,
        stages: set.stages,
    };
    sets.into_iter().map(need).collect()
}

impl Packer {
    /// Shares the palettes between the groups of the tile sheets, then the
    /// sprite sheets, then the canvas.
    pub(super) fn palettes(&self) -> Result<Packing, AssetError> {
        let sets = self.colour_sets();
        palette::pack(&needs(&sets), self.stage_count()).ok_or_else(|| self.too_many(&sets))
    }

    fn colour_sets(&self) -> Vec<Set<'_>> {
        let mut sets = Vec::new();
        let has_stages = !self.stages.is_empty();
        for (i, sheet) in self.tile_sheets.iter().enumerate() {
            let id = TileSetId(i);
            let unnamed = has_stages && !self.stages.iter().any(|s| s.tiles.contains(&id));
            for group in &sheet.groups.colors {
                let colors = group
                    .iter()
                    .map(|&n| sheet.image.colors[usize::from(n) - 1]);
                sets.push(Set {
                    sheet: &sheet.name,
                    stages: self.stages_of_tiles(i),
                    colors: colors.collect(),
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
            });
        }
        if let Some(canvas) = &self.canvas {
            sets.push(Set {
                sheet: "canvas",
                stages: self.all_stages(),
                colors: canvas.colors.clone(),
                unnamed: false,
            });
        }
        sets
    }

    /// Why the sets found no palettes.
    fn too_many(&self, sets: &[Set]) -> AssetError {
        let need_more = format!("need more than {PALETTES} palettes of {PALETTE_COLORS} colours");
        if self.stages.is_empty() {
            let list: Vec<String> = sets.iter().map(Set::label).collect();
            return AssetError::new(format!(
                "the graphics {need_more}; let these sheets share more colours: {}",
                list.join(", ")
            ));
        }
        // The first stage that is too much by itself, if there is one.
        let alone = |stage: usize| {
            let there = sets.iter().filter(|set| set.stages.contains(stage));
            let mut needs = needs(there);
            for need in &mut needs {
                need.stages = Stages::one(0);
            }
            palette::pack(&needs, 1).is_none()
        };
        if let Some(stage) = (0..self.stages.len()).find(|&stage| alone(stage)) {
            let there = sets.iter().filter(|set| set.stages.contains(stage));
            let list: Vec<String> = there.map(Set::label).collect();
            return AssetError::new(format!(
                "the graphics of stage `{}` {need_more}; let these sheets share more colours: {}",
                self.stages[stage].name,
                list.join(", ")
            ));
        }
        AssetError::new(format!(
            "each stage fits in {PALETTES} palettes of {PALETTE_COLORS} colours by itself, but no \
             way was found to fit them together, as a sheet has one palette in all its stages; {}",
            self.in_the_way(sets)
        ))
    }

    /// Names the shared sheet that keeps the rest from fitting.
    fn in_the_way(&self, sets: &[Set]) -> String {
        let all = needs(sets);
        let stages = self.stage_count();
        let mut shared: Vec<usize> = (0..sets.len())
            .filter(|&i| sets[i].stages.count() > 1)
            .collect();
        shared.sort_by_key(|&i| std::cmp::Reverse(sets[i].stages.count()));
        let fits_without = |&i: &usize| {
            let mut rest = all.clone();
            rest.remove(i);
            palette::packs_at_once(&rest, stages)
        };
        if let Some(i) = shared.into_iter().find(fits_without) {
            let set = &sets[i];
            return format!(
                "{} is in the way, shown in {}: without it the rest fits, so give it colours \
                 the others have, or use another sheet for it in some of those stages",
                set.label(),
                self.stage_names(set.stages)
            );
        }
        // No single sheet is to blame: say which one is left over.
        let left = palette::stuck(&all, stages).map(|i| {
            let set = &sets[i];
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
        if stages == self.all_stages() {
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
