# xui gaps

What the picture editor needs and the pinned revision of xui does not offer,
with the workaround used here. `xui gap: G<n>` comments in the source point at
these entries. A number is never reused, so the missing ones are gaps that xui
has closed or that turned out not to be gaps.

## G2 — Releasing the mouse capture reads as losing it

`Backend::release_capture` delivers `Event::CaptureChanged` to the widget before
it returns, the same event as when something else takes the capture away.

**Workaround:** `view/canvas/events.rs` sets a `releasing` flag around its own
release and ignores the event while it is set.

**Proposal:** a flag on the event that tells a requested release from a lost
capture.

## G4 — No crosshair pointer

`Cursor` (`xui-core/src/backend/cursor.rs`) has no crosshair, which a paint
canvas asks for.

**Workaround:** `view/canvas/paint.rs` draws a ring the size of the brush at the
pointer.

**Proposal:** `Cursor::Crosshair`.

## G6 — No shortcut column in menus

`MenuScope::item` takes one text, so a menu row has no place of its own for its
key.

**Workaround:** `label` in `view/menu.rs` puts the key after the text
(`Save    Ctrl+S`), where the keys of a menu do not line up.

**Proposal:** a `MenuScope` method that gives the last item a shortcut text,
drawn at the right edge.

## G7 — A toolbar of tools

`Toolbar::toggle_item` keeps a pressed state, but each item toggles on its own:
there is no group in which one item is on, no layout of two items to a row and
no report of the item under the pointer. The Lucide icons xui bundles have no
eraser, pipette, line, ellipse, selection, lasso, move or hand.

**Workaround:** `view/toolbar.rs` is a custom node that paints its own cells, and
`view/icons.rs` draws most of the glyphs.

**Proposal:** a radio group of toolbar items, and more of Lucide's drawing icons.

## G9 — `ColorPicker` answers the left button only

`ColorPicker` (`xui-core/src/widget/colorpicker.rs`) reports a colour and handles
only `MouseButton::Left`, so a right click cannot choose the secondary colour.

**Workaround:** `view/palette.rs` is a custom node.

**Proposal:** a selection callback that is given the button.

## G11 — Touch, pen and pressure

`Event` (`xui-core/src/backend/event.rs`) has no touch, pen or pressure.

**Workaround:** none; the editor works with the mouse only.

**Proposal:** a pointer event with its source and pressure.

## G12 — Reading the app in a test

`xui_canvas::snapshot::render_with` owns the app and gives a test only the
`Stage`, so a test can drive the window but not read the model.

**Workaround:** `view::Observer`, a mirror of the state that the app updates after
every message. The host passes it with `Setup::with_observer`.

**Proposal:** access to the app from the `Stage`.

## G16 — Tooltips for the cells of a custom node

`Tooltip::attach` belongs to a whole node, so it cannot name one cell of the tool
grid.

**Workaround:** the grid reports the hovered tool (`Msg::HintTool`) and the status
bar shows its name and key, for example `Rectangle (O)`.

**Proposal:** a tooltip whose text and position follow the pointer in the node.

## G17 — Custom content in a `Dialog`

`Dialog` holds a message and at most one entry, so the colour editor, Layer
Properties, Resize, Canvas Size and the adjustments cannot be dialogs.

**Workaround:** each is a titled frame in the window (`view/coloredit.rs`,
`view/layerprops.rs`, `view/dialogs/`). `PaintApp::update` drops every message
that is not the open frame's own, and the key hook routes Enter and Esc to it.

**Proposal:** a dialog that mounts a layout.

## G18 — Pictures and controls in `ListView` rows

A `ListView` row is text cells and at most one icon (`ListModel::icon`), drawn in
the theme's colour. It cannot show a thumbnail or have a second part to click.

**Workaround:** the Layers panel (`view/layers.rs`) is a custom node that paints
and hit-tests its own rows.

**Proposal:** cells that hold an image or a toggle, and report the part clicked.

## G19 — Alpha in `ColorPanel`

`ColorPanel` edits RGB only.

**Workaround:** the colour editor has an Alpha slider under the panel, and the app
keeps the colour's alpha when the panel reports a change
(`view/app/colors.rs`).

**Proposal:** an optional alpha strip and field in the panel.

## G20 — A `RadioGroup` in a hidden frame

A layout hides a frame's content by each widget's id, and a `RadioGroup` answers
with the id of its first option. The other options stay visible, and keep taking
clicks, over whatever the frame covers.

**Workaround:** `show_radio` in `view/dialogs/mod.rs` shows and hides the options
after the first.

**Proposal:** a way for a widget to name all of its nodes to the layout.
