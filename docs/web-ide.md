# BitStudio in a browser

<https://va1erian.github.io/bitstudio/studio/> is BitStudio itself, not a second one: the
window, the editors, the compilers and the emulators are the code of the PC version,
compiled to one WebAssembly file of 20 MB (6 MB on the way).

## In short

- **Always up to date.** Each push to `main` builds the page, tests it in a browser and
  only then publishes it, beside the demo games (`.github/workflows/pages.yml`).
- **Everything runs in the visitor's browser.** The site only hands out files, so it can be
  hosted on GitHub Pages. Projects stay in the browser and are never sent anywhere.
- **The window never waits.** Checks, builds, games and sound previews run in web workers.
- **One code base.** What differs between a PC and a page is chosen in a few modules,
  listed [below](#where-the-two-differ). A feature added to the IDE is in both.
- **Sharp on every display.** The window is drawn in the pixels of the display at any scale,
  and a game's picture in whole pixels of its own.

## How it works

```text
 page (main thread)                          web workers, each the same program
+----------------------------------+        +----------------------------------+
| studio.js   loads, starts        |  jobs  | check, measure, build            |
| the window: bitstudio on xui     |------->| game: machine or debugger        |
|   pixels -> canvas               |<-------| preview of songs and recordings  |
| files in memory                  | answers+----------------------------------+
|   | changes                      | changed files   | sound, straight there
|   v                              |                 v
| storage.js -> IndexedDB          |          speaker.js (AudioWorklet)
+----------------------------------+
```

**Files.** The program reads and writes through `rivet-files`. On a PC that is the disk; in a
page it is a tree in memory. The page's tree is the one that counts: each worker starts with a
copy, changes go to the page and from there to the other workers and to IndexedDB, in the same
turn in which they happen. The browser stores them later, one transaction after the other. So the
examples of a first visit are stored before the window opens, each in one: nothing that the user
saves waits behind them. A page that is closed while a change is still being stored asks first, if
the user has clicked or typed in it: browsers ask for no other page.

**Workers.** `bitstudio-page` starts a worker for a *role* (`check`, `build`, `game`, ...) and sends it
messages, written with `bincode`. What arrives is read as untrusted: bad bytes are an error. A
panic in a worker is reported and ends that worker only, as `catch_unwind` does for a thread on a PC.
No memory is shared, which would need HTTP headers that GitHub Pages cannot send.

**Turns.** A thread may wait, a worker may not: it would not hear its messages. So each loop
(game, debugger, preview) is a function that does what is due and returns when it wants to go on.
On a PC a thread calls it, in a worker a timer (`Pump`).

**The game's picture** has a canvas of its own over the panel. It is as small as the picture, and
the browser enlarges it with the style sheet, so that a frame costs the same at any size of the
panel. The window paints the picture only while that canvas cannot be seen: xui hides it while a menu
or a dialog lies over it. Then rows are copied (`ui/enlarged.rs`), as xui's own way to enlarge looks up each pixel.

**Versions.** `index.html` names the hash of the whole site, and every part is fetched with it, so
that parts of two versions never meet. The server has the newest version only, so a page fetches
all it will need when it opens, and one that is open while the site is deployed goes on working.
The examples have hashes too: one that changed on the site is replaced in the browser, unless the
user has changed theirs or has a project of their own by that name.

**Trouble.** What cannot be loaded and is not needed to start, such as an example or the players for
"Export", comes with the next visit. If the browser refuses to store files, a strip at the bottom says
so and the menus stay free for a download. An example that was refused is stored whole with the next
change in it, or comes with the next visit: a part of its files would pass for a project of the user.
Of a project of the user what fits is stored, and the rest is tried again with each change. A worker that dies is told of and replaced.

## Where the two differ

| | PC | Page |
|---|---|---|
| `bitstudio/src/jobs`, `game/{thread,web}.rs`, `bitstudio-sound/src/preview` | threads | workers |
| `rivet-files` | the disk | a tree in memory |
| `rivet-machine/src/audio` | the sound card | an AudioWorklet |
| `bitstudio/src/ui/outside` | folders, other programs | uploads, downloads, the examples |
| `bitstudio-editors/src/picture` | the system's clipboard | the page's |
| xui's backend | Direct2D or winit | `web` |

Not in a page: external emulators, and windows outside of the page (they float inside it). "Open
folder" is *Project > Download project*, which *File > Upload project* reads again. The browser keeps
some keys, such as <kbd>Ctrl</kbd>+<kbd>N</kbd>, for itself; the menus have everything.

## Limits

- Projects are in one browser on one computer, all in `/projects`. Clearing its data deletes them, so download
  what matters. Private windows forget everything.
- One tab at a time: a second one waits, as both would write the same files.
- If the window itself crashes, what was not saved is lost. The browser asks before a page with
  unsaved changes is closed.
- It is tested in Chromium. There is no screen reader support, as the page is a picture.

## Working on it

```bash
python tools/install_web_tools.py          # once
python tools/build_studio.py               # into target/site/studio
python -m http.server -d target/site       # then open localhost:8000/studio/
python tools/test_studio.py                # needs playwright
```

`tools/test_studio.py` edits, runs, plays with keys and a controller, debugs, listens, exports,
uploads and reloads, at 1, 1.25, 1.5, 2 and 3 pixels to a unit, and while the window moves between
such displays. `tools/studio_trouble.py` has its tests of what goes wrong. For the players that
"Export" needs, run `tools/build_site.py` instead, as the workflow does. `?open=bricks`
opens a project.

The study that came before, with what was measured, is [web-ide-plan.md](web-ide-plan.md).
