# Plan: BitStudio in a browser

Status: carried out; [web-ide.md](web-ide.md) says how it works now. This is the study that came
first, backed by a throwaway prototype. What was done differently:

- Files are kept in IndexedDB, not OPFS: writing there needs no worker in any browser.
- A game's picture has a plain canvas **over** the window's, not a WebGL canvas under it. xui
  hides it while something lies over it.
- Real folders (`showDirectoryPicker`) and a copy of unsaved edits after a crash were left out.
- Only Chromium is tested.

The study was made from BitStudio `d5ccee94` and xui `efebe34`.

## In short

- **It works.** The prototype is the real IDE, not a rewrite: BitStudio, xui, the Rivet
  compiler, the packers and the emulators, compiled to one WebAssembly file. In a
  Chromium page it edited, checked, built, ran and debugged *Brick Storm*, and ran it as a
  Mega Drive ROM.
- **The output is the same.** 13 pairs of project and machine gave the same ROM and the
  same picture after 360 frames as the PC version, by hash (WebAssembly in Bun, no input).
- **It is fast enough.** The slowest console took 6 ms for a frame (95th percentile
  7.1 ms) of the 16.7 ms there are. Building Emberfall for a Super Nintendo takes 1.0 s,
  against 0.9 s on the PC.
- **The change is small in the code, and mostly in the platform layer.** The prototype
  changed about 270 lines of existing code and added a 190-line browser backend for xui. A finished
  version needs more: workers, storage, sound, clipboard and text input.
- **Recommended:** keep one code base. Run the UI on the page's main thread, and the
  checker, builds and games in Web Workers that exchange messages. This needs stable
  Rust only and can be hosted on GitHub Pages, where the demo games are today.
- **"The same features" holds with five exceptions** that a browser imposes: external
  emulators, real OS windows, a few shortcuts, live access to a folder outside Chromium,
  and a "show in Explorer" command. Each has a replacement [below](#parity).

## How it fits together

The compiler never knew about an operating system: it takes files through a trait and
returns bytes. The IDE is a message loop that draws into a pixel buffer. So a port replaces
only what lies between them and Windows:

```text
 main thread                                workers (each its own WASM instance)
+---------------------------------+        +-------------------------------+
| BitStudio UI (same code)        | files, | check + build + measure       |
| xui widgets (same code)         | jobs   |   rivet-project, -compiler    |
| xui-canvas: new `web` backend   |------->+-------------------------------+
|   pixels -> <canvas>            |        | game: rivet-machine, debugger |
|   DOM events -> xui events      |<-------+-------------------------------+
| project files in memory         | results| sound preview                 |
+----------+----------------------+ frames +-------------------------------+
           | saves                  sound
   browser storage (OPFS)          WebGL canvas and AudioWorklet (rivet-web's)
```

- A project is loaded into memory when it opens. Code that reads files stays
  synchronous, and each save is also written to the browser's storage.
- A job carries the project's files to a worker, and its result comes back as a message. The
  desktop does the same with threads and `Proxy`.
- A game worker sends a picture and its sound per frame. The page shows the picture in a
  WebGL canvas, with the shader that exported web games use. That canvas lies **under** the
  IDE's, which leaves the Game panel transparent: on top, it would cover menus and
  lists that open over the panel.

## What was measured

On one Windows 11 PC. "Chromium" is the desktop app's built-in browser. Firefox and Safari were
**not** tried.

### Does it compile?

For `wasm32-unknown-unknown`, stable Rust 1.98, before any change:

| Compiles | Needs a feature of `getrandom` | Fails |
|---|---|---|
| `rivet-files`, `-compiler`, `-pc`, `-m68k`, `-w65816`, `-ps1`, `-raster`, `-machine`, `xui-paint`; xui without winit | `rivet-emu`, `rivet-project` | `bitstudio-editors` (`arboard`), `bitstudio` (`glutin`, `arboard`) |

Compiling is not enough: `std::fs` returns errors, and `Instant::now` and
`thread::spawn` panic at run time
([rustc](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html)).
The prototype stopped the first time the code editor was clicked, on an `Instant`.

### Compiler and machines

In a Web Worker in Chromium, against the native release build. The ROM hashes are the same again:

| Project | Check, PC → web | Build, PC → web | Frame, PC → web |
|---|---|---|---|
| Emberfall, PC | 113 → 168 ms | 25 → 53 ms | 0.5 → 0.5 ms |
| Emberfall, Mega Drive | 129 → 158 ms | 564 → 606 ms | 1.6 → 2.1 ms |
| Emberfall, Super Nintendo | 116 → 137 ms | 938 → 1012 ms | 2.5 → 3.5 ms |
| Yard, PlayStation | 3 → 6 ms | 3 → 9 ms | 3.5 → 6.0 ms |

The page's main thread was never held for more than 7 ms during these builds. A worker
in an endless loop was stopped at once, and a new one was ready in about 60 ms.

### The IDE

18.6 MB of WebAssembly, 5.5 MB with gzip, before any work on size. From a local server
it was ready in under half a second and used 25 MB of memory. Drawing in software, median and 95th percentile:

| | 1080p | 1080p, SIMD | 4K | 4K, SIMD |
|---|---|---|---|---|
| Repaint everything | 6.4 / 7.9 ms | 5.4 / 6.9 ms | 14 / 17 ms | 21 / 23 ms |
| Type a letter | 3.7 / 4.8 ms | 3.5 / 4.2 ms | 7.9 / 9.5 ms | 7.1 / 12 ms |
| Show a game frame | 11 / 32 ms | 5.2 / 15 ms | 37 / 107 ms | 15 / 40 ms |

Editing is fine in software. **A game in a large panel is not**, which is why the game
gets a WebGL canvas. The desktop uses Direct2D for the same reason. SIMD made the full 4K repaint
slower in both runs; the cause is unknown.

![The debugger stopped at a breakpoint, in a browser](images/web_ide_debugger.png)

![The map editor in a window inside the page](images/web_ide_map.png)

### What the prototype leaves out

It runs jobs and games on the main thread, one frame per screen refresh with no pacing.
It has no sound, keeps files in memory only, and has no picture clipboard. Workers were
tested on their own, with the compiler and the machines but without the IDE. The WebGL game view, storage and
sound in the IDE are designed here, not tested.

## Parity

*Seen* means that it worked in the prototype.

| Feature | In a browser | State |
|---|---|---|
| Code editor, highlighting, live problems | same | seen |
| Picture editor | same; pictures on the clipboard through the async API | opens |
| Map editor | same, in a window inside the page | seen, with saving |
| Sound editor and song preview | same, after a first click (browsers block sound before) | not tried |
| Guide | same | seen |
| Run on PC, Mega Drive, Super Nintendo, PlayStation | same | first two seen in the IDE, all four in a worker |
| Debugger: breakpoints, stepping, variables | same | seen |
| Controllers | same, with the code of `rivet-web` | not tried |
| New project, examples | same | not tried |
| Open a project | from browser storage or a zip; a real folder in Chrome and Edge | replaced |
| Build, export a ROM or a web page | a download | replaced |
| Export a PC program | a download; the page fetches a prebuilt player and attaches the game | replaced |
| Screenshot | a download | replaced |
| "Open folder" | download the project as a zip | **replaced** |
| Open ROM in an external emulator | download the ROM | **not possible** |
| Detached tabs, map and guide windows | windows inside the page, not on a second screen | **reduced** |
| Ctrl+N, Ctrl+W | the browser keeps them; other keys or the menu | **reduced** |
| Files changed by other programs | only with a real folder | **reduced** |

A real folder needs `showDirectoryPicker`, which Firefox and Safari lack
([MDN](https://developer.mozilla.org/en-US/docs/Web/API/Window/showDirectoryPicker)).
Text input with an IME needs a hidden text field; plain typing works without one.

## Choices

### How to run things in parallel

| | A. Workers with messages | B. Shared-memory threads | C. Emscripten |
|---|---|---|---|
| Rust | stable | nightly, with `std` rebuilt | not measured |
| Hosting | anywhere | needs COOP and COEP headers | needs them for threads |
| Code to change | jobs and results become messages | little in the jobs, but no blocking on the main thread | unknown |
| A crash in a job | ends that worker | ends the whole IDE | not measured |

**A.** The last row decides. On this target a panic aborts, so the `catch_unwind` that
protects the desktop IDE does nothing; a worker of its own gives that protection back.
B's needs are listed by
[wasm-bindgen](https://wasm-bindgen.github.io/wasm-bindgen/examples/raytrace.html) and
[MDN](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/SharedArrayBuffer).

A game can be paused in the debugger without shared memory: `rivet_pc::debug` can already
stop in the middle of a frame and go on, so the worker runs in slices and reads its
messages between them.

### Why not rewrite the UI in HTML

The editors, the sound editor and the IDE are some 35 000 lines on xui. A second UI would never
have the same features for long. The price of a canvas is that the browser cannot see
the text: no browser search, and no screen reader until xui offers an accessibility tree.

## What has to change

**xui**

1. A `web` feature in `xui-canvas`, beside `winit-backend`, with the browser backend. It
   belongs there because the scene and compositor are private.
2. The umbrella crate always turns winit on; make that a feature.
3. `run_app` ends the program when the backend returns, and a page must return to the
   browser. Add a way to start and stay alive.
4. Let the program name its monospace font, and bundle fonts whose licence allows it.
   The prototype borrowed Windows fonts, which may not be shipped.
5. `web-time` in place of `std::time::Instant`, also in the code editor and Markdown crates.
6. Paste: `clipboard_text` is synchronous, so fill it from the page's paste event.

**BitStudio and Rivet**

1. A file layer in `rivet-files` in place of about 85 direct uses of the file system:
   the disk on a PC, memory with write-through in a browser.
2. One `Jobs` interface with two implementations, threads and workers. `CheckRequest`,
   `BuildRequest`, their results and the debugger's messages need a serialised form.
   Data from a worker is read as untrusted: errors, never panics.
3. The game view, sound output and controllers behind the same kind of interface, sharing code with
   `rivet-web`.
4. A new `bitstudio-web` crate and page: starting, storage, downloads, zip.

## Milestones

Each ends with something to try, and the desktop IDE stays shippable throughout.

| | Work | Done when |
|---|---|---|
| 0 | xui: features, `web-time`, fonts, `run_app`, `web` backend | xui's `kitchen_sink` example runs in a page; pixel tests match the offscreen backend |
| 1 | File layer, on the PC only | All tests pass and no direct use of the file system is left outside the layer |
| 2 | `bitstudio-web` with the check and build worker | Type a mistake, see it; build each example and match the PC's ROM hashes |
| 3 | Game worker, WebGL view under the UI, pacing, sound, controllers | 60 frames a second at 4K for ten minutes, on a 60 and a 240 Hz screen, with no gaps in the sound; menus open over the game |
| 4 | Storage, zip, downloads, real folders | Reload the page and lose nothing; fill the quota and get an error, not a loss |
| 5 | Debugger over messages, sound editor preview, picture clipboard, IME, shortcuts | Every command in `ui/msg.rs` is tried and ticked in the parity table |
| 6 | Size, loading screen, Firefox and Safari, publishing | `tools/test_site.py` drives the IDE in the three engines |

Milestones 0 and 1 are worth having even if the port stops there. Milestone 3 holds the
largest unknown, so its game worker and WebGL view should be tried first, on the prototype.

## Risks

| Risk | Answer |
|---|---|
| A panic in the UI ends the page and unsaved work with it | Write unsaved edits to storage every few seconds; offer them after a reload |
| The browser clears its storage | Ask for `navigator.storage.persist()`; make "download as zip" easy to find |
| Two tabs open the same project and overwrite each other | One tab holds a Web Lock on the project; the other opens it for reading |
| Sound breaks up while the UI is busy | The game worker feeds the AudioWorklet directly through a `MessagePort` |
| `Instant`, threads or `std::fs` come back | A CI job builds for WebAssembly, and Clippy's `disallowed-methods` names them |
| Firefox or Safari are much slower | One warning: in Bun, which has Safari's engine, the first check of Emberfall took 1.7 s, against 0.17 s in Chromium. Measure at milestone 2, before the rest is built |
| Download size | 5.5 MB is the start; try `wasm-opt`, and leave the emulators in the worker's file |
