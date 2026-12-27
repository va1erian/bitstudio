//! Which pictures take the video memory of a console, and how much of each is ever on
//! the screen at once: what an author has to know to make room.

use crate::footprint::Remark;

/// How many sheets of the fullest stage are told of.
const SHOWN: usize = 6;

/// The sheets of a program, as its author named them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Census {
    /// The names of the stages; empty in a program without.
    pub stages: Vec<String>,
    /// All sheets: those of tiles first, in the order they were declared.
    pub sheets: Vec<Sheet>,
}

/// One picture file in video memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    /// Its name in the program.
    pub name: String,
    /// The stages it is in, a bit each.
    pub stages: u128,
    /// The tiles it takes there.
    pub tiles: u32,
    /// What it is for.
    pub content: Content,
}

/// What a sheet holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Content {
    /// Tiles of the playfields.
    Tiles {
        /// The most of them that one of its maps ever has within a screen and a border
        /// of one tile, if maps say that they are drawn with it.
        on_screen: Option<u32>,
    },
    /// Frames of a sprite.
    Frames {
        /// How many different ones there are.
        frames: u32,
        /// The tiles of one.
        size: u32,
        /// How many have room at once, if not all.
        rooms: Option<u32>,
    },
}

impl Sheet {
    /// Whether it is for sprites.
    pub fn is_sprite(&self) -> bool {
        matches!(self.content, Content::Frames { .. })
    }

    fn remark(&self) -> Remark {
        let what = match self.content {
            Content::Tiles { on_screen: None } => String::new(),
            Content::Tiles {
                on_screen: Some(tiles),
            } => format!(
                ": at most {} within a screen of a map",
                tiles.min(self.tiles)
            ),
            Content::Frames {
                frames,
                size,
                rooms: None,
            } => format!(
                ": {frames} frame{} of {size}",
                if frames == 1 { "" } else { "s" }
            ),
            Content::Frames {
                frames,
                size,
                rooms: Some(rooms),
            } => format!(": room for {rooms} of its {frames} frames of {size}"),
        };
        Remark {
            name: format!("{}{what}", self.name),
            value: format!("{} tiles", self.tiles),
        }
    }
}

impl Census {
    /// What there is to say about a stage that is the fullest: its name, and its
    /// largest sheets of those that are `wanted`.
    pub fn remarks(&self, stage: usize, wanted: impl Fn(&Sheet) -> bool) -> Vec<Remark> {
        let there = |sheet: &&Sheet| sheet.stages >> stage & 1 == 1 && sheet.tiles > 0;
        let mut sheets: Vec<&Sheet> = self.sheets.iter().filter(there).collect();
        sheets.retain(|sheet| wanted(sheet));
        sheets.sort_by_key(|sheet| std::cmp::Reverse(sheet.tiles));
        let all: u32 = sheets.iter().map(|sheet| sheet.tiles).sum();
        let name = self.stages.get(stage).map(|name| Remark {
            name: format!("Fullest stage: {name}"),
            value: format!("{all} tiles"),
        });
        let sheets = sheets.into_iter().take(SHOWN).map(Sheet::remark);
        name.into_iter().chain(sheets).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_largest_sheets_of_the_stage_come_first() {
        let sheet = |name: &str, stages, tiles, content| Sheet {
            name: name.into(),
            stages,
            tiles,
            content,
        };
        let on_screen = Some(40);
        let frames = |rooms| Content::Frames {
            frames: 28,
            size: 12,
            rooms,
        };
        let census = Census {
            stages: vec!["TOWN".into(), "CAVE".into()],
            sheets: vec![
                sheet("STREETS", 0b01, 90, Content::Tiles { on_screen }),
                sheet("ROCKS", 0b10, 80, Content::Tiles { on_screen: None }),
                sheet("HEROES", 0b11, 36, frames(Some(3))),
                sheet("WOLF", 0b11, 336, frames(None)),
            ],
        };
        let lines = |stage, wanted: fn(&Sheet) -> bool| -> Vec<String> {
            let remarks = census.remarks(stage, wanted).into_iter();
            remarks.map(|r| format!("{} {}", r.value, r.name)).collect()
        };
        assert_eq!(
            lines(0, |_| true),
            [
                "462 tiles Fullest stage: TOWN",
                "336 tiles WOLF: 28 frames of 12",
                "90 tiles STREETS: at most 40 within a screen of a map",
                "36 tiles HEROES: room for 3 of its 28 frames of 12",
            ]
        );
        assert_eq!(
            lines(1, |sheet| !sheet.is_sprite()),
            ["80 tiles Fullest stage: CAVE", "80 tiles ROCKS"]
        );
    }
}
