"""The tools of a worker: `rivet` and `px`, as a server of the Model Context Protocol.

Workers have no shell. Rules about what a shell may run compare texts, mean something else in
every shell, and miss cases; here nothing but a value that fits its pattern gets anywhere.

OpenCode starts this as `python -P tools.py RIVET PROJECT` and talks to it in lines of JSON:
https://modelcontextprotocol.io/specification
"""

import base64
import io
import json
import pathlib
import re
import subprocess
import sys

from PIL import Image

SECONDS = 240
MOST_SAID = 12000
MOST_FRAMES = 36000
# Pictures of a run are shown to the model at once, and these many are enough to look at.
MOST_SHOTS = 6
PX = pathlib.Path(__file__).resolve().parent / "art" / "px.py"
NAME = {"type": "string", "pattern": "^[a-z0-9_]{1,40}$"}
COMMANDS = ("check", "test", "play", "pace", "build", "size")
TOOLS = [
    {
        "name": "rivet",
        "description": (
            "Checks, tests, plays or measures the game. `check` finds mistakes in the code. `test` "
            "runs tests/*.rv, those with `filter` in their name if given. `play` plays the game "
            "without a window for `frames` frames on `target`, with the buttons of "
            "play/SCRIPT.keys, and shows you the pictures of the frames in `shots`; they stay in "
            "shots/TARGET_FRAME.png. `build` makes the ROMs, and `size` says what takes the memory "
            "of the consoles. `pace` counts the frames that come late on both consoles, in the "
            "worst 120 of play/smoke.keys and of ten seconds after it, in which the studio holds the "
            "directions and buttons in turn; it takes no more than 12. `watch` prints "
            "values such as score or hero.x whenever they change, "
            "in `test`, and in `play` on pc."),
        "inputSchema": {
            "type": "object", "required": ["command"], "additionalProperties": False,
            "properties": {
                "command": {"type": "string", "enum": list(COMMANDS)},
                "target": {"type": "string", "enum": ["pc", "md", "snes"]},
                "filter": {"type": "string", "description": "a part of the names of tests"},
                "script": NAME | {"description": "smoke for play/smoke.keys"},
                "frames": {"type": "integer", "minimum": 1, "maximum": MOST_FRAMES},
                "shots": {"type": "array", "items": {"type": "integer"}, "maxItems": MOST_SHOTS},
                "watch": {"type": "array", "items": {"type": "string"}, "maxItems": 8},
            },
        },
    },
    {
        "name": "px",
        "description": (
            "Draws the pictures and maps of the folder art/ into gfx/ and maps/, and shows you "
            "enlarged previews of those that you name. Without names it draws all and shows none."),
        "inputSchema": {
            "type": "object", "additionalProperties": False,
            "properties": {"names": {"type": "array", "items": {"type": "string"},
                                     "maxItems": MOST_SHOTS}},
        },
    },
]


# What in a project is not the workers' own.
NOT_THEIRS = (".git", "reference", "build")


def sweep(project: pathlib.Path) -> None:
    """Deletes empty files. A worker can write files but has no other way to delete one, and so
    it can delete none that it may not change. With a drawing goes what `px` made of it."""
    for path in project.glob("*/**/*"):
        theirs = path.relative_to(project).parts[0] not in NOT_THEIRS
        if theirs and path.is_file() and path.stat().st_size == 0:
            path.unlink()
            if path.parent == project / "art":
                _forget(project, path)


def _forget(project: pathlib.Path, source: pathlib.Path) -> None:
    """Deletes the pictures and maps of a drawing that is gone, but none that another makes."""
    if source.suffix == ".lay":
        made = [project / "maps" / f"{source.stem}.map"]
    elif source.suffix == ".px":
        paintings = (project / "maps").glob(f"{source.stem}_*.map")
        made = [path for path in paintings if not (project / "art" / f"{path.stem}.lay").exists()]
        made += [folder / f"{source.stem}.png" for folder in
                 (project / "gfx", project / "art" / "preview")]
    else:
        return
    for path in made:
        path.unlink(missing_ok=True)


class Wrong(Exception):
    """A call that is not as it should be."""


class Tools:
    """The tools for one project."""

    def __init__(self, rivet: str, project: pathlib.Path):
        self.rivet = rivet
        self.project = project

    def call(self, name: str, given: dict) -> list[dict]:
        """What a tool answers, as a list of texts and pictures."""
        sweep(self.project)
        if name == "px":
            return self._px(given)
        if name == "rivet":
            return self._rivet(given)
        raise Wrong(f"there is no tool {name}")

    def _px(self, given: dict) -> list[dict]:
        names = [_fits(name, r"[A-Za-z0-9][A-Za-z0-9_-]{0,39}", "a name")
                 for name in _list(given, "names")]
        said = self._run([sys.executable, "-P", str(PX), *names])
        previews = [self.project / "art" / "preview" / f"{name}.png" for name in names]
        return [said, *(_picture(path) for path in previews if path.is_file())]

    def _rivet(self, given: dict) -> list[dict]:
        command, words, shots = given.get("command"), [], []
        if command not in COMMANDS:
            raise Wrong(f"`command` is one of {', '.join(COMMANDS)}")
        if command == "pace":
            return [_text(self._pace())]
        if "target" in given and command in ("play", "build", "size"):
            words += ["--target", _fits(given["target"], "pc|md|snes", "a target")]
        if command in ("test", "play"):
            for value in _list(given, "watch"):
                words += ["--watch", _fits(value, r"[A-Za-z_][\w.\[\]]{0,60}", "a value to watch")]
        if command == "test" and given.get("filter"):
            words += ["--filter", _fits(given["filter"], r"[^\-\x00-\x1f][^\x00-\x1f]{0,80}", "a filter")]
        if command == "play":
            more, shots = self._play(given)
            words += more
        said = self._run([self.rivet, "test" if command == "play" else command, ".", *words])
        taken = [path for path in shots if path.is_file()]
        return [said, *_side_by_side(taken)]

    def _pace(self) -> str:
        # Only here, as a worker who draws or writes songs needs none of the studio.
        sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
        from studio import rivet
        report = rivet.Report()
        try:
            rivet.Rivet(pathlib.Path(self.rivet)).pace(self.project, report)
        except ValueError as error:
            raise Wrong(str(error)) from error
        return "\n".join(report.problems + report.notes)

    def _play(self, given: dict) -> tuple[list[str], list[pathlib.Path]]:
        wanted = [_number(frame) for frame in _list(given, "shots")]
        frames = _number(given.get("frames", max(wanted, default=599) + 1))
        target = _fits(given.get("target", "pc"), "pc|md|snes", "a target")
        words = ["--frames", str(max([frames, *(frame + 1 for frame in wanted)]))]
        if given.get("script"):
            script = _fits(given["script"], "[a-z0-9_]{1,40}", "a script, such as smoke")
            words += ["--script", f"play/{script}.keys"]
        folder = self.project / "shots"
        folder.mkdir(exist_ok=True)
        paths = [folder / f"{target}_{frame}.png" for frame in wanted]
        for frame, path in zip(wanted, paths):
            path.unlink(missing_ok=True)
            words += ["--shot", f"{frame}:{path}"]
        return words, paths

    def _run(self, command: list[str]) -> dict:
        try:
            done = subprocess.run(command, cwd=self.project, capture_output=True, check=False,
                                  timeout=SECONDS, stdin=subprocess.DEVNULL)
        except subprocess.TimeoutExpired:
            return _text(f"it did not end within {SECONDS} seconds")
        said = (done.stdout + done.stderr).decode("utf-8", "replace").strip()
        if len(said) > MOST_SAID:
            said = f"{said[:MOST_SAID // 2]}\n[...]\n{said[-MOST_SAID // 2:]}"
        return _text(f"{said}\nexit code {done.returncode}")


def _text(text: str) -> dict:
    return {"type": "text", "text": text}


def _picture(path: pathlib.Path) -> dict:
    data = base64.b64encode(path.read_bytes()).decode()
    return {"type": "image", "data": data, "mimeType": "image/png"}


def _side_by_side(paths: list[pathlib.Path]) -> list[dict]:
    """Pictures of one size as one, three in a row: Fireworks takes 120 in a conversation, and
    somebody who looks at every change has soon had them."""
    if len(paths) < 2:
        return [_picture(path) for path in paths]
    pictures = [Image.open(path).convert("RGB") for path in paths]
    width, height = pictures[0].size
    columns, gap = min(len(pictures), 3), 4
    sheet = Image.new("RGB", (columns * (width + gap), -(-len(pictures) // columns) * (height + gap)),
                      (255, 0, 255))
    for number, picture in enumerate(pictures):
        sheet.paste(picture, (number % columns * (width + gap), number // columns * (height + gap)))
    into = io.BytesIO()
    sheet.save(into, "PNG")
    names = ", ".join(path.stem for path in paths)
    data = base64.b64encode(into.getvalue()).decode()
    return [_text(f"side by side, three in a row: {names}"),
            {"type": "image", "data": data, "mimeType": "image/png"}]


def _list(given: dict, key: str) -> list:
    value = given.get(key) or []
    if not isinstance(value, list) or len(value) > 8:
        raise Wrong(f"`{key}` is a short list")
    return value


def _fits(value, pattern: str, what: str) -> str:
    if not isinstance(value, str) or not re.fullmatch(pattern, value):
        raise Wrong(f"{json.dumps(value)[:80]} is not {what}")
    return value


def _number(value) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or not 0 <= value <= MOST_FRAMES:
        raise Wrong(f"{json.dumps(value)[:80]} is not a number of frames up to {MOST_FRAMES}")
    return value


def answer(tools: Tools, line: str) -> dict | None:
    """The answer to one message, or None if it wants none."""
    number = None
    try:
        asked = json.loads(line)
        number, method = asked.get("id"), asked["method"]
        given = asked.get("params") or {}
        if number is None:
            return None
        if method == "initialize":
            result = {"protocolVersion": given.get("protocolVersion", "2025-06-18"),
                      "capabilities": {"tools": {}},
                      "serverInfo": {"name": "studio", "version": "1"}}
        elif method == "tools/list":
            result = {"tools": TOOLS}
        elif method == "tools/call":
            result = _called(tools, given)
        elif method == "ping":
            result = {}
        else:
            return _refused(number, -32601, f"there is no {method}")
        return {"jsonrpc": "2.0", "id": number, "result": result}
    except (ValueError, KeyError, TypeError, AttributeError) as error:
        return _refused(number, -32600, f"this is no request: {error}")


def _called(tools: Tools, given: dict) -> dict:
    arguments = given.get("arguments") or {}
    try:
        if not isinstance(arguments, dict):
            raise Wrong("the arguments are an object")
        return {"content": tools.call(given.get("name"), arguments)}
    except (Wrong, OSError, ValueError) as error:
        return {"content": [_text(str(error))], "isError": True}


def _refused(number, code: int, message: str) -> dict:
    return {"jsonrpc": "2.0", "id": number, "error": {"code": code, "message": message}}


def main(rivet: str, project: str) -> None:
    """Answers until nobody asks any more."""
    tools = Tools(rivet, pathlib.Path(project))
    for line in sys.stdin.buffer:
        said = answer(tools, line.decode("utf-8", "replace"))
        if said is not None:
            sys.stdout.buffer.write(json.dumps(said).encode("utf-8") + b"\n")
            sys.stdout.buffer.flush()


if __name__ == "__main__":
    main(*sys.argv[1:])
