//! The app side of the palette: changing it, keeping it for another picture,
//! and what the finished picture's colours are.

use std::rc::Rc;

use xui_core::app::Ui;

use super::{Msg, PaintApp};
use crate::machine::{AsDrawn, FinalColors, Machine};
use crate::model::{Pixel, Swatches};
use crate::storage::PaletteStore;
use crate::view::{Hint, PalettesMsg};

/// The palette, and the colours the picture ends up with.
pub(super) struct ColorWork {
    pub(super) swatches: Swatches,
    store: Option<Rc<dyn PaletteStore>>,
    machines: Vec<Rc<dyn Machine>>,
    /// Which of `machines` the finished colours are shown for.
    machine: usize,
    pub(super) finished: Rc<FinalColors>,
    /// The canvas revision and the machine `finished` is about.
    counted: Option<(u64, usize)>,
}

impl ColorWork {
    /// `machines` are the host's; without any the colours are shown as drawn.
    pub(super) fn new(
        store: Option<Rc<dyn PaletteStore>>,
        mut machines: Vec<Rc<dyn Machine>>,
    ) -> ColorWork {
        if machines.is_empty() {
            machines.push(Rc::new(AsDrawn));
        }
        ColorWork {
            swatches: Swatches::default(),
            store,
            machines,
            machine: 0,
            finished: Rc::default(),
            counted: None,
        }
    }

    /// Which machine the finished colours are shown for.
    pub(super) fn machine(&self) -> usize {
        self.machine
    }

    pub(super) fn has_store(&self) -> bool {
        self.store.is_some()
    }

    /// The colours of the finished picture, in the order they are shown.
    fn finished_swatches(&self) -> Swatches {
        Swatches::new(self.finished.colors.iter().map(|color| color.shown))
    }
}

/// `color` as `#RRGGBB`.
pub(super) fn hex([r, g, b, _]: Pixel) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

impl PaintApp {
    /// Counts the finished picture's colours again if the picture changed.
    /// Not while a stroke is being drawn, which would slow it down.
    pub(super) fn count_colors(&mut self) {
        let machine = self.colors.machine;
        let picture = self.canvas.shared_state();
        let picture = picture.borrow();
        let wanted = Some((picture.revision(), machine));
        if self.colors.counted == wanted || self.model.is_dragging() {
            return;
        }
        if let Some(flat) = picture.flat() {
            self.colors.finished = Rc::new(self.colors.machines[machine].finish(flat));
            self.colors.counted = wanted;
        }
    }

    /// Shows the colours for another of the host's machines.
    pub(super) fn set_machine(&mut self, index: usize) {
        if index < self.colors.machines.len() {
            self.colors.machine = index;
        }
    }

    /// Adds the primary colour to the palette.
    pub(super) fn add_swatch(&mut self) {
        let color = self.model.primary();
        self.message = Some(if self.colors.swatches.add(color) {
            format!("Added {} to the palette", hex(color))
        } else if self.colors.swatches.has_room() {
            format!("{} is in the palette already", hex(color))
        } else {
            "The palette is full".to_string()
        });
    }

    /// Makes the palette the colours of the finished picture.
    pub(super) fn take_palette(&mut self) {
        let taken = self.colors.finished_swatches();
        self.message = Some(match (taken.colors().len(), self.colors.finished.count) {
            (0, _) => "The picture has no colours".to_string(),
            (taken, count) if taken < count => {
                format!("The palette has the first {taken} of the picture's {count} colours")
            }
            _ => "The palette has the picture's colours".to_string(),
        });
        if !taken.colors().is_empty() {
            self.colors.swatches = taken;
        }
    }

    /// Restores the palette a new editor has.
    pub(super) fn reset_palette(&mut self) {
        self.colors.swatches = Swatches::default();
        self.message = Some("Default palette".to_string());
    }

    /// Gives every pixel the colour of the palette nearest to it.
    pub(super) fn match_palette(&mut self) {
        let swatches = self.colors.swatches.clone();
        let result = self.model.recolor("Match Palette", |pixel| match pixel[3] {
            0 => pixel,
            _ => swatches.nearest(pixel),
        });
        self.message = Some(match result {
            Ok(true) => "Matched the picture to the palette".to_string(),
            Ok(false) => "The picture has only colours of the palette".to_string(),
            Err(error) => format!("Match Palette failed: {error}"),
        });
    }

    /// Changes the drawn colours `sources` to `color` in the whole picture.
    pub(super) fn recolor(&mut self, sources: &[[u8; 3]], color: Pixel) {
        let [r, g, b, alpha] = color;
        let result = self.model.recolor("Change Colour", |pixel| {
            let [pr, pg, pb, pa] = pixel;
            if pa != 0 && sources.contains(&[pr, pg, pb]) {
                [r, g, b, pa.min(alpha)]
            } else {
                pixel
            }
        });
        self.message = Some(match result {
            Ok(true) => format!("Changed to {} everywhere", hex(color)),
            // It comes from layers seen through each other.
            Ok(false) => "No layer has that colour itself".to_string(),
            Err(error) => format!("Change Colour failed: {error}"),
        });
    }

    /// Palette > Palettes.
    pub(super) fn open_palettes(&mut self, ui: &Ui<Msg>) {
        let Some(store) = &self.colors.store else {
            self.message = Some("Palettes cannot be saved here".to_string());
            return;
        };
        self.frames.palettes.open(ui, store.list());
        self.canvas.set_visible(false);
    }

    fn close_palettes(&mut self, ui: &Ui<Msg>) {
        self.frames.palettes.close(ui);
        self.canvas.set_visible(true);
        ui.focus(self.canvas.id());
    }

    /// A message from the Palettes dialog.
    pub(super) fn palettes_msg(&mut self, ui: &Ui<Msg>, msg: PalettesMsg) {
        let dialog = &self.frames.palettes;
        match msg {
            PalettesMsg::Picked(index) => dialog.pick(index),
            PalettesMsg::Named => dialog.edited(),
            PalettesMsg::Cancel => self.close_palettes(ui),
            PalettesMsg::Load => self.load_palette(ui),
            PalettesMsg::Save => self.save_palette(ui),
            PalettesMsg::Enter if dialog.lists(&dialog.name()) => self.load_palette(ui),
            PalettesMsg::Enter => self.save_palette(ui),
        }
    }

    fn load_palette(&mut self, ui: &Ui<Msg>) {
        let Some(store) = &self.colors.store else {
            return;
        };
        let name = self.frames.palettes.name();
        if name.is_empty() {
            self.frames.palettes.note("Choose a palette first.");
            return;
        }
        match store.load(&name) {
            Ok(swatches) => {
                self.colors.swatches = swatches;
                self.message = Some(format!("Loaded {name}"));
                self.close_palettes(ui);
            }
            Err(error) => self.frames.palettes.note(&error),
        }
    }

    fn save_palette(&mut self, ui: &Ui<Msg>) {
        let Some(store) = &self.colors.store else {
            return;
        };
        let dialog = &self.frames.palettes;
        let name = dialog.name();
        if dialog.lists(&store.saved_name(&name)) && !dialog.confirms(&name) {
            dialog.note(&format!("{name} exists. Save again to replace it."));
            return;
        }
        match store.save(&name, &self.colors.swatches) {
            Ok(()) => {
                self.message = Some(format!("Saved {}", store.saved_name(&name)));
                self.close_palettes(ui);
            }
            Err(error) => dialog.note(&error),
        }
    }

    /// What the status bar says about the part of the panels under the pointer.
    pub(super) fn color_hint(&self, hint: Hint) -> Option<String> {
        let finished = &self.colors.finished;
        Some(match hint {
            Hint::Tool(_) => return None,
            Hint::Swatch(index) => {
                let color = hex(*self.colors.swatches.colors().get(index)?);
                format!("{color}: double-click to edit, Ctrl+click to remove")
            }
            Hint::AddSwatch => "Add the primary colour to the palette".to_string(),
            Hint::Palettes => "Load or save a palette".to_string(),
            Hint::Transparent => "Entry 0 of a palette is transparent".to_string(),
            Hint::Final(index) => {
                let color = finished.colors.get(index)?;
                let from = match color.sources.as_slice() {
                    [_] => String::new(),
                    sources => format!(" from {} shades", sources.len()),
                };
                let color = hex(color.shown);
                format!("{color}{from}: double-click to change it everywhere")
            }
            Hint::Count => match &finished.problem {
                Some(problem) => problem.clone(),
                None => "The colours of the finished picture".to_string(),
            },
        })
    }
}
