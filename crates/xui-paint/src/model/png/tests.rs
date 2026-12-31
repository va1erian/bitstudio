use super::*;
use crate::model::{Layer, Model, Side};

/// A picture with a transparent pixel under a half-transparent layer.
fn layered() -> Document {
    let mut bottom = Bitmap::white(5, 4);
    bottom.put(0, 0, [10, 20, 30, 0]);
    let mut top = Layer::new("Top", Bitmap::new(5, 4, [0, 0, 255, 90]));
    top.opacity = 128;
    let mut doc = Document::from_bitmap(bottom).unwrap();
    doc.insert_layer(1, top);
    doc
}

/// A PNG file whose header claims `width` x `height` and nothing else.
fn claiming(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = [SIGNATURE, b"\0\0\0\rIHDR"].concat();
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    bytes
}

#[test]
fn a_file_holds_the_picture_the_layers_make_and_the_document_keeps_them() {
    let mut model = Model::new(5, 4);
    model.load_document(layered()).unwrap();
    let revision = model.revision();
    let file = open(&model.save_bytes().unwrap()).unwrap();
    assert_eq!(file.layers().len(), 1);
    assert_eq!(file.flatten(), layered().flatten());
    assert_eq!(model.document(), &layered());
    assert_eq!(model.revision(), revision);
    assert_eq!(model.history().undo_len(), 0);
}

#[test]
fn a_failed_open_changes_nothing_and_a_good_one_starts_a_history() {
    let mut model = Model::new(8, 8);
    model.begin(1, 1, Side::Primary);
    model.end();
    let drawn = model.document().clone();
    assert!(model.open_bytes(b"not a picture").is_err());
    assert_eq!(model.document(), &drawn);
    assert_eq!(model.history().undo_len(), 1);
    model.open_bytes(&save(&layered()).unwrap()).unwrap();
    assert_eq!(model.document().size(), (5, 4));
    assert_eq!(model.history().undo_len(), 0);
}

#[test]
fn files_of_another_kind_are_refused() {
    // Save would write a PNG file over them. The decoder reads JPEG too.
    for bytes in [b"" as &[u8], b"BM", b"hello", &[0xFF, 0xD8, 0xFF, 0xE0]] {
        assert!(open(bytes).unwrap_err().contains("not a PNG"), "{bytes:?}");
    }
}

#[test]
fn a_picture_that_claims_to_be_huge_is_refused_before_decoding() {
    for (width, height) in [(30000, 20000), (16384, 16384), (u32::MAX, u32::MAX), (0, 5)] {
        let error = open(&claiming(width, height)).unwrap_err();
        assert!(error.contains("too large"), "{error}");
    }
}

#[test]
fn damaged_files_never_panic() {
    let good = save(&layered()).unwrap();
    for at in 0..good.len() {
        let _ = open(&good[..at]);
        for value in [0, 1, 0x7F, 0x80, 0xFF, good[at] ^ 1] {
            let mut changed = good.clone();
            changed[at] = value;
            let _ = open(&changed);
        }
    }
}
