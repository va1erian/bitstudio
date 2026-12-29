# Third-party code

BitStudio is GPL-3.0-or-later ([`LICENSE`](LICENSE)). This file records the
third-party code taken into the tree or linked from git.

## xui and xui-paint

- **xui** (`xui`, `xui-core`, `xui-canvas`, `xui-d2d`, `xui-code-editor`,
  `xui-markdown`), the GUI
  toolkit:
  https://github.com/va1erian/xui at rev
  `efebe342855ad45a30b6c523f9d2f701f71fdd03`, MIT, Copyright (c) 2026 Valerian.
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

## starpsx

The PlayStation emulator core used by `rivet-emu` (`starpsx-core`, and its
`starpsx-renderer`, `cue` and `procmac`): https://github.com/va1erian/starpsx at rev
`e764331277bad3c540a281bec16e6a41c0822653`, GPL-3.0. A fork of
https://github.com/kaezrr/starpsx at rev `cf0b175c31fbd1d0a6ca419481e3d41d414718e0`,
with the changes that `docs/ps1-hardware.md` describes. Git dependencies; not
copied into this tree. It is started without a BIOS of Sony's: a few
instructions of our own stand in for it.

## RustyN64

The Nintendo 64 emulator core used by `rivet-emu` (`rustyn64-core`, and its
`rustyn64-cpu`, `rustyn64-rsp`, `rustyn64-rdp`, `rustyn64-audio`, `rustyn64-cart` and
`rustyn64-snapshot`): https://github.com/va1erian/RustyN64 at rev
`21c65846943f5ee17f2408e0920a5a1cabcaa2e1`, MIT or Apache-2.0, by DoubleGate. A fork of
https://github.com/doublegate/RustyN64 at rev `d43e5c9c`, with the changes that the
fork's `CHANGELOG.md` names. Git dependencies; not copied into this tree. It is started
without a ROM of Nintendo's.

## libdragon

https://github.com/DragonMinded/libdragon at rev `e356bf3`, the Unlicense, by Giovanni Bajo
and others:

- `crates/rivet-n64/boot/ipl3.z64` is its `boot/bin/ipl3_prod.z64`, the code that every
  cartridge we build begins with. The console starts nothing that is not signed.
- `crates/rivet-n64/microcode/triangle.rsp` calculates a triangle as `include/rsp_rdpq_tri.inc`
  does, with most of its instructions.
- The numbers of instructions and commands in `src/rsp/ops.rs` and `src/rdp.rs` there are those
  of `include/rsp.inc` and `include/rdpq_macros.h`.

## Recordings of the example games

The files in `samples` of the example games are notes of MuseScore_General.sf2, by Frank
Wen, Michael Cowgill, S. Christian Collins and others, MIT. The notices and the licence
are in [`LICENSE-SAMPLES.md`](LICENSE-SAMPLES.md). Those of
`examples/sampler` are computed by `tools/make_samples.py`.
