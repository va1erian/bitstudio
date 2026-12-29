//! `picture("dawn.png")`: pictures that fill the screen. For the machine they are stages
//! that come after those of the program.

use rivet_assets::Packer;
use rivet_mir::assets::Still;

use crate::assets::{asset_result, picture};
use crate::context::{Checked, Context, Symbol};
use crate::declared::Declared;
use crate::types::Type;
use crate::{Files, Options};

/// The word that declares one.
pub const WORD: &str = "picture";

/// What the prelude has to know about the pictures of a program.
#[derive(Default)]
pub struct Shown {
    /// The stage that the first of them is.
    pub first: u16,
    /// Whether each of them leaves room for text below it.
    pub leaves_room: Vec<bool>,
}

/// Declares the pictures among `assets` and adds them to `packer`, which has as many
/// `stages`.
pub fn declare<'a>(
    cx: &mut Context<'a>,
    files: &dyn Files,
    options: &Options,
    packer: &mut Packer,
    stages: usize,
    assets: impl Iterator<Item = Declared<'a>>,
) -> Shown {
    // Without stages, all that is not a picture makes one.
    let mut shown = Shown {
        first: stages.max(1) as u16,
        leaves_room: Vec::new(),
    };
    for asset in assets.filter(|asset| asset.constructor.text == WORD) {
        let _ = asset.typed(cx, Type::Picture);
        let name = &asset.variable.name;
        let symbol = match add(cx, files, options, packer, asset) {
            Ok(leaves_room) => {
                let number = shown.first as usize + shown.leaves_room.len();
                shown.leaves_room.push(leaves_room);
                Symbol::number(Type::Picture, number as i32)
            }
            Err(_) => Symbol::Unknown,
        };
        cx.declare(name, symbol);
    }
    shown
}

fn add<'a>(
    cx: &mut Context<'a>,
    files: &dyn Files,
    options: &Options,
    packer: &mut Packer,
    asset: Declared<'a>,
) -> Checked<bool> {
    if options.canvas.is_some() {
        let message = "a project with a `[canvas]` has no room for pictures that fill the screen";
        return cx.error(asset.constructor.span, message);
    }
    let path = asset.file(cx)?;
    let picture = picture(cx, files, &path)?;
    let added = packer.picture(&asset.variable.name.text, &picture);
    asset_result(cx, path.span, added)?;
    Ok(picture.height < 8 * u32::from(Still::ALL_ROWS))
}
