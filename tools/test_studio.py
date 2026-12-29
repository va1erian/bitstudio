"""Uses BitStudio in `target/site/studio` in a headless Chromium: edits, builds, runs,
debugs, listens, stores, downloads and uploads, at several display scales.

Needs `pip install playwright` and `playwright install chromium`.

usage: python tools/test_studio.py [path of a Chromium]
"""

import io
import pathlib
import sys
import tempfile
import time
import zipfile
from collections.abc import Iterator
from contextlib import contextmanager

from playwright.sync_api import Browser, BrowserContext, Route, sync_playwright

import studio_trouble
from studio_page import (BUILD, CONSOLES, DETACH, EDITOR, FILE, FLAGS, PROJECT, RUN, SIZE, TARGET,
                         Studio, even, put, runs, served, speed, visitor, watch_turns)


def edits(browser: Browser, url: str) -> None:
    """What is typed is checked and, once saved, there after a reload."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        page = studio.page
        page.mouse.click(*EDITOR)
        studio.keys("Control+End", "Enter")
        page.keyboard.type("let mut _oops: u8 = nothing;")
        # A slow computer checks half of the line first, and finds another mistake in that.
        studio.until("a mistake is found", lambda s: "nothing" in "".join(s["problems"]))
        studio.keys(*["Backspace"] * len("nothing;"))
        page.keyboard.type("7;")
        studio.until("it is mended", lambda s: not s["problems"] and not s["checking"])
        assert studio.state()["tabs"] == [["src/main.rv", True]]
        studio.keys("Control+s")
        studio.until("it is saved", lambda s: s["tabs"] == [["src/main.rv", False]])
        studio.fine()
        page.close()
        again = Studio(context, url, "bricks")
        again.page.mouse.click(*EDITOR)
        again.keys("Control+End")
        end = len("let mut _oops: u8 = 7;") + 1
        again.until("the line is still there", lambda s: s["caret"][1] == end)
        again.fine()


# A game that counts, in what it saves, how often it was run.
COUNTING = """let mut runs: u8 = 0;
on start {
    if save.open(0, 1) { runs = save.byte(0); }
    save.begin(0, 1); save.byte(runs + 1); save.end();
}
system tell { log(runs as i32); }
"""


def plays(browser: Browser, url: str) -> None:
    """Games run at full speed on each machine, take keys and keep what they save."""
    with visitor(browser) as context:
        watch_turns(context)
        studio = Studio(context, url, "bricks")
        for machine in (0, *CONSOLES.values()):
            studio.target(machine)
            studio.run()
            # A browser compiles what is run often once more, which takes a moment.
            studio.page.wait_for_timeout(1000)
            rate, busy, words = speed(studio)
            print(f"  machine {machine}: {words}", flush=True)
            # Where the computer is too slow for it, the game leaves it no time to spare.
            assert rate >= 55 or (busy >= 0.85 and rate >= 25), words
        studio.keys("Shift+F5")
        studio.until("the game has stopped", lambda s: s["frames"] is None)
        put(studio, "runs", {"rivet.toml": 'title = "Runs"\n', "src/main.rv": COUNTING})
        studio.fine()
        studio.page.close()
        for run in range(3):
            studio = Studio(context, url, "runs")
            # Only the PC has a log.
            studio.target(0)
            for again in range(2):
                studio.run()
                wanted = str(run * 2 + again)
                studio.until(f"it was run {wanted} times", lambda s: s["console"][-1] == wanted)
                studio.keys("Shift+F5")
                studio.until("the game has stopped", lambda s: s["frames"] is None)
            # What it saved is on its way to the page until the worker is done.
            studio.page.wait_for_timeout(200)
            studio.fine()
            studio.page.close()


# Logs what is held.
HANDS = """system tell {
    if pad.a { log(1); } else if pad.start { log(2); } else { log(0); }
}
"""

# A controller that the test presses, as there is none to plug in.
CONTROLLER = """
  window.down = new Set();
  const pad = (fields) => Object.create(Gamepad.prototype, Object.fromEntries(
    Object.entries(fields).map(([name, get]) => [name, { get }])));
  const button = (i) => Object.create(GamepadButton.prototype, {
    pressed: { get: () => down.has(i) }, touched: { value: false },
    value: { get: () => Number(down.has(i)) } });
  const buttons = Array.from({ length: 17 }, (_, i) => button(i));
  const first = pad({ index: () => 0, connected: () => true, id: () => "test",
    mapping: () => "standard", axes: () => [0, 0, 0, 0], buttons: () => buttons,
    timestamp: () => performance.now() });
  navigator.getGamepads = () => [first];
"""


def takes_hands(browser: Browser, url: str) -> None:
    """Keys and controllers reach the game, and let go of it."""
    with visitor(browser) as context:
        context.add_init_script(CONTROLLER)
        studio = Studio(context, url)
        put(studio, "hands", {"rivet.toml": 'title = "Hands"\n', "src/main.rv": HANDS})
        studio.page.close()
        studio = Studio(context, url, "hands")
        studio.run()
        logs = lambda what: studio.until(what, lambda s: s["console"][-1] == what, 3)
        logs("0")
        studio.page.keyboard.down("z")
        logs("1")
        studio.page.keyboard.up("z")
        logs("0")
        studio.page.evaluate("down.add(9)")
        logs("2")
        studio.page.evaluate("down.clear()")
        logs("0")
        studio.fine()


def debugs(browser: Browser, url: str) -> None:
    """A breakpoint stops the game, which goes on step by step."""
    with visitor(browser) as context:
        studio = Studio(context, url)
        source = "let mut count: u16 = 0;\nsystem tally {\n    count += 1;\n    count += 2;\n}\n"
        put(studio, "steps", {"rivet.toml": 'title = "Steps"\n', "src/main.rv": source})
        studio.page.close()
        studio = Studio(context, url, "steps")
        studio.page.mouse.click(*EDITOR)
        studio.keys("Control+Home", "ArrowDown", "ArrowDown", "F9")
        studio.until("a breakpoint", lambda s: s["breakpoints"] == ["src/main.rv:3"])
        studio.keys("Control+F5")
        at = lambda line: lambda s: s["debugger"]["marked"] == f"src/main.rv:{line}"
        studio.until("the game stops at it", at(3))
        studio.keys("F10")
        state = studio.until("one step on", at(4))
        assert any("count = 1" in row for row in state["debugger"]["variables"]), state["debugger"]
        studio.keys("Shift+F5")
        studio.fine()


# Lets `heard()` say how loud the loudest sample was since it was asked last.
LISTEN = """(() => {
  const connect = AudioNode.prototype.connect;
  const analysers = [];
  AudioNode.prototype.connect = function (to, ...rest) {
    if (to instanceof AudioDestinationNode) {
      const analyser = this.context.createAnalyser();
      analyser.fftSize = 32768;
      analysers.push(analyser);
      connect.call(this, analyser);
    }
    return connect.call(this, to, ...rest);
  };
  globalThis.heard = () => Math.max(0, ...analysers.map((analyser) => {
    const samples = new Float32Array(analyser.fftSize);
    analyser.getFloatTimeDomainData(samples);
    return samples.reduce((most, sample) => Math.max(most, Math.abs(sample)), 0);
  }));
})()"""


def listens(browser: Browser, url: str) -> None:
    """A game, a song and a recording are heard."""
    with visitor(browser) as context:
        context.add_init_script(LISTEN)
        studio = Studio(context, url, "sampler")
        page = studio.page
        heard = lambda: page.evaluate("heard()")
        page.mouse.dblclick(90, 298)
        studio.until("the sounds are open", lambda s: s["current"] == "src/sound.snd")
        page.mouse.click(*EDITOR)
        studio.keys("F6")
        studio.until("they are listed", lambda s: s["pieces"])
        studio.keys("F8")
        studio.until("a song plays", lambda s: s["playing"] and s["playing"][1] > 60)
        assert heard() > 0.01, "the song is silent"
        studio.keys("F8")
        page.mouse.dblclick(90, 166)
        studio.until("a recording is open", lambda s: s["current"].endswith("choir.wav"))
        studio.keys("Shift+F5")
        studio.fine()


def exports(browser: Browser, url: str) -> None:
    """What is made comes as a download."""
    with visitor(browser) as context, tempfile.TemporaryDirectory() as folder:
        studio = Studio(context, url, "bricks")
        page = studio.page
        page.wait_for_function("bitstudio.has('/players/rivet-player.html')")
        with page.expect_download() as page_made:
            studio.menu(BUILD, "w")
        assert page_made.value.suggested_filename == "brick-storm.html"
        context_page = context.new_page()
        # A browser shows a file as a page only by its name.
        page_file = pathlib.Path(folder) / "game.html"
        page_made.value.save_as(page_file)
        context_page.goto(page_file.as_uri())
        assert context_page.title() == "Brick Storm", context_page.title()
        context_page.close()
        page.wait_for_function("bitstudio.has('/players/rivet-player.exe')")
        with page.expect_download() as program:
            studio.menu(BUILD, "e")
        assert program.value.suggested_filename == "brick-storm.exe"
        assert pathlib.Path(program.value.path()).read_bytes().startswith(b"MZ")
        studio.target(1)
        with page.expect_download() as rom:
            studio.menu(RUN, "w")
        assert rom.value.suggested_filename == "brick-storm.md"
        # The header of a cartridge: the ROM header at $100 starts with the console's name.
        assert pathlib.Path(rom.value.path()).read_bytes()[0x100:0x104] == b"SEGA"
        studio.run()
        with page.expect_download() as shot:
            studio.menu(RUN, "c")
        assert pathlib.Path(shot.value.path()).read_bytes().startswith(b"\x89PNG")
        studio.fine()


def hands_out_discs(browser: Browser, url: str) -> None:
    """A disc is two files, and one is worth nothing without the other."""
    box = "point a -1 1 0\npoint b 1 1 0\npoint c 0 -1 0\nface a b c #ff0000\n"
    source = 'let BOX = mesh("box.mesh"); let CAVES = stage(BOX); on start { screen.stage(CAVES); }'
    with visitor(browser) as context:
        studio = Studio(context, url)
        put(studio, "caves", {"rivet.toml": 'title = "Caves"\nkind = "3d"\n',
                              "src/main.rv": source, "box.mesh": box})
        studio.page.close()
        studio = Studio(context, url, "caves")
        studio.target(1)
        with studio.page.expect_download() as disc:
            studio.menu(RUN, "w")
        assert disc.value.suggested_filename == "caves.zip", disc.value.suggested_filename
        with zipfile.ZipFile(disc.value.path()) as packed:
            assert sorted(packed.namelist()) == ["caves.bin", "caves.cue"], packed.namelist()
            assert b"caves.bin" in packed.read("caves.cue")
        studio.fine()


def moves(browser: Browser, url: str) -> None:
    """A project goes out as an archive and comes back in, and a bad one is refused."""
    with visitor(browser) as context:
        studio = Studio(context, url, "yard")
        page = studio.page
        with page.expect_download() as made:
            studio.menu(PROJECT, "d")
        archive = pathlib.Path(made.value.path()).read_bytes()
        assert made.value.suggested_filename == "yard.zip"
        assert "rivet.toml" in zipfile.ZipFile(io.BytesIO(archive)).namelist()
        file = {"name": "mine.zip", "mimeType": "application/zip", "buffer": archive}
        with page.expect_file_chooser() as chooser:
            studio.menu(FILE, "u")
        chooser.value.set_files(file)
        studio.until("it is open again", lambda s: s["status"].endswith("/projects/mine"))
        with page.expect_file_chooser() as chooser:
            studio.menu(FILE, "u")
        chooser.value.set_files({**file, "buffer": archive[:500]})
        studio.until("a damaged one is refused", lambda s: s["form"])
        studio.fine()


@contextmanager
def display(browser: Browser, scale: float) -> Iterator[BrowserContext]:
    """A visitor whose display has this scale. A context only pretends to have one: elements
    are then put on whole pixels of the style sheet and not of the display."""
    flags = [*FLAGS, f"--force-device-scale-factor={scale}",
             f"--window-size={SIZE['width']},{SIZE['height']}"]
    path = sys.argv[1] if len(sys.argv) > 1 else None
    real = browser.browser_type.launch(args=flags, executable_path=path)
    try:
        yield real.new_context(no_viewport=True)
    finally:
        real.close()


def scales(browser: Browser, url: str) -> None:
    """Every pixel of a game is as large as the others, whatever the display."""
    for scale in (1, 1.25, 1.5, 2, 3):
        with display(browser, scale) as context:
            studio = Studio(context, url, "bricks")
            studio.run()
            studio.page.wait_for_timeout(150)
            found = runs(studio.page)
            assert found, f"the game has no canvas at {scale}"
            assert even(found), f"uneven pixels at {scale}: {found}"
            # A frame must not cost more on a finer display.
            assert found["pixels"] <= 320 * 240, f"a large canvas at {scale}: {found}"
            # The picture stays when a menu lies over it, and after it.
            studio.page.mouse.click(*TARGET)
            studio.until("the list is over the game",
                         lambda _: runs(studio.page) is None, 5)
            studio.keys("Escape")
            studio.until("the game comes back", lambda _: even(runs(studio.page)), 5)
            studio.fine()


def gives_way(browser: Browser, url: str) -> None:
    """The game's picture lies under a dialog, and is back after it, also of a paused game."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        page = studio.page
        canvas = lambda: even(runs(page))
        studio.run()
        for paused in (False, True):
            if paused:
                studio.menu(RUN, "p")
            for name, ask in (("a form", lambda: studio.menu(PROJECT, "s")),
                              ("the file dialog", lambda: studio.keys("Control+o"))):
                assert canvas(), "the game has no canvas"
                ask()
                studio.until(f"{name} is over the game", lambda _: runs(page) is None, 5)
                studio.keys("Escape")
                studio.until(f"the game is back after {name}", lambda _: canvas(), 5)
        studio.fine()


def rescales(browser: Browser, url: str) -> None:
    """The window moves to a finer display and back while a game runs."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        page = studio.page
        studio.run()
        display = context.new_cdp_session(page)
        # Playwright's own would set the scale back to the one it knows.
        shot = lambda: display.send("Page.captureScreenshot", {"format": "png"})["data"]
        for scale in (2, 1.5, 3, 1):
            display.send("Emulation.setDeviceMetricsOverride",
                         {**SIZE, "deviceScaleFactor": scale, "mobile": False})
            # The window follows with its next frame, and the old picture is even, too.
            page.wait_for_function("""(scale) => {
              const canvas = document.querySelector("canvas:not([data-raw-handle])");
              const { width, height } = canvas.getBoundingClientRect();
              return devicePixelRatio === scale && canvas.width === Math.round(width * scale)
                && canvas.width === innerWidth * scale && canvas.height === Math.round(height * scale);
            }""", arg=scale, timeout=5000)
            page.wait_for_timeout(150)
            studio.until(f"even pixels at {scale}", lambda _: even(runs(page, shot())), 5)
            # A click is where it was: on the start of the fifth line, then the ninth.
            for line in (5, 9):
                page.mouse.click(256, 110 + 16 * (line - 1))
                studio.until(f"line {line} at {scale}", lambda s: s["caret"] == [line, 1], 3)
        studio.fine()


def open_map(studio: Studio) -> None:
    """Opens the first map of Brick Storm in a tab."""
    studio.page.mouse.dblclick(110, 408)
    studio.until("the map is open", lambda s: s["current"] == "maps/level1.map")
    # Its buttons are in their places a frame later.
    studio.page.wait_for_timeout(300)


def keeps(browser: Browser, url: str) -> None:
    """The browser asks before changes are lost, also those of a map in its tab or window."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        page, asked = studio.page, []
        page.on("dialog", lambda dialog: (asked.append(dialog.type), dialog.dismiss()))

        def leave() -> list[str]:
            asked.clear()
            page.close(run_before_unload=True)
            page.wait_for_timeout(300)
            return list(asked)

        open_map(studio)
        # Another tile than the one that is there.
        page.mouse.click(270, 352)
        page.mouse.click(500, 380)
        studio.until("the map is changed", lambda s: s["tabs"][-1] == ["maps/level1.map", True], 3)
        assert leave() == ["beforeunload"], "a changed map is lost"
        page.mouse.click(*DETACH)
        page.wait_for_selector(".xui-float")
        assert leave() == ["beforeunload"], "it is lost in its window"
        studio.keys("Control+s")
        page.wait_for_timeout(200)
        # Now it goes without a word, which the browser says by closing it.
        with page.expect_event("close", timeout=3000):
            page.close(run_before_unload=True)
        assert len(asked) == 1, asked
        studio.fine()


def refreshes(browser: Browser, url: str) -> None:
    """Examples that changed on the site are replaced, but not where the user did too."""
    with visitor(browser) as context:
        studio = Studio(context, url)
        put(studio, "bricks", {"src/main.rv": "// mine"})
        put(studio, "yard", {"build/pc/made.txt": "made"})
        studio.page.close()

        def renewed(route: Route) -> None:
            contents = route.fetch().json()
            contents["examples"] = dict.fromkeys(contents["examples"], "new")
            route.fulfill(json=contents)

        packed = io.BytesIO()
        with zipfile.ZipFile(packed, "w") as archive:
            archive.writestr("rivet.toml", 'title = "Renewed"\n')
            archive.writestr("src/main.rv", "// new")
        context.route("**/contents.json*", renewed)
        context.route("**/examples/*.zip*", lambda route: route.fulfill(body=packed.getvalue()))
        for name, title in (("bricks", "Brick Storm"), ("yard", "Renewed")):
            studio = Studio(context, url, name)
            state = studio.until(f"{name} is open", lambda s: s["project"])
            assert state["project"] == title, state["project"]
            studio.page.close()


def closes(browser: Browser, url: str) -> None:
    """The code has the keyboard again once the window of a map is closed."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        page = studio.page
        open_map(studio)
        page.mouse.click(*DETACH)
        page.wait_for_selector(".xui-float")
        # Down, so that some of the code is to be seen.
        page.mouse.move(600, 98)
        page.mouse.down()
        page.mouse.move(600, 500)
        page.mouse.up()
        page.mouse.click(256, 110)
        studio.until("the code has the keyboard", lambda s: s["caret"] == [1, 1])
        # Its tiles, which take the keyboard there.
        page.mouse.click(110, 306 + 402)
        page.click(".xui-close")
        page.wait_for_selector(".xui-float", state="detached")
        page.keyboard.type("//")
        studio.until("it types", lambda s: s["caret"] == [1, 3], 3)
        studio.fine()


def second_tab(browser: Browser, url: str) -> None:
    """A second tab waits, as both would write the same files."""
    with visitor(browser) as context:
        first = Studio(context, url)
        page = context.new_page()
        page.goto(url)
        page.get_by_text("open in another tab").wait_for()
        first.page.close()
        page.wait_for_function("document.getElementById('notice').hidden")


def main() -> int:
    options = {"executable_path": sys.argv[1]} if len(sys.argv) > 1 else {}
    tests = [edits, plays, takes_hands, debugs, listens, exports, hands_out_discs,
             moves, scales, gives_way, rescales, keeps, refreshes, closes, second_tab,
             *studio_trouble.TESTS]
    with served() as url, sync_playwright() as playwright:
        browser = playwright.chromium.launch(args=FLAGS, **options)
        for test in tests:
            began = time.monotonic()
            test(browser, url)
            print(f"{test.__name__}: ok in {time.monotonic() - began:.1f} s", flush=True)
        browser.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
