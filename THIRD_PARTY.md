# Third-party code

BitStudio is GPL-3.0-or-later ([`LICENSE`](LICENSE)). This file records the
third-party code taken into the tree or linked from git.

## xui and xui-paint

- **xui** (`xui`, `xui-core`, `xui-canvas`, `xui-d2d`, `xui-code-editor`,
  `xui-markdown`), the GUI
  toolkit:
  https://github.com/va1erian/xui at rev
  `4f1411be96bfa300e664c3748a80ec4edd1684d1`, MIT, Copyright (c) 2026 Valerian.
  A git dependency; not copied into this tree.
- **xui-paint**, the picture editor, in `crates/xui-paint`: started as a copy
  of lazyOS's (https://github.com/va1erian/lazyos, `xui-app/crates/paint`, GPL-3.0-or-later)
  at rev `289762bc49930a1a5ed128341551cd13cf1efe83`, itself copied from xui's
  `crates/xui-paint` (MIT, licence text in `crates/xui-paint/LICENSE`). It is
  maintained here and no longer follows either.

## jgenesis

The Mega Drive and Super Nintendo emulator cores used by `rivet-emu`:
https://github.com/jsgroth/jgenesis at rev
`a99fea6940d8d75abdae4bb93bcefcb04db936e8`, GPL-3.0. Git dependencies; not
copied into this tree.
