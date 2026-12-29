"""What BitStudio does when something goes wrong in the browser or on the site, for
tools/test_studio.py."""

from playwright.sync_api import Browser, Route

from studio_page import (EDITOR, NEW, PROJECT, RUN, SIZE, Studio, even, put, runs, speed, visitor,
                         watch_turns)

# The first field and the button of the form for a new project.
FOLDER, CREATE = (600, 373), (716, 543)
# Has the page's workers, and lets them fail to load while `lost` is set.
WORKERS = """window.workers = [];
window.Worker = class extends Worker {
  constructor(code, options) {
    super(window.lost ? "nowhere.js" : code, options);
    workers.push([options.name, this]);
  }
};"""
# As after the site's data was cleared.
CLOSED = """const { transaction } = IDBDatabase.prototype;
IDBDatabase.prototype.transaction = function (...all) {
  if (window.cleared) throw new DOMException("it is closed", "InvalidStateError");
  return transaction.apply(this, all);
};"""
# As when the graphics driver starts anew.
LOSE = """{
  const canvas = document.querySelector("canvas[data-raw-handle]");
  canvas.width = canvas.width;
  canvas.dispatchEvent(new Event("contextlost"));
}"""
# Where the game is, in whole units of the style sheet.
PLACE = """(() => {
  const place = document.querySelector("canvas[data-raw-handle]").getBoundingClientRect();
  return [place.left, place.top, place.width, place.height].map(Math.round);
})()"""
# Notes how many files are still being stored when the page lets the user in.
WAITING = """let waiting = 0;
const { put } = IDBObjectStore.prototype, { transaction } = IDBDatabase.prototype;
IDBDatabase.prototype.transaction = function (...all) {
  const work = transaction.apply(this, all);
  work.puts = 0;
  work.addEventListener("complete", () => waiting -= work.puts);
  return work;
};
IDBObjectStore.prototype.put = function (...all) {
  waiting++;
  this.transaction.puts++;
  return put.apply(this, all);
};
addEventListener("DOMContentLoaded", () => {
  const notice = document.getElementById("notice");
  new MutationObserver(() => {
    if (notice.hidden) window.waitingAtStart ??= waiting;
  }).observe(notice, { attributes: true });
});"""
# Lets everything that is stored from now on wait until `release()`.
BUSY = """() => new Promise((resolve, reject) => {
  const opened = indexedDB.open("bitstudio");
  opened.onerror = () => reject(opened.error);
  opened.onsuccess = () => {
    const files = opened.result.transaction("files", "readwrite").objectStore("files");
    let held = true;
    window.release = () => { held = false; opened.result.close(); };
    // A transaction lasts for as long as it is asked for more.
    const hold = () => { if (held) files.count().onsuccess = hold; };
    hold();
    resolve();
  };
})"""
# Lets nothing be stored while `full` is set.
FULL = """const { commit } = IDBTransaction.prototype;
window.full = true;
IDBTransaction.prototype.commit = function () {
  if (window.full) this.abort();
  else commit.call(this);
};"""
# Refuses a file of 5000 bytes, as a browser does with one that does not fit any more.
LARGE = """() => {
  const { put } = IDBObjectStore.prototype;
  IDBObjectStore.prototype.put = function (contents, ...all) {
    if (contents?.length === 5000) throw new DOMException("it is too large", "QuotaExceededError");
    return put.call(this, contents, ...all);
  };
}"""
# Whether a page would close without a word.
NOTHING_WAITS = """() => {
  const leaving = new Event("beforeunload", { cancelable: true });
  return dispatchEvent(leaving);
}"""
# The main source of `bricks` as it is stored.
SOURCE = """() => new Promise((resolve, reject) => {
  const opened = indexedDB.open("bitstudio");
  opened.onerror = () => reject(opened.error);
  opened.onsuccess = () => {
    const files = opened.result.transaction("files").objectStore("files");
    const found = files.get("projects/bricks/src/main.rv");
    found.onsuccess = () => resolve(new TextDecoder().decode(found.result));
    opened.result.close();
  };
})"""
# Presses and lets go of a key 250 times in a second, and says how many frames ran.
MASH = """async () => {
  const frames = () => JSON.parse(bitstudio.report()).frames;
  const field = document.activeElement, before = frames(), began = performance.now();
  for (let n = 0; performance.now() - began < 1000; n++) {
    const kind = n % 2 ? "keyup" : "keydown";
    field.dispatchEvent(new KeyboardEvent(kind, { key: "ArrowLeft", code: "ArrowLeft",
      keyCode: 37, bubbles: true, cancelable: true }));
    await new Promise((resolve) => setTimeout(resolve, 2));
  }
  return frames() - before;
}"""


def lines(problems: list[str]) -> list[str]:
    """What the console has besides the requests that a test has stopped."""
    return [line for line in problems if "Failed to load resource" not in line]


def redeployed(browser: Browser, url: str) -> None:
    """An open page needs nothing more of the site, which may be another version by now."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        studio.page.wait_for_function("bitstudio.has('/players/rivet-player.html')")
        studio.page.wait_for_timeout(300)
        context.route("**/*", lambda route: route.abort())
        studio.run()
        studio.fine()


def workers_fail(browser: Browser, url: str) -> None:
    """A worker that cannot be loaded or dies is told of, and the next one works."""
    with visitor(browser) as context:
        context.add_init_script(WORKERS)
        studio = Studio(context, url, "bricks")
        page = studio.page
        page.evaluate("window.lost = true")
        studio.keys("F7")
        state = studio.until("the build has failed", lambda s: s["problems"], 5)
        assert "could not be loaded" in state["problems"][0], state["problems"]
        page.evaluate("window.lost = false")
        studio.keys("F7")
        studio.until("it builds", lambda s: s["status"] == "Build finished")
        # While it has nothing to do.
        died = page.evaluate("""() => workers.filter(([name]) => name === "check").map(
          ([, worker]) => {
            worker.terminate();
            worker.dispatchEvent(new ErrorEvent("error", { message: "gone" }));
          }).length""")
        assert died, page.evaluate("workers.map(([name]) => name)")
        page.mouse.click(*EDITOR)
        studio.keys("Control+End", "Enter")
        page.keyboard.type("nonsense")
        # Not what the failed build has left there.
        studio.until("it is checked", lambda s: "main.rv" in "".join(s["problems"]), 10)


def storage_fails(browser: Browser, url: str) -> None:
    """The user is told when nothing is stored any more, and can still download."""
    with visitor(browser) as context:
        context.add_init_script(CLOSED)
        studio = Studio(context, url, "bricks")
        page = studio.page
        page.evaluate("window.cleared = true")
        page.mouse.click(*EDITOR)
        page.keyboard.type("//")
        studio.keys("Control+s")
        page.locator("#warning").wait_for(timeout=3000)
        with page.expect_download(timeout=5000) as download:
            studio.menu(PROJECT, "d")
        assert download.value.suggested_filename == "bricks.zip"
        page.click("#warning button")
        assert page.locator("#warning").is_hidden()


def saves_at_once(browser: Browser, url: str) -> None:
    """On the first visit the examples are stored before the user can save: what is saved
    would wait behind them, and be lost if the page is closed before its turn."""
    with visitor(browser) as context:
        context.add_init_script(WAITING)
        studio = Studio(context, url, "bricks")
        page = studio.page
        waiting = page.evaluate("window.waitingAtStart")
        # The settings may be on their way, but not the hundreds of files of the examples.
        assert waiting is not None and waiting < 10, f"{waiting} files are not stored yet"
        page.mouse.click(*EDITOR)
        page.keyboard.type("// mine")
        studio.keys("Control+s")
        studio.until("it is saved", lambda s: not any(changed for _, changed in s["tabs"]))
        studio.fine()
        page.close()
        again = Studio(context, url, "bricks")
        assert "// mine" in again.page.evaluate(SOURCE), "the save is lost"
        again.fine()


def asks_while_storing(browser: Browser, url: str) -> None:
    """The page is not closed without a word before what was saved is stored."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        page, asked = studio.page, []
        page.on("dialog", lambda dialog: (asked.append(dialog.type), dialog.dismiss()))
        page.evaluate(BUSY)
        page.mouse.click(*EDITOR)
        page.keyboard.type("// mine")
        studio.keys("Control+s")
        studio.until("it is saved", lambda s: not any(changed for _, changed in s["tabs"]))
        with page.expect_event("dialog"):
            page.close(run_before_unload=True)
        assert asked == ["beforeunload"], asked
        page.evaluate("release()")
        # This waits behind the save.
        page.evaluate(SOURCE)
        with page.expect_event("close"):
            page.close(run_before_unload=True)
        assert len(asked) == 1, asked
        again = Studio(context, url, "bricks")
        assert "// mine" in again.page.evaluate(SOURCE)
        again.fine()


def stores_whole_examples(browser: Browser, url: str) -> None:
    """An example that the browser refused to store is not stored in part later on."""
    with visitor(browser) as context:
        first = context.new_page()
        first.add_init_script(FULL)
        context.new_page = lambda: first
        studio = Studio(context, url, "bricks")
        del context.new_page
        first.locator("#warning").wait_for()
        first.evaluate("window.full = false")
        first.mouse.click(*EDITOR)
        first.keyboard.type("// mine")
        studio.keys("Control+s")
        studio.until("it is saved", lambda s: not any(changed for _, changed in s["tabs"]))
        assert "// mine" in first.evaluate(SOURCE), "the save is not stored"
        first.close()
        again = Studio(context, url, "bricks")
        assert again.state()["project"] == "Brick Storm", "the example is broken"
        assert "// mine" in again.page.evaluate(SOURCE), "the save is lost"
        again.page.close()
        # The others came with this visit.
        assert Studio(context, url, "yard").state()["project"]


def stores_what_fits(browser: Browser, url: str) -> None:
    """Where a project of the user does not fit, its other files are stored."""
    with visitor(browser) as context:
        studio = Studio(context, url)
        page = studio.page
        page.evaluate(LARGE)
        page.evaluate("""() => {
          const bytes = (text) => new TextEncoder().encode(text);
          bitstudio.put("/projects/mine/rivet.toml", bytes('title = "Mine"\\n'));
          bitstudio.put("/projects/mine/large.bin", new Uint8Array(5000));
          bitstudio.put("/projects/mine/src/main.rv", bytes("// mine"));
        }""")
        page.locator("#warning").wait_for()
        assert "large" in page.locator("#warning").inner_text()
        page.wait_for_function(NOTHING_WAITS)
        page.close()
        again = Studio(context, url, "mine")
        assert again.state()["project"] == "Mine"
        assert not again.page.evaluate("bitstudio.has('/projects/mine/large.bin')")


def site_fails(browser: Browser, url: str) -> None:
    """What cannot be loaded comes with the next visit, and the rest works meanwhile."""
    with visitor(browser) as context:
        stopped = ["**/examples/bricks.zip*", "**/rivet-player.*"]
        for address in stopped:
            context.route(address, lambda route: route.abort())
        studio = Studio(context, url, "yard")
        studio.page.wait_for_timeout(500)
        assert studio.page.locator("#notice").is_hidden(), "the page is covered"
        assert not studio.page.evaluate("bitstudio.has('/projects/bricks')")
        assert not lines(studio.problems), studio.problems
        studio.page.close()
        for address in stopped:
            context.unroute(address)
        Studio(context, url, "yard").page.close()
        again = Studio(context, url, "bricks")
        assert again.state()["project"] == "Brick Storm"


def new_example(browser: Browser, url: str) -> None:
    """A new example does not take the place of a project of the user."""
    def without(route: Route) -> None:
        contents = route.fetch().json()
        del contents["examples"]["bricks"]
        route.fulfill(json=contents)

    with visitor(browser) as context:
        context.route("**/contents.json*", without)
        studio = Studio(context, url)
        put(studio, "bricks", {"rivet.toml": 'title = "Mine"\n', "src/main.rv": "// mine"})
        studio.page.close()
        context.unroute("**/contents.json*")
        assert Studio(context, url, "bricks").state()["project"] == "Mine"


def makes(browser: Browser, url: str) -> None:
    """A new project is stored wherever the user says it is to be."""
    # What is typed, and where it is put.
    folders = {"rocks": "rocks", "/games/../stones": "games/stones",
               "C:\\my\\waves": "C:/my/waves", "/projects/hills": "hills"}
    there = "(folder) => bitstudio.has(`/projects/${folder}/src/main.rv`)"
    with visitor(browser) as context:
        studio = Studio(context, url)
        page = studio.page
        for typed, folder in folders.items():
            page.mouse.click(*NEW)
            studio.until("the form is open", lambda s: s["form"] == "New project", 5)
            page.mouse.click(*FOLDER)
            studio.keys("Control+a")
            page.keyboard.type(typed)
            page.mouse.click(*CREATE)
            page.wait_for_function(there, arg=folder, timeout=5000)
            studio.until("the form is closed", lambda s: s["form"] is None, 5)
        studio.fine()
        page.close()
        again = Studio(context, url)
        for folder in folders.values():
            assert again.page.evaluate(there, folder), f"{folder} is gone"


def mashes(browser: Browser, url: str) -> None:
    """A game keeps its pace however often a key is pressed."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        studio.run()
        frames = studio.page.evaluate(MASH)
        assert frames < 80, f"{frames} frames in a second"
        studio.fine()


def slow_computer(browser: Browser, url: str) -> None:
    """A game runs at full speed as long as the computer has the time for its frames."""
    with visitor(browser) as context:
        # Of the 16.7 there are. 15.6 is the tick of Windows, unless a program asks for less.
        watch_turns(context, least=12, tick=15.6)
        studio = Studio(context, url, "bricks")
        studio.run()
        rate, busy, words = speed(studio)
        print(f"  {words}", flush=True)
        assert rate >= 57 or busy >= 0.9, words
        for _ in range(3):
            studio.keys("Shift+F5")
            studio.page.wait_for_timeout(200)
            studio.run()
        studio.fine()


# Notes from now on how wide the parts of the window itself are that are repainted.
REPAINTS = """() => {
  const known = CanvasRenderingContext2D.prototype, put = known.putImageData;
  window.repaints = [];
  known.putImageData = function (...given) {
    if (this.canvas.classList.contains("xui-ui")) {
      window.repaints.push(given[5] / this.canvas.width);
    }
    return put.apply(this, given);
  };
}"""


def large_screen(browser: Browser, url: str) -> None:
    """A running game repaints its status, not the bars across the window: on a large
    screen that takes longer than a frame lasts."""
    with visitor(browser, viewport={"width": 2560, "height": 1300},
                 device_scale_factor=1.5) as context:
        studio = Studio(context, url, "bricks")
        studio.run()
        studio.page.evaluate(REPAINTS)
        studio.page.wait_for_timeout(2000)
        widths = studio.page.evaluate("window.repaints")
        assert widths, "the status did not change"
        # The status is as wide as the game's panel, a quarter of the window.
        assert max(widths) < 0.4, f"parts of the window's width: {widths[:6]}"
        studio.fine()


def odd_displays(browser: Browser, url: str) -> None:
    """The game goes on in a window without room for it, is in its place at a scale beyond
    xui's largest, and is still seen when the browser loses the canvas of a paused one."""
    with visitor(browser) as context:
        studio = Studio(context, url, "bricks")
        page = studio.page
        studio.run()
        page.set_viewport_size({"width": 1280, "height": 200})
        shown = studio.state()["frames"]
        studio.until("it goes on in a low window", lambda s: s["frames"] > shown + 30, 5)
        page.set_viewport_size(SIZE)
        studio.until("it is back", lambda _: even(runs(page)), 5)
        studio.menu(RUN, "p")
        page.wait_for_timeout(200)
        page.evaluate(LOSE)
        page.wait_for_timeout(200)
        assert even(runs(page)), "the picture is gone with its canvas"
        studio.menu(RUN, "p")
        display, places = context.new_cdp_session(page), []
        for scale in (8, 10):
            display.send("Emulation.setDeviceMetricsOverride", {
                "width": 640, "height": 300, "deviceScaleFactor": scale, "mobile": False})
            page.wait_for_timeout(1000)
            places.append(page.evaluate(PLACE))
        assert places[0] == places[1], f"the game moves: {places}"
        studio.fine()


TESTS = [redeployed, workers_fail, storage_fails, saves_at_once, asks_while_storing,
         stores_whole_examples, stores_what_fits, site_fails, new_example, makes, mashes,
         slow_computer, large_screen, odd_displays]
