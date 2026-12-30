"""Plays the pages of `target/site` in a headless Chromium.

Needs `pip install playwright` and `playwright install chromium`.

usage: python tools/test_site.py [path of a Chromium]
"""

import pathlib
import subprocess
import sys
import tempfile
from collections.abc import Iterator
from contextlib import contextmanager
from urllib.parse import urlsplit
from urllib.request import url2pathname

import build_site
from playwright.sync_api import Browser, CDPSession, Page, sync_playwright

SITE = pathlib.Path(__file__).resolve().parent.parent / "target/site"
GAME = (SITE / "brick-storm.html").as_uri()

# Without a graphics card, and with sound only after a click, as browsers are
# shipped.
FLAGS = [
    "--use-angle=swiftshader",
    "--enable-unsafe-swiftshader",
    "--autoplay-policy=document-user-activation-required",
]
FINGERS = [*FLAGS, "--touch-events=enabled",
           "--blink-settings=primaryPointerType=2,availablePointerTypes=2"]

# How many steps `Clock` makes of a minute, on a display of `rate` pictures a
# second that misses one in `missed`, with times off by up to `off` pictures.
MINUTE = """([rate, missed, off]) => {
  const clock = new Clock(0);
  let steps = 0, uneven = 0;
  for (let i = 1; i <= rate * 60; i++) {
    if (missed && i % missed === 0) continue;
    const due = clock.steps((i + off * Math.sin(i * 7)) * 1000 / rate);
    steps += due;
    if (due !== 1) uneven++;
  }
  return [steps, uneven];
}"""

# Plays five minutes of sound on a card that is off by `drift`, after a stall.
# Says how many samples were missing or skipped, and how many wait in the end.
SOUND = """(drift) => {
  let Speaker;
  class AudioWorkletProcessor { port = {} }
  const text = document.getElementById("worklet").textContent;
  new Function("AudioWorkletProcessor", "registerProcessor", text)(
    AudioWorkletProcessor, (name, made) => (Speaker = made));
  const speaker = new Speaker(), block = new Float32Array(1600).fill(1);
  const output = [new Float32Array(128), new Float32Array(128)];
  for (let i = 0; i < 6; i++) speaker.add(block);
  let missing = 0, skipped = 0, owed = 0;
  for (let time = 0; time < 300 * 60; time++) {
    const before = speaker.read;
    speaker.add(block);
    skipped += speaker.read - before;
    for (owed += 800 * (1 + drift); owed >= 128; owed -= 128) {
      output.forEach((side) => side.fill(0));
      speaker.process([], [output]);
      missing += output[1].filter((sample) => sample === 0).length;
    }
  }
  return [missing, skipped, speaker.waiting];
}"""

# The brightest pixel, right after drawing.
BRIGHTEST = """() => {
  screen.draw();
  const { gl, canvas } = screen;
  const seen = new Uint8Array(canvas.width * canvas.height * 4);
  gl.readPixels(0, 0, canvas.width, canvas.height, gl.RGBA, gl.UNSIGNED_BYTE, seen);
  return seen.reduce((a, b, i) => (i % 4 === 3 ? a : Math.max(a, b)), 0);
}"""


def check(fine: bool, what: str) -> None:
    # At once, or the log of a run that hangs does not say where.
    print("ok  " if fine else "FAIL", what, flush=True)
    if not fine:
        sys.exit(1)


@contextmanager
def opened(browser: Browser, address: str = GAME, touch: bool = False) -> Iterator[Page]:
    # Closed again after its test: a game that is left open goes on playing, and
    # without a graphics card a few of them starve whatever is opened next.
    with browser.new_context(has_touch=touch) as context:
        page = context.new_page()
        page.on("pageerror", lambda error: check(False, f"no script error: {error}"))
        page.goto(address)
        yield page


def held(page: Page) -> int:
    """How many keys the game sees as held; tells by watching `Player.key`."""
    return page.evaluate("[...window.held].length")


def watch_keys(page: Page) -> None:
    page.evaluate("""() => {
      window.held = new Set();
      const key = player.key.bind(player), release = player.release.bind(player);
      player.key = (code, down) => { down ? held.add(code) : held.delete(code); return key(code, down); };
      player.release = () => { held.clear(); release(); };
    }""")


def middle(page: Page, selector: str) -> tuple[float, float]:
    box = page.locator(selector).bounding_box()
    return box["x"] + box["width"] / 2, box["y"] + box["height"] / 2


def touch(wire: CDPSession, kind: str, *points: tuple[float, float]) -> None:
    fingers = [{"x": x, "y": y, "id": i} for i, (x, y) in enumerate(points)]
    wire.send("Input.dispatchTouchEvent", {"type": kind, "touchPoints": fingers})


def keeps_time(page: Page) -> None:
    for rate in (50, 59.94, 60, 60.06, 66, 75, 120, 144, 240):
        for missed in (0, 5, 20):
            steps, uneven = page.evaluate(MINUTE, [rate, missed, 0.08])
            check(abs(steps - 3600) <= 2, f"{steps} steps in a minute of {rate} Hz, "
                                          f"1 in {missed or 'none'} missed")
            if missed == 0 and abs(rate - 60) < 0.1:
                check(uneven <= 5, f"{uneven} uneven pictures at {rate} Hz")
    check(page.evaluate("new Clock(0).steps(3600e3)") == 6, "a pause is not caught up with")


def keeps_sound(page: Page) -> None:
    for drift in (-0.002, 0, 0.002):
        missing, skipped, waiting = page.evaluate(SOUND, drift)
        check(missing == 0 and skipped <= 3200, f"one cut at most on a card that is {drift:+.1%} off")
        # The queue settles where the bent speed makes up for the drift: 40%
        # off its 2400 here, less what was played since the last block.
        check(700 < waiting < 3500, f"{waiting / 48:.0f} ms of sound wait after a stall")


def leads_somewhere(page: Page) -> None:
    links = page.eval_on_selector_all("[href], [src]", "all => all.map((one) => one.href || one.src)")
    files = {link.split("?")[0] for link in links if link.startswith("file:")}
    lost = [file for file in files if not pathlib.Path(url2pathname(urlsplit(file).path)).exists()]
    check(bool(files) and not lost, f"all links of the first page lead somewhere {lost or ''}")


def plays(page: Page) -> None:
    page.keyboard.press("Enter")
    page.wait_for_timeout(1000)
    check(page.evaluate("running && context.state") == "running", "a key starts game and sound")
    check(page.evaluate(BRIGHTEST) > 100, "there is a picture")
    page.evaluate("""async () => {
      const loss = screen.gl.getExtension("WEBGL_lose_context");
      const back = new Promise((done) =>
        screen.canvas.addEventListener("webglcontextrestored", done));
      loss.loseContext();
      await new Promise((done) => setTimeout(done, 100));
      loss.restoreContext();
      await back;
    }""")
    check(page.evaluate(BRIGHTEST) > 100, "the picture is back after a loss")
    page.keyboard.down("F2")
    page.keyboard.down("F2")
    page.keyboard.up("F2")
    check(page.evaluate("look.crt") is False, "holding F2 switches once")


def leaves_buttons_their_keys(page: Page) -> None:
    page.focus("#sound")
    for _ in range(3):
        page.keyboard.down("Enter")
    page.keyboard.up("Enter")
    check(page.evaluate("muted && !running"), "holding Enter on a button only presses it")


def survives_errors(page: Page) -> None:
    page.keyboard.press("Enter")
    # The game fades in, and a slow machine shows few pictures of that in any
    # fixed time: so it fails in the same turn that finds a bright one.
    page.wait_for_function(f"""() => {{
      if (!running || ({BRIGHTEST})() <= 100) return false;
      fail("a mistake in the game");
      return true;
    }}""")
    page.set_viewport_size({"width": 700, "height": 500})
    page.wait_for_timeout(200)
    check(page.locator("#problem").is_visible(), "a failure is told")
    check(page.evaluate(BRIGHTEST) > 100, "and leaves the picture")


def takes_fingers(page: Page) -> None:
    wire = page.context.new_cdp_session(page)
    start, button = middle(page, "[data-key=Enter]"), middle(page, "[data-key=KeyZ]")
    touch(wire, "touchStart", start)
    page.wait_for_timeout(150)
    touch(wire, "touchEnd")
    page.wait_for_timeout(500)
    check(page.evaluate("running && context.state") == "running", "a touch starts game and sound")
    watch_keys(page)
    touch(wire, "touchStart", button, (button[0] + 5, button[1]))
    check(held(page) == 1, "two fingers hold a button")
    touch(wire, "touchEnd", button)
    check(held(page) == 1, "one of them lets go")
    touch(wire, "touchEnd")
    check(held(page) == 0, "both let go")
    page.mouse.move(*button)
    page.mouse.down()
    page.mouse.move(5, 5)
    page.mouse.up()
    check(held(page) == 0, "a mouse that leaves a button lets go of it")


# The buttons that only 3D games have, by their keys, and a game that tells which of them,
# or A, was pressed.
MORE = {"KeyV": "y", "KeyQ": "l", "KeyE": "r", "Backspace": "select"}
PRESSES = "".join(f"if pad.pressed.{button} {{ log({at}); }} "
                  for at, button in enumerate(["a", *MORE.values()]))


def has_twelve_buttons(browser: Browser) -> None:
    with opened(browser, touch=True) as page:
        shown = [key for key in MORE if page.locator(f"#pad [data-key={key}]").is_visible()]
        check(not shown, "a 2D game shows none of the buttons of 3D games")
    with tempfile.TemporaryDirectory() as folder:
        project = pathlib.Path(folder)
        (project / "src").mkdir()
        (project / "rivet.toml").write_text('title = "Pad"\nkind = "3d"\n', "utf-8")
        (project / "src/main.rv").write_text(f"system tell {{ {PRESSES}}}", "utf-8")
        subprocess.run([build_site.RIVET, "build", project, "--web"], check=True)
        game, = project.glob("build/**/*.html")
        for width, height in ((800, 360), (412, 800)):
            with opened(browser, game.as_uri(), touch=True) as page:
                page.set_viewport_size({"width": width, "height": height})
                page.touchscreen.tap(*middle(page, "[data-key=Enter]"))
                page.wait_for_function("running")
                for at, key in enumerate(["KeyZ", *MORE]):
                    with page.expect_console_message(lambda line: line.text == str(at),
                                                     timeout=10_000):
                        page.touchscreen.tap(*middle(page, f"#pad [data-key={key}]"))
                check(True, f"a 3D game has all buttons at {width}x{height}")
                if width > height:
                    centre = "document.elementFromPoint(innerWidth / 2, innerHeight / 2).id"
                    check(page.evaluate(centre) == "screen", "and none over its middle")


# Counts in a saved game how often it was started.
COUNTER = """let mut runs: u8 = 0;
on start {
    if save.open(1, 1) { runs = save.byte(0); }
    save.begin(1, 1); save.byte(runs + 1); save.end();
    log(runs as i32);
}
"""


# A controller that the test presses, as there is none to plug in.
CONTROLLER = """
  window.down = new Set();
  navigator.getGamepads = () => [{
    index: 0, connected: true, id: "test", mapping: "standard", axes: [0, 0, 0, 0],
    buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: down.has(i) })),
  }];
"""


def takes_controllers(browser: Browser) -> None:
    with browser.new_context() as context:
        page = context.new_page()
        page.on("pageerror", lambda error: check(False, f"no script error: {error}"))
        page.add_init_script(CONTROLLER)
        page.goto(GAME)
        page.wait_for_timeout(200)
        check(page.evaluate("!running"), "a controller at rest starts nothing")
        page.evaluate("""() => {
          window.read = [];
          const controller = player.controller.bind(player);
          player.controller = (...pad) => { read.push(pad[1]); controller(...pad); };
          down.add(9);
        }""")
        page.wait_for_function("running && read.includes(1 << 9)")
        check(True, "a button on a controller starts the game and reaches it")


def keeps_saves(browser: Browser) -> None:
    with tempfile.TemporaryDirectory() as folder:
        project = pathlib.Path(folder) / "counter"
        subprocess.run([build_site.RIVET, "new", project], check=True)
        (project / "src/main.rv").write_text(COUNTER, "utf-8")
        for sound in project.glob("src/*.snd"):
            sound.unlink()
        subprocess.run([build_site.RIVET, "build", project, "--web"], check=True)
        game, = project.glob("build/**/*.html")
        with opened(browser, game.as_uri()) as page:
            for runs in range(3):
                with page.expect_console_message(lambda line: line.text == str(runs), timeout=10_000):
                    page.keyboard.press("Enter")
                page.wait_for_function("Object.keys(localStorage).length === 1")
                page.reload()
    check(True, "a saved game is there when the page is loaded again")


def main() -> int:
    chromium = sys.argv[1] if len(sys.argv) > 1 else None
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=chromium, args=FLAGS)
        for test in (keeps_time, keeps_sound):
            with opened(browser) as page:
                test(page)
        with opened(browser, (SITE / "index.html").as_uri()) as page:
            leads_somewhere(page)
        for name in ("brick-storm", "emberfall", "copper-coast",
                     "clay-rally", "lawn-rally", "tether", "hard-landing", "sphere-world"):
            with opened(browser, (SITE / f"{name}.html").as_uri()) as page:
                plays(page)
        for test in (leaves_buttons_their_keys, survives_errors):
            with opened(browser) as page:
                test(page)
        keeps_saves(browser)
        takes_controllers(browser)
        browser.close()
        browser = playwright.chromium.launch(executable_path=chromium, args=FINGERS)
        with opened(browser, touch=True) as page:
            takes_fingers(page)
        has_twelve_buttons(browser)
        browser.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
