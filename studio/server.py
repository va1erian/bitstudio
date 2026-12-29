"""The page of the studio, and what it asks for. For this computer only."""

import http.server
import json
import mimetypes
import os
import pathlib
import re
import urllib.parse

from . import repo, settings
from .pipeline import NotNow, Studio
from .store import Game, StoreError

PAGE = settings.HERE / "page"
MOST_BODY = 64 * 1024
# Of a body that is too long, so much is read and thrown away.
MOST_IGNORED = 1 << 24
DESIGN_PAGE = re.compile(r"[a-z_]{1,40}\.md|README\.md")
# The studio's own pages load nothing from elsewhere.
OWN = ("default-src 'self'; img-src 'self' data:; style-src 'self'; frame-src 'self'; "
       "base-uri 'none'; form-action 'none'; frame-ancestors 'none'")
# A game is a page with a program in it. It may run, and reach nothing of the studio.
GAME = "sandbox allow-scripts allow-pointer-lock; frame-ancestors 'self'"
TYPES = {".js": "text/javascript", ".css": "text/css", ".html": "text/html",
         ".png": "image/png", ".md": "text/plain", ".svg": "image/svg+xml"}


class Missing(Exception):
    """There is nothing at this address."""


class Server(http.server.ThreadingHTTPServer):
    """Serves one studio."""

    daemon_threads = True
    # On Windows this would let a second studio open a port that is taken, and both would then
    # write the same games.
    allow_reuse_address = os.name != "nt"

    def __init__(self, port: int, studio: Studio):
        super().__init__(("127.0.0.1", port), Handler)
        self.studio = studio

    def hosts(self) -> set[str]:
        """What a browser calls this server. Any other name was made to point here."""
        return {f"127.0.0.1:{self.server_port}", f"localhost:{self.server_port}"}


class Handler(http.server.BaseHTTPRequestHandler):
    """Answers one request."""

    server: Server
    protocol_version = "HTTP/1.1"

    def do_GET(self):
        """A page, a file, or what is known about a game."""
        self._answered(self._get)

    def do_POST(self):
        """Something that the person does."""
        try:
            body = self._body()
        except ValueError as error:
            self._json(400, {"problem": str(error)})
            return
        self._answered(lambda path: self._post(path, body))

    def log_message(self, *_):
        """Says nothing: the page asks every two seconds."""

    def _body(self) -> bytes:
        """What was sent, read before anything is refused. What stays unread would count as the
        next request, or Windows cuts the connection before the answer has arrived."""
        goes_on, self.close_connection = self.close_connection, True
        length = int(self.headers.get("Content-Length") or 0)
        if 0 <= length <= MOST_BODY:
            self.close_connection = goes_on
            return self.rfile.read(length)
        left = min(length, MOST_IGNORED)
        while left > 0 and (part := self.rfile.read(min(left, MOST_BODY))):
            left -= len(part)
        raise ValueError("that is too much text")

    def _answered(self, answer) -> None:
        try:
            if self.headers.get("Host") not in self.server.hosts():
                self._json(403, {"problem": "This server answers its own computer only."})
                return
            answer(urllib.parse.unquote(urllib.parse.urlsplit(self.path).path))
        except (Missing, StoreError) as error:
            self._json(404, {"problem": str(error)})
        except NotNow as error:
            self._json(409, {"problem": str(error)})
        except (ValueError, OSError, repo.GitError) as error:
            self._json(400, {"problem": str(error)[:500]})

    def _get(self, path: str) -> None:
        parts = path.strip("/").split("/")
        match parts:
            case [""]:
                self._file(PAGE / "index.html", OWN)
            case ["page", name]:
                self._file(_inside(PAGE, name), OWN)
            case ["api", "games"]:
                self._json(200, [_short(game) for game in self.server.studio.store.games()])
            case ["api", "games", name]:
                self._json(200, _whole(self.server.studio.store.game(name)))
            case ["games", name, "design", page] if DESIGN_PAGE.fullmatch(page):
                game = self.server.studio.store.game(name)
                self._file(_inside(game.repo / "design", page), OWN)
            case ["games", name, "shots", *rest]:
                game = self.server.studio.store.game(name)
                self._file(_inside(game.folder / "shots", "/".join(rest)), OWN)
            case ["games", name, "release", file]:
                game = self.server.studio.store.game(name)
                self._file(_inside(game.folder / "release", file), GAME)
            case ["games", name, "project.zip"]:
                self._project(self.server.studio.store.game(name))
            case _:
                raise Missing(f"there is nothing at {path}")

    def _project(self, game: Game) -> None:
        """The whole Rivet project, named as its title says."""
        if not game.get("release"):  # its pictures are not drawn yet
            raise Missing("there is no game yet to take home")
        words = re.findall(r"[a-z0-9]+", game.get("title").lower())
        name = "-".join(words)[:40].strip("-") or game.get("name")
        self._send(200, "application/zip", repo.archive(game.repo, name), OWN,
                   f'attachment; filename="{name}.zip"')

    def _post(self, path: str, sent: bytes) -> None:
        # Another site can send a form here, but no JSON and not with this origin.
        origin = self.headers.get("Origin")
        if origin and origin.removeprefix("http://") not in self.server.hosts():
            raise ValueError("this comes from another site")
        if self.headers.get_content_type() != "application/json":
            raise ValueError("the studio takes JSON")
        body = json.loads(sent or b"{}")
        text = body.get("text", "") if isinstance(body, dict) else ""
        if not isinstance(text, str):
            raise ValueError("`text` is a text")
        studio = self.server.studio
        match path.strip("/").split("/"):
            case ["api", "games"]:
                self._json(200, _short(studio.create(text)))
                return
            case ["api", "games", name, "say"]:
                studio.say(name, text)
            case ["api", "games", name, "go-on"]:
                studio.go_on(name)
            case ["api", "games", name, "stop"]:
                studio.stop(name)
            case _:
                raise Missing(f"there is nothing at {path}")
        self._json(200, {})

    def _json(self, code: int, value) -> None:
        self._send(code, "application/json", json.dumps(value).encode("utf-8"), OWN)

    def _file(self, path: pathlib.Path, policy: str) -> None:
        if not path.is_file():
            raise Missing(f"there is no {path.name}")
        kind = TYPES.get(path.suffix) or mimetypes.guess_type(path.name)[0]
        self._send(200, kind or "application/octet-stream", path.read_bytes(), policy)

    def _send(self, code: int, kind: str, body: bytes, policy: str,
              disposition: str = "inline") -> None:
        self.send_response(code)
        text = kind.startswith("text/") or kind == "application/json"
        self.send_header("Content-Type", f"{kind}; charset=utf-8" if text else kind)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Content-Disposition", disposition)
        self.send_header("Content-Security-Policy", policy)
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)


def _inside(folder: pathlib.Path, name: str) -> pathlib.Path:
    """A file in a folder, wherever the name tries to lead."""
    path = (folder / name).resolve()
    if not path.is_relative_to(folder.resolve()):
        raise Missing("there is nothing outside")
    return path


def _short(game: Game) -> dict:
    state = game.state()
    good = [shot for shot in state["shots"] if shot["good"]]
    kept = ("name", "title", "stage", "busy", "doing", "problem", "cost", "created")
    return {key: state[key] for key in kept} | {
        "shot": good[-1]["file"] if good else "",
        "tasks": len(state["tasks"]),
        "done": sum(task["status"] == "done" for task in state["tasks"]),
    }


def _whole(game: Game) -> dict:
    state = game.state()
    state.pop("sessions")
    folder = game.repo / "design"
    state["pages"] = sorted((path.name for path in folder.glob("*.md")
                             if DESIGN_PAGE.fullmatch(path.name)),
                            key=lambda name: (name not in ("README.md", "brief.md"), name))
    return state
