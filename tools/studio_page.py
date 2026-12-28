"""Drives BitStudio in a headless browser, for tools/test_studio.py."""

import functools
import http.server
import json
import pathlib
import threading
import time
from collections.abc import Callable, Iterator
from contextlib import contextmanager

from playwright.sync_api import Browser, BrowserContext, Route

SITE = pathlib.Path(__file__).resolve().parent.parent / "target/site"
FLAGS = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"]
SIZE = {"width": 1280, "height": 800}
# Where things are, in units that do not depend on the scale.
FILE, PROJECT, BUILD, RUN = (22, 14), (136, 14), (203, 14), (259, 14)
TARGET, NEW = (1200, 49), (20, 49)
EDITOR = (400, 550)
CONSOLES = {"Mega Drive": 1, "Super Nintendo": 2}


# Has a worker note for how long its turns work and how late its timers are, in ms. With
# `least` it works for as long in each turn, and with `tick` timers only ring at multiples
# of it, both as on a slow computer.
WATCH = """{
  const set = self.setTimeout;
  const turns = self.turns = { count: 0, work: 0, late: 0 };
  const watched = (turn, due) => (event) => {
    const began = performance.now();
    // Before it plans the next one.
    while (performance.now() - began < least);
    turn(event);
    turns.count++;
    turns.work += performance.now() - began;
    turns.late += due ? began - due : 0;
  };
  self.setTimeout = (turn, wait = 0) => {
    const now = performance.now(), due = now + wait;
    // Browsers wait for 4 ms at least where a timer is set again and again.
    const rings = tick ? Math.ceil((now + Math.max(wait, 4)) / tick) * tick : due;
    return set(watched(turn, due), rings - now);
  };
  // The other way to have a turn, which is a message to itself. What has a content is
  // for the sound, and no turn.
  const { set: listen } = Object.getOwnPropertyDescriptor(MessagePort.prototype, "onmessage");
  self.MessageChannel = class extends MessageChannel {
    constructor() {
      super();
      Object.defineProperty(this.port1, "onmessage", { set(turn) {
        const note = turn && watched(turn);
        listen.call(this, turn && ((event) => (event.data === null ? note : turn)(event)));
      } });
    }
  };
}
"""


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
        # Playwright looks for file dialogs only while someone listens, and a slow page hears
        # too late of one who starts right before a click.
        self.page.on("filechooser", lambda _: None)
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


def watch_turns(context: BrowserContext, least: float = 0, tick: float = 0) -> None:
    def watched(route: Route) -> None:
        answer = route.fetch()
        route.fulfill(response=answer, body=f"const least = {least}, tick = {tick};" + WATCH + answer.text())
    context.route("**/worker.js*", watched)


def speed(studio: Studio, seconds: float = 2) -> tuple[float, float, str]:
    """The frames a second of the game that runs, which part of the time its worker
    works, and both in words. The visitor's turns must be watched."""
    # The newest one: that of the last game may still be ending.
    worker = [worker for worker in studio.page.workers
              if worker.evaluate("self.name") == "game"][-1]

    def look() -> tuple[float, int, dict]:
        turns = worker.evaluate("({ ...self.turns, now: performance.now() })")
        return turns["now"], studio.state()["frames"], turns
    (began, first, before), _ = look(), studio.page.wait_for_timeout(seconds * 1000)
    ended, last, after = look()
    took, turns = ended - began, max(after["count"] - before["count"], 1)
    rate = (last - first) / took * 1000
    work, late = (after[key] - before[key] for key in ("work", "late"))
    words = (f"{rate:.0f} fps, {turns} turns of {work / turns:.1f} ms, "
             f"timers {late / turns:.1f} ms late, {work / took:.0%} busy")
    return rate, work / took, words


@contextmanager
def visitor(browser: Browser, **options: object) -> Iterator[BrowserContext]:
    context = browser.new_context(**{"viewport": SIZE, "accept_downloads": True, **options})
    try:
        yield context
    finally:
        context.close()


# Whether the browser has stored `text` as the file at `path`.
STORED = """async ([path, text]) => {
  const done = (request) => new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  const database = await done(indexedDB.open("bitstudio"));
  try {
    const files = database.transaction("files").objectStore("files");
    return new TextDecoder().decode(await done(files.get(path))) === text;
  } finally {
    database.close();
  }
}"""


def put(studio: Studio, name: str, files: dict[str, str]) -> None:
    """Writes files of a project, and waits until they are there after a reload too."""
    for path, text in files.items():
        studio.page.evaluate("([path, text]) => bitstudio.put(path, new TextEncoder().encode(text))",
                             [f"/projects/{name}/{path}", text])
    for path, text in files.items():
        end = time.monotonic() + 20
        while not studio.page.evaluate(STORED, [f"projects/{name}/{path}", text]):
            assert time.monotonic() < end, f"{path} of {name} is not stored"
            studio.page.wait_for_timeout(30)
