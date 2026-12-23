# Third-party code

BitStudio is GPL-3.0-or-later ([`LICENSE`](LICENSE)). This file records the
third-party code taken into the tree or linked from git.

## xui and xui-paint

- **xui** (`xui`, `xui-core`, `xui-canvas`, `xui-code-editor`), the GUI toolkit:
  https://github.com/va1erian/xui at rev
  `7eca0cc1635afcfd952d0e516cb07a032a690a25`, MIT, Copyright (c) 2026 Valerian.
  A git dependency; not copied into this tree.
- **xui-paint**, the picture editor, vendored in `vendor/xui-paint`: copied from
  lazyOS (https://github.com/va1erian/lazyos, `xui-app/crates/paint`) at rev
  `289762bc49930a1a5ed128341551cd13cf1efe83`. lazyOS is GPL-3.0-or-later. The
  crate has no `license` key of its own; its manifest there says it was copied
  from xui's `crates/xui-paint` (library only, MIT), whose licence text is in
  `vendor/xui-paint/LICENSE`. It is used here as part of a GPL-3.0-or-later
  program, which both licences allow. Sources are unmodified; the changes to the
  manifest are listed at its top.

## jgenesis

The Mega Drive and Super Nintendo emulator cores used by `rivet-emu`:
https://github.com/jsgroth/jgenesis at rev
`a99fea6940d8d75abdae4bb93bcefcb04db936e8`, GPL-3.0. Git dependencies; not
copied into this tree.
