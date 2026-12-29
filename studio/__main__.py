"""The command line of the studio.

usage: python -m studio serve [--port 8130]     the page on which games are made
       python -m studio status                  the games, and how far they are
       python -m studio check <folder>          runs the studio's checks on a game
"""

import pathlib
import sys
import tempfile

from . import settings, store


def serve(port: int) -> int:
    """Serves the page until Ctrl+C."""
    from .pipeline import Studio
    from .rivet import Rivet
    from .server import Server
    from .worker import OpenCode

    chosen = settings.load()
    server = Server(port, Studio(chosen, OpenCode(chosen), Rivet()))
    print(f"The studio is open: http://127.0.0.1:{server.server_port}/  (games in {chosen.games})",
          flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        games = server.studio.store.games()
        for game in games:  # all of them first, as one may wait for the place of another
            game.stop.set()
        for game in games:
            server.studio.wait(game.get("name"))
    return 0


def status() -> int:
    """Prints a line for each game and each of its tasks."""
    for game in store.Store(settings.load().games).games():
        state = game.state()
        print(f"{state['name']}: {state['title']}, {state['stage']}, {state['cost']:.2f} dollars")
        for task in state["tasks"]:
            print(f"    {task['status']:8} {task['id']:20} {task['title']}")
    return 0


def check(folder: pathlib.Path) -> int:
    """Runs the checks that a worker's game has to pass."""
    from .rivet import Rivet

    if not (folder / "rivet.toml").is_file():
        raise settings.SettingsError(f"{folder} is no Rivet project")
    with tempfile.TemporaryDirectory(prefix="studio-check-") as shots:
        report = Rivet().check(folder.resolve(), pathlib.Path(shots))
    print("\n".join([*report.problems, *(f"note: {note}" for note in report.notes)])
          or "no problems")
    return 1 if report.problems else 0


def main(words: list[str]) -> int:
    """Does what the words say, and gives the exit code."""
    try:
        match words:
            case ["serve"]:
                return serve(8130)
            case ["serve", "--port", port] if port.isdigit() and int(port) < 65536:
                return serve(int(port))
            case ["status"]:
                return status()
            case ["check", folder]:
                return check(pathlib.Path(folder))
    except (settings.SettingsError, store.StoreError, OSError) as error:
        print(f"studio: {error}", file=sys.stderr)
        return 1
    print(__doc__.strip(), file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
