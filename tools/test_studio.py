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
import threading
import time
import zipfile
from collections.abc import Callable, Iterator
from contextlib import contextmanager

from playwright.sync_api import Browser, BrowserContext, Page, sync_playwright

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
        self.keys("Home", *["ArrowDown"] * number, "Enter")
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
        caret = again.state()["caret"]
        assert caret[1] == len("let mut _oops: u8 = 7;") + 1, caret
        again.fine()


def main() -> int:
    options = {"executable_path": sys.argv[1]} if len(sys.argv) > 1 else {}
    tests = [edits, plays, debugs, listens, exports, moves, scales, second_tab]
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
