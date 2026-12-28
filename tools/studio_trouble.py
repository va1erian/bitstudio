"""What BitStudio does when something goes wrong in the browser or on the site, for
tools/test_studio.py."""

from playwright.sync_api import Browser, Route

from studio_page import EDITOR, NEW, PROJECT, Studio, put, speed, visitor, watch_turns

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
        studio.page.wait_for_timeout(200)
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


TESTS = [redeployed, workers_fail, storage_fails, site_fails, new_example, makes, mashes,
         slow_computer, large_screen]
