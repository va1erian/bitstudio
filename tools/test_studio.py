"""Uses BitStudio in `target/site/studio` in a headless Chromium: edits, builds, runs,
debugs, listens, stores, downloads and uploads, at several display scales.

Needs `pip install playwright` and `playwright install chromium`.

usage: python tools/test_studio.py [path of a Chromium]
"""

import functools
import http.server
import io
import json
import pathlib
import sys
import tempfile
import threading
import time
import zipfile
from collections.abc import Callable, Iterator
from contextlib import contextmanager

from playwright.sync_api import Browser, BrowserContext, Page, Route, sync_playwright

SITE = pathlib.Path(__file__).resolve().parent.parent / "target/site"
FLAGS = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]
SIZE = {"width": 1280, "height": 800}
# Where things are, in units that do not depend on the scale.
FILE, PROJECT, BUILD, RUN = (22, 14), (136, 14), (203, 14), (259, 14)
TARGET = (1200, 49)
EDITOR = (400, 550)
CONSOLES = {"Mega Drive": 1, "Super Nintendo": 2}

# How long each run of equal pixels is in the row of the game's canvas at `part` of its
# height, without those at its ends. A row of enlarged pixels has multiples of a factor.
RUNS = """(part) => {
  const canvas = document.querySelector("canvas[data-raw-handle]");
  const place = canvas.getBoundingClientRect(), scale = devicePixelRatio;
  if (canvas.hidden) return null;
  const row = Math.round(canvas.height * part);
  const pixels = canvas.getContext("2d").getImageData(0, row, canvas.width, 1).data;
  const runs = [];
  let length = 1;
  for (let x = 1; x < canvas.width; x++) {
    const same = [0, 1, 2, 3].every((i) => pixels[x * 4 + i] === pixels[x * 4 - 4 + i]);
    if (same) length++;
    else { runs.push(length); length = 1; }
  }
  return { runs: runs.slice(1), width: canvas.width,
           shown: Math.round(place.width * scale) };
}"""


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_: object) -> None:
        pass


@contextmanager
def served() -> Iterator[str]:
    handler = functools.partial(Quiet, directory=str(SITE))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    try:
        yield f"http://127.0.0.1:{server.server_port}/studio/"
    finally:
        server.shutdown()


class Studio:
    """The IDE in one tab."""

    def __init__(self, context: BrowserContext, url: str, project: str = "") -> None:
        self.problems: list[str] = []
        self.page = context.new_page()
        self.page.on("pageerror", lambda error: self.problems.append(str(error)))
        self.page.on("console", self.heard)
        self.page.goto(url + (f"?open={project}" if project else ""))
        self.page.wait_for_function("document.getElementById('notice').hidden")
        if project:
            self.until("the project is checked", lambda s: s["checks"] and not s["checking"])

    def heard(self, message: object) -> None:
        if message.type == "error":
            self.problems.append(message.text)

    def state(self) -> dict:
        return json.loads(self.page.evaluate("bitstudio.report()"))

    def until(self, what: str, right: Callable[[dict], object], seconds: float = 20) -> dict:
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            state = self.state()
            if right(state):
                return state
            self.page.wait_for_timeout(30)
        state = {key: value for key, value in self.state().items() if key != "files"}
        raise AssertionError(f"not so: {what}\n{state}\n{self.problems}")

    def keys(self, *keys: str) -> None:
        for key in keys:
            self.page.keyboard.press(key)

    def menu(self, menu: tuple[int, int], letter: str) -> None:
        self.page.mouse.click(*menu)
        self.page.wait_for_timeout(60)
        self.keys(letter)

    def target(self, number: int) -> None:
        """Chooses the machine `number` of the list."""
        self.page.mouse.click(*TARGET)
        self.page.wait_for_timeout(60)
        self.keys(*["ArrowUp"] * 3, *["ArrowDown"] * number, "Enter")
        self.page.wait_for_timeout(60)

    def run(self) -> dict:
        self.keys("F5")
        return self.until("the game runs", lambda s: (s["frames"] or 0) > 20)

    def fine(self) -> None:
        assert not self.problems, self.problems


@contextmanager
def visitor(browser: Browser, **options: object) -> Iterator[BrowserContext]:
    context = browser.new_context(**{"viewport": SIZE, "accept_downloads": True, **options})
    try:
        yield context
    finally:
        context.close()


def edits(browser: Browser, url: str) -> None:
    """What is typed is checked and, once saved, there after a reload."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        page = studio.page
        page.mouse.click(*EDITOR)
        studio.keys("Control+End", "Enter")
        page.keyboard.type("let mut _oops: u8 = nothing;")
        state = studio.until("a mistake is found", lambda s: s["problems"])
        assert "nothing" in state["problems"][0], state["problems"]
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


def put(studio: Studio, name: str, files: dict[str, str]) -> None:
    for path, text in files.items():
        studio.page.evaluate("([path, text]) => bitstudio.put(path, new TextEncoder().encode(text))",
                             [f"/projects/{name}/{path}", text])


def plays(browser: Browser, url: str) -> None:
    """Games run at full speed on each machine, take keys and keep what they save."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        for machine in (0, *CONSOLES.values()):
            studio.target(machine)
            studio.run()
            speed = studio.until("the speed is known", lambda s: s["frames"] > 80)["game_status"]
            assert int(speed.split()[0]) >= 50, speed
        studio.keys("Shift+F5")
        studio.until("the game has stopped", lambda s: s["frames"] is None)
        put(studio, "runs", {"rivet.toml": 'title = "Runs"\n', "src/main.rv": COUNTING})
        studio.page.wait_for_timeout(300)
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


def debugs(browser: Browser, url: str) -> None:
    """A breakpoint stops the game, which goes on step by step."""
    with visitor(browser) as context:
        studio = Studio(context, url)
        source = "let mut count: u16 = 0;\nsystem tally {\n    count += 1;\n    count += 2;\n}\n"
        put(studio, "steps", {"rivet.toml": 'title = "Steps"\n', "src/main.rv": source})
        studio.page.wait_for_timeout(200)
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


def scales(browser: Browser, url: str) -> None:
    """Every pixel of a game is as large as the others, whatever the display."""
    for scale in (1, 1.25, 1.5, 2, 3):
        with visitor(browser, device_scale_factor=scale) as context:
            studio = Studio(context, url, "bricks")
            studio.run()
            studio.page.wait_for_timeout(150)
            found = studio.page.evaluate(RUNS, 0.5)
            assert found, f"the game has no canvas at {scale}"
            assert found["width"] == found["shown"], f"the game is stretched at {scale}: {found}"
            factors = [n for n in range(2, 12) if all(run % n == 0 for run in found["runs"])]
            assert factors and len(found["runs"]) > 8, f"uneven pixels at {scale}: {found}"
            # The picture stays when a menu lies over it, and after it.
            studio.page.mouse.click(*TARGET)
            studio.page.wait_for_timeout(100)
            assert studio.page.evaluate(RUNS, 0.5) is None, "the list is under the game"
            studio.keys("Escape")
            studio.page.wait_for_timeout(100)
            assert studio.page.evaluate(RUNS, 0.5), "the game does not come back"
            studio.fine()


def rescales(browser: Browser, url: str) -> None:
    """The window moves to a finer display and back while a game runs."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        page = studio.page
        studio.run()
        display = context.new_cdp_session(page)
        for scale in (2, 1.5, 3, 1):
            display.send("Emulation.setDeviceMetricsOverride",
                         {**SIZE, "deviceScaleFactor": scale, "mobile": False})
            page.wait_for_function("""(scale) => {
              const canvas = document.querySelector("canvas[data-raw-handle]");
              const width = canvas.getBoundingClientRect().width;
              return canvas.width === Math.round(width * scale);
            }""", arg=scale, timeout=5000)
            page.wait_for_timeout(150)
            found = page.evaluate(RUNS, 0.5)
            assert any(all(run % n == 0 for run in found["runs"]) for n in range(2, 12)), found
            # A click is where it was: on the start of the fifth line, then the ninth.
            for line in (5, 9):
                page.mouse.click(256, 110 + 16 * (line - 1))
                studio.until(f"line {line} at {scale}", lambda s: s["caret"] == [line, 1], 3)
        studio.fine()


def keeps(browser: Browser, url: str) -> None:
    """The browser asks before unsaved changes are lost, also those in a map's window."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        page, asked = studio.page, []
        page.on("dialog", lambda dialog: (asked.append(dialog.type), dialog.dismiss()))

        def leave() -> list[str]:
            asked.clear()
            page.close(run_before_unload=True)
            page.wait_for_timeout(300)
            return list(asked)

        page.mouse.dblclick(110, 408)
        page.wait_for_timeout(300)
        # Another tile than the one that is there.
        page.mouse.click(110, 306)
        page.mouse.click(700, 500)
        page.wait_for_timeout(100)
        assert leave() == ["beforeunload"], "a changed map is lost"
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
        studio.page.wait_for_timeout(200)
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
    tests = [edits, plays, debugs, listens, exports, moves, scales, rescales, keeps, refreshes, second_tab]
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
