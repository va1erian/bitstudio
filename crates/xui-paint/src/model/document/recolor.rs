//! Changing a colour everywhere in the picture, as one undoable edit.

use super::Model;
use crate::model::{Edit, Pixel};

impl Model {
    /// Gives every pixel of every layer the colour `change` makes of it, as an
    /// edit called `name`. Returns whether anything changed; an error (the
    /// memory budget) changes nothing.
    pub fn recolor(&mut self, name: &str, change: impl Fn(Pixel) -> Pixel) -> Result<bool, String> {
        self.settle();
        let rect = self.doc.bounds();
        // The undo copies of all layers.
        self.check_extra_fits(self.doc.bytes() as u64)?;
        let mut edits = Vec::new();
        for layer in 0..self.doc.layers().len() {
            let Some(target) = self.doc.layer_mut(layer) else {
                continue;
            };
            let before = target.pixels.clone();
            for pixel in target.pixels.pixels_mut().as_chunks_mut::<4>().0 {
                *pixel = change(*pixel);
            }
            if target.pixels != before {
                edits.push(Edit::Pixels {
                    name: name.to_string(),
                    layer,
                    rect,
                    before,
                });
            }
        }
        if edits.is_empty() {
            return Ok(false);
        }
        self.history.record(Edit::Group {
            name: name.to_string(),
            edits,
        });
        self.damage_all();
        self.bump();
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Pixel = [255, 0, 0, 255];
    const BLUE: Pixel = [0, 0, 255, 255];

    #[test]
    fn a_colour_changes_on_every_layer_in_one_step() {
        let mut model = Model::new(8, 8);
        model.recolor("Red", |_| RED).unwrap();
        model.add_layer().unwrap();
        model
            .recolor(
                "Half",
                |pixel| if pixel == RED { RED } else { [255, 0, 0, 90] },
            )
            .unwrap();
        let steps = model.history().undo_len();
        let swap = |[r, g, b, a]: Pixel| match [r, g, b] {
            [255, 0, 0] => [0, 0, 255, a],
            _ => [r, g, b, a],
        };
        assert_eq!(model.recolor("Swap", swap), Ok(true));
        let first = |model: &Model, layer: usize| model.document().layers()[layer].pixels.get(3, 3);
        assert_eq!(first(&model, 0), Some(BLUE));
        assert_eq!(first(&model, 1), Some([0, 0, 255, 90]));
        assert_eq!(model.history().undo_len(), steps + 1);
        model.undo();
        assert_eq!(first(&model, 0), Some(RED));
        assert_eq!(first(&model, 1), Some([255, 0, 0, 90]));
        model.redo();
        assert_eq!(first(&model, 0), Some(BLUE));
    }

    #[test]
    fn nothing_changed_is_no_step() {
        let mut model = Model::new(8, 8);
        assert_eq!(model.recolor("Same", |pixel| pixel), Ok(false));
        assert!(!model.history().can_undo());
    }
}
