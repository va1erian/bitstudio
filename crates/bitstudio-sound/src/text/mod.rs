//! Changing what a source says about sounds, and nothing else in it.
//!
//! An [`Edit`] says what to change by name. It is looked up in the text as it is
//! when it is made, so it cannot meet a position of an older text, and it never
//! writes a declaration anew: comments and spacing stay.

mod blocks;
mod notes;
mod rename;
mod splice;
#[cfg(test)]
mod tests;

use rivet_syntax::ast::{Group, SoundItem as Declared};
use serde::{Deserialize, Serialize};

pub use notes::Notes;
pub use rename::{Reach, renamed};
pub use splice::Splice;

/// A declaration of a source.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Item {
    /// A `music` or a `sound`; the two share their names.
    Piece(String),
    /// An `instrument`.
    Instrument(String),
}

impl Item {
    /// Its name in the program.
    pub fn name(&self) -> &str {
        match self {
            Item::Piece(name) | Item::Instrument(name) => name,
        }
    }

    fn group<'a>(&self, declared: &'a Declared) -> Option<&'a Group> {
        let group = match (self, declared) {
            (Item::Piece(_), Declared::Music(group) | Declared::Sound(group))
            | (Item::Instrument(_), Declared::Instrument(group)) => group,
            _ => return None,
        };
        (group.name.text == self.name()).then_some(group)
    }
}

/// A declaration or a block inside one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// The declaration.
    pub item: Item,
    /// The position of the block among its siblings, from the outside in.
    pub blocks: Vec<usize>,
}

impl Place {
    /// A declaration as a whole.
    pub fn of(item: Item) -> Place {
        Place {
            item,
            blocks: Vec::new(),
        }
    }

    /// Its block number `block`.
    pub fn block(&self, block: usize) -> Place {
        let mut inner = self.clone();
        inner.blocks.push(block);
        inner
    }

    fn find<'a>(&self, items: &'a [Declared]) -> Option<&'a Group> {
        let group = items.iter().find_map(|item| self.item.group(item))?;
        let inner = |group: &'a Group, block: &usize| group.groups.get(*block);
        self.blocks.iter().try_fold(group, inner)
    }
}

/// A change to one declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    /// Gives a setting a value, as a program writes it.
    Set(Place, String, String),
    /// Leaves a setting out.
    Unset(Place, String),
    /// Adds a block, after those that are there.
    Add(Place, String),
    /// Takes a block out.
    Remove(Place),
    /// Lets a block and the next one change places.
    Swap(Place),
    /// Adds a declaration: after another, or at the end.
    Declare(Option<Item>, String),
    /// Takes a declaration out.
    Delete(Item),
    /// Writes the `notes` of a block with a bar line after so many steps, and a
    /// new line after so many bars.
    LayOut(Place, usize, usize),
    /// Gives a declaration another name; what uses it is left alone.
    Name(Item, String),
}

impl Edit {
    /// Sets a number.
    pub fn number(place: Place, key: &str, number: i16) -> Edit {
        Edit::Set(place, key.to_owned(), number.to_string())
    }

    /// Sets a string.
    pub fn string(place: Place, key: &str, text: &str) -> Edit {
        Edit::Set(place, key.to_owned(), format!("\"{text}\""))
    }
}

/// The text after `edits`, one after the other, or `None` if something they
/// name is not there or is behind a mistake.
pub fn edited(text: &str, edits: &[Edit]) -> Option<String> {
    let mut text = text.to_owned();
    for edit in edits {
        text = blocks::apply(&text, edit)?;
    }
    Some(text)
}

/// The text of the block at `place`, with the word that begins it.
pub fn block(text: &str, place: &Place) -> Option<String> {
    let items = rivet_syntax::parse_sounds(0, text).0.items;
    let span = place.find(&items)?.span;
    Some(text[span.start as usize..span.end as usize].to_owned())
}

/// The text of the declaration `item`, with the word that begins it.
pub fn declaration(text: &str, item: &Item) -> Option<String> {
    let range = blocks::declaration(text, item)?;
    Some(text[range].to_owned())
}
