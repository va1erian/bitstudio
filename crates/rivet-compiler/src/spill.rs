//! Pools that are too large for one table go on over several.
//!
//! A table is at most 32 KiB, so that every machine can index it, and a position in a
//! pool is a 16-bit number. So the places of the maps' blocks, the blocks and the
//! cells of paintings are each in [`TABLES`] tables of [`TABLE_ENTRIES`] numbers, and
//! position `n` is number `n % TABLE_ENTRIES` of table `n / TABLE_ENTRIES`. The
//! readers in `prelude/screen.rv` are told how many tables each pool takes, and look
//! only for those: a program whose pools fit in one pays nothing for the others.

use rivet_mir::assets::MapTables;
use rivet_mir::{TableId, Ty};

use crate::context::{Context, Symbol};
use crate::types::Type;

/// How many numbers of a pool are in each of its tables.
pub const TABLE_ENTRIES: usize = MapTables::ENTRIES;

/// How many tables a pool may go over: together they hold what a `u16` can count.
pub const TABLES: usize = MapTables::MOST;

/// The names the prelude knows the tables by. Those of the first of the blocks and of
/// the cells are declared with the other pools.
const PLACES: [&str; TABLES] = ["__PLACES", "__PLACES_1", "__PLACES_2", "__PLACES_3"];
const BLOCKS: [&str; TABLES] = ["__BLOCKS", "__BLOCKS_1", "__BLOCKS_2", "__BLOCKS_3"];
const CELLS: [&str; TABLES] = ["__CELLS", "__MORE_CELLS", "__CELLS_2", "__CELLS_3"];

/// The tables of the pools that may go over more than one, first to last.
#[derive(Clone, Copy)]
pub struct Spill {
    /// Where the blocks of the maps are in `blocks`, one for each block of each map.
    pub places: [TableId; TABLES],
    /// The cells of the different blocks.
    pub blocks: [TableId; TABLES],
    /// The cells of paintings.
    pub cells: [TableId; TABLES],
}

impl Spill {
    /// Stands for the tables until [`declare`] has made them.
    pub const NONE: Spill = Spill {
        places: [TableId(0); TABLES],
        blocks: [TableId(0); TABLES],
        cells: [TableId(0); TABLES],
    };

    /// The same, as the hardware layer gets them.
    pub fn for_hardware(&self) -> MapTables {
        MapTables {
            places: self.places,
            blocks: self.blocks,
            cells: self.cells,
        }
    }

    fn pools(&self) -> [&[TableId; TABLES]; 3] {
        [&self.places, &self.blocks, &self.cells]
    }

    /// Whether the table `id` is the first of a pool.
    pub fn is_first(&self, id: usize) -> bool {
        self.pools().iter().any(|tables| tables[0].index() == id)
    }

    /// The first table of the pool that ends with the table `id`, or `id` itself.
    pub fn first_of(&self, id: usize) -> usize {
        let pool = self
            .pools()
            .into_iter()
            .find(|t| t[TABLES - 1].index() == id);
        pool.map_or(id, |tables| tables[0].index())
    }

    /// What the program has too much of if the table `id` is too large. Only the last
    /// table of a pool can be: it takes everything the others do not.
    pub fn too_large(&self, id: usize) -> Option<String> {
        let most = TABLE_ENTRIES * TABLES;
        let is_last = |tables: &[TableId; TABLES]| tables[TABLES - 1].index() == id;
        if is_last(&self.places) {
            return Some(format!("the maps have more than {most} blocks"));
        }
        if is_last(&self.blocks) {
            let most = most / crate::maps::BLOCK_CELLS;
            return Some(format!("the maps have more than {most} different blocks"));
        }
        // The first cell is the blank one of no painting.
        is_last(&self.cells).then(|| format!("the paintings have more than {} tiles", most - 1))
    }

    /// Cuts each pool, which is all in its first table, into its tables, and tells the
    /// prelude how many of them each pool takes.
    pub fn split(self, cx: &mut Context<'_>) -> [(&'static str, u16); 3] {
        let mut cut_pool = |tables: [TableId; TABLES]| {
            let whole = std::mem::take(&mut cx.tables[tables[0].index()].data);
            let used = whole.len().div_ceil(TABLE_ENTRIES).clamp(1, TABLES);
            for (table, part) in tables.into_iter().zip(cut(whole)) {
                cx.tables[table.index()].data = part;
            }
            used as u16
        };
        [
            ("__PLACE_TABLES", cut_pool(self.places)),
            ("__BLOCK_TABLES", cut_pool(self.blocks)),
            ("__CELL_TABLES", cut_pool(self.cells)),
        ]
    }
}

/// Makes the tables that are not there yet and tells the prelude their names. `blocks`
/// and `cells` are the first ones of those, which the pools have already.
pub fn declare(cx: &mut Context<'_>, blocks: TableId, cells: [TableId; 2]) -> Spill {
    let mut add = |name: &'static str| {
        let id = cx.table(name.into(), Ty::U16, Vec::new());
        // The length only limits constant indices, which the prelude has none of.
        let symbol = Symbol::table(Type::U16, id, u16::MAX);
        cx.symbols.insert(name, (symbol, crate::PRELUDE_FILE));
        id
    };
    let places = PLACES.map(&mut add);
    let [_, blocks_1, blocks_2, blocks_3] = BLOCKS;
    let [_, _, cells_2, cells_3] = CELLS;
    Spill {
        places,
        blocks: [blocks, add(blocks_1), add(blocks_2), add(blocks_3)],
        cells: [cells[0], cells[1], add(cells_2), add(cells_3)],
    }
}

/// The numbers of a pool, table by table. The last one takes all that is left, to be
/// reported if that is too much. No table is empty.
fn cut(mut whole: Vec<i32>) -> [Vec<i32>; TABLES] {
    let mut parts: [Vec<i32>; TABLES] = Default::default();
    for (at, part) in parts.iter_mut().enumerate().rev() {
        *part = whole.split_off(whole.len().min(at * TABLE_ENTRIES));
        if part.is_empty() {
            part.push(0);
        }
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pool_goes_on_from_table_to_table() {
        let lengths = |parts: [Vec<i32>; TABLES]| parts.map(|part| part.len());
        assert_eq!(cut(vec![1, 2]), [vec![1, 2], vec![0], vec![0], vec![0]]);
        let [_, second, third, _] = cut((0..TABLE_ENTRIES as i32 * 2 + 3).collect());
        assert_eq!((second[0], third), (16384, vec![32768, 32769, 32770]));
        // What does not fit at all stays in the last table, which is then too large.
        let over = cut(vec![7; TABLE_ENTRIES * TABLES + 5]);
        assert_eq!(lengths(over), [16384, 16384, 16384, 16389]);
    }
}
