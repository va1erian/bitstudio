"""A game that is being made: its folder, and what is known about it.

    <games>/<name>/state.json   everything the page shows
                   repo/        the game itself, a git repository
                   work/        a worktree for each task that is being worked on
                   homes/       the settings and sessions of its workers
                   shots/       pictures of the game while it grows
                   release/     what can be played: a page, a PC file and cartridges
"""

import contextlib
import copy
import json
import os
import pathlib
import re
import threading
import time

NAME = re.compile(r"[a-z0-9][a-z0-9-]{0,39}")
STAGES = ("interview", "design", "approval", "build", "done")
KEPT_EVENTS = 300


class StoreError(Exception):
    """A game that is not there, or cannot be read."""


def _new_state(name: str, request: str) -> dict:
    return {
        "name": name, "title": " ".join(request.split())[:60], "request": request, "created": time.time(),
        "stage": "interview", "busy": False, "doing": "", "problem": "",
        "cost": 0.0, "tokens": 0, "chat": [], "sessions": {}, "tasks": [],
        "shots": [], "events": [], "release": [], "sizes": [], "playtests": 0,
    }


class Game:
    """One game. What is known about it changes only inside of `change`."""

    def __init__(self, folder: pathlib.Path, state: dict):
        self.folder = folder
        self.stop = threading.Event()
        self._state = state
        self._lock = threading.RLock()

    @property
    def repo(self) -> pathlib.Path:
        """The game's own repository."""
        return self.folder / "repo"

    def state(self) -> dict:
        """A copy, which nobody changes meanwhile."""
        with self._lock:
            return copy.deepcopy(self._state)

    def get(self, key: str):
        """One value of the state."""
        with self._lock:
            return copy.deepcopy(self._state[key])

    @contextlib.contextmanager
    def change(self):
        """Changes the state, and writes it down if nothing went wrong."""
        with self._lock:
            draft = copy.deepcopy(self._state)
            yield draft
            _write(self.folder / "state.json", draft)
            self._state = draft

    def tell(self, who: str, text: str) -> None:
        """Adds a line to what has happened."""
        with self.change() as state:
            state["events"].append({"at": time.time(), "who": who, "text": text[:600]})
            del state["events"][:-KEPT_EVENTS]

    def spend(self, dollars: float, tokens: int) -> None:
        """Counts what a turn has cost."""
        with self.change() as state:
            state["cost"] += dollars
            state["tokens"] += tokens


def _write(path: pathlib.Path, state: dict) -> None:
    """Replaces the file at once, so that a crash leaves the old one or the new one."""
    draft = path.with_suffix(".new")
    draft.write_text(json.dumps(state, indent=1, ensure_ascii=False), "utf-8", newline="\n")
    for wait in (0.05, 0.2, 0.5):
        try:
            os.replace(draft, path)
            return
        except PermissionError:  # Windows, while a virus scanner looks at it
            time.sleep(wait)
    os.replace(draft, path)


class Store:
    """All games of this computer."""

    def __init__(self, folder: pathlib.Path):
        self.folder = folder
        self._games: dict[str, Game] = {}
        self._lock = threading.Lock()
        folder.mkdir(parents=True, exist_ok=True)
        for path in sorted(folder.glob("*/state.json")):
            if NAME.fullmatch(path.parent.name):
                self._games[path.parent.name] = _opened(path)

    def games(self) -> list[Game]:
        """All of them, the newest first."""
        with self._lock:
            games = list(self._games.values())
        return sorted(games, key=lambda game: -game.get("created"))

    def game(self, name: str) -> Game:
        """The game of that name."""
        with self._lock:
            if name not in self._games:
                raise StoreError(f"there is no game {name}")
            return self._games[name]

    def create(self, request: str) -> Game:
        """A new game, named after the first words of the wish."""
        words = re.findall(r"[a-z0-9]+", request.lower())
        stem = "-".join(words[:5])[:32].strip("-") or "game"
        with self._lock:
            name, count = stem, 1
            while (self.folder / name).exists():
                count += 1
                name = f"{stem}-{count}"
            folder = self.folder / name
            for part in ("work", "homes", "shots", "release"):
                (folder / part).mkdir(parents=True)
            game = Game(folder, _new_state(name, request))
            with game.change():
                pass
            self._games[name] = game
            return game


def _opened(path: pathlib.Path) -> Game:
    """A game from the disk. Whoever worked on it when the studio ended does so no longer."""
    try:
        read = json.loads(path.read_text("utf-8"))
        if not isinstance(read, dict):
            raise ValueError("it holds no object")
        state = _new_state(path.parent.name, "") | read
        if state["stage"] not in STAGES:
            raise ValueError(f"there is no stage {state['stage']!r}")
        for task in state["tasks"]:
            if task["status"] == "working":
                task["status"] = "waiting"
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise StoreError(f"cannot read {path}: {error}") from error
    if state["busy"]:
        state |= {"busy": False, "doing": "", "problem": "The studio was closed while it worked."}
    return Game(path.parent, state)
