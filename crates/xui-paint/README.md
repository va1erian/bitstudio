# xui-paint

The picture editor of BitStudio: layers, selections, paint tools, adjustments
and a byte-bounded undo history, on [xui](https://github.com/va1erian/xui).
`bitstudio-editors` binds it to one PNG file (`src/picture`).

## Layout

| Path | Holds |
|---|---|
| `src/model/` | Pure logic, with no widget or backend type: the document and its layers, selections, tools, file formats, history |
| `src/view/` | The xui glue: `PaintApp`, menus, shortcuts, options bar, panels, canvas, dialogs |
| `src/render.rs`, `src/viewport.rs` | The nearest-neighbour screen image; zoom and scroll arithmetic |
| `src/storage.rs` | The `Storage` trait: where the host puts a picture |

The menu is one table (`view/menu.rs`) and so are the keys
(`view/shortcuts.rs`, `BINDINGS`); a menu row prints the chord it finds there.

A painter draws from `canvas.bounds()`, never from the rectangle the widget was
placed at: a canvas has its origin at the widget's own corner on some backends
and at the window's on others.

## Embedding

`PaintApp::build_with(ui, Setup::new(storage))` builds the app in a window;
`Setup` also takes an `Observer`, a file system for the Open and Save dialogs,
and a rasterizer for the Text tool, which the editor leaves out without one. The
`text` feature has one, `CosmicRasterizer`.

[GAPS.md](GAPS.md) lists the xui limitations worked around here.
