"""Runs Rivet's own tools on a game, and says what they found."""

import concurrent.futures
import dataclasses
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

from PIL import Image

from . import settings

TARGETS = ("pc", "md", "snes")
CONSOLES = ("md", "snes")
SECONDS = 180
MOST_LINES = 500
MOST_SHOTS = 6
MOST_FRAMES = 36000
SHOT = re.compile(r"#\s*shot\s+(\d{1,5})\s+(.{1,80})")
# The pictures in a row that tell whether a console keeps up, and how many may be late.
WINDOW = 120
MOST_LATE = 12
# A picture in which one colour has more than this is as good as empty.
EMPTY = 0.985
# One letter that is another one in each turn of the game: when the picture stays the same,
# the turn took longer than a frame. `log` would be simpler, but consoles log nothing.
PROBE = """let mut studio_turns: u8 = 0;
system studio_probe {
    studio_turns += 1;
    front.put(1, 1, letter(48 + studio_turns % 8));
}
"""


@dataclasses.dataclass
class Report:
    """What the checks found. Without problems the game is as good as they can tell."""

    problems: list[str] = dataclasses.field(default_factory=list)
    shots: list[tuple[pathlib.Path, str]] = dataclasses.field(default_factory=list)
    notes: list[str] = dataclasses.field(default_factory=list)


class Rivet:
    """The `rivet` program."""

    def __init__(self, program: pathlib.Path | None = None):
        self.program = program or settings.rivet_program()

    def run(self, folder: pathlib.Path, *words: str) -> tuple[int, str]:
        """The exit code and all that it said."""
        return _run([str(self.program), *words], folder)

    def check(self, folder: pathlib.Path, pictures: pathlib.Path) -> Report:
        """All checks, the cheap ones first. Pictures go into the folder `pictures`."""
        report = Report()
        steps = (self._art, self._sources, self._tests, self._play, self._pace)
        for step in steps:
            step(folder, report, pictures)
            if report.problems:
                break  # what comes after would only repeat it
        return report

    def _art(self, folder, report, _pictures) -> None:
        if not (folder / "art").is_dir():
            return
        code, said = _run([sys.executable, "-P", str(settings.HERE / "art" / "px.py")], folder)
        if code:
            report.problems += [line for line in said.splitlines() if line.startswith("art/")]
            report.problems = report.problems or [f"px failed: {said[-600:]}"]

    def _sources(self, folder, report, _pictures) -> None:
        for path in [*folder.glob("src/*"), *folder.glob("tests/*")]:
            if path.is_file() and len(path.read_bytes().splitlines()) >= MOST_LINES:
                report.problems.append(f"{path.parent.name}/{path.name} has {MOST_LINES} lines "
                                       "or more; split it by what its parts do")
        code, said = self.run(folder, "check", ".", "--json")
        found = [_problem(line) for line in said.splitlines() if line.startswith("{")]
        errors = [text for grave, text in found if grave]
        if code and not errors:
            errors = [f"rivet check: {said[-600:]}"]
        report.problems += errors[:20]
        report.notes += [text for grave, text in found if not grave][:10]

    def _tests(self, folder, report, _pictures) -> None:
        code, said = self.run(folder, "test", ".")
        if code:
            report.problems.append(f"rivet test:\n{said[-3000:]}")

    def _play(self, folder, report, pictures) -> None:
        """Plays play/smoke.keys on every machine, and looks at its pictures."""
        try:
            wanted = shots_of(folder / "play" / "smoke.keys")
        except ValueError as error:
            report.problems.append(str(error))
            return
        pictures.mkdir(parents=True, exist_ok=True)

        def play(target: str):
            paths = [pictures / f"{target}-{frame}.png" for frame, _ in wanted]
            pairs = [f"{frame}:{path}" for (frame, _), path in zip(wanted, paths)]
            options = [word for pair in pairs for word in ("--shot", pair)]
            return paths, *self.run(folder, "test", ".", "--target", target, "--script",
                                    "play/smoke.keys", "--frames", str(wanted[-1][0] + 1), *options)

        for target, (paths, code, said) in _at_once(play, TARGETS):
            if code:
                report.problems.append(f"playing play/smoke.keys on {target}:\n{said[-1500:]}")
                return
            for path, (frame, caption) in zip(paths, wanted):
                report.shots.append((path, f"{target}: {caption}"))
                if emptiness(path) > EMPTY:
                    report.problems.append(f"{target}, frame {frame} ({caption}): the picture is "
                                           "nearly all one colour")
            if len({path.read_bytes() for path in paths}) == 1:
                report.problems.append(f"{target}: all pictures of play/smoke.keys are the same, "
                                       "so the buttons do nothing")

    def _pace(self, folder, report, _pictures) -> None:
        self.pace(folder, report)

    def pace(self, folder: pathlib.Path, report: Report) -> None:
        """Counts late frames on the consoles, at the end of play/smoke.keys."""
        last = shots_of(folder / "play" / "smoke.keys")[-1][0]
        if last < WINDOW:
            return
        for target, late in _at_once(lambda target: self.late(folder, target, last), CONSOLES):
            if late is None:
                report.notes.append(f"{target}: whether frames are late could not be measured")
            elif late > MOST_LATE:
                report.problems.append(
                    f"{target}: {late} of {WINDOW} frames before frame {last} of play/smoke.keys "
                    f"came late, and at most {MOST_LATE} may. The game is too slow there: see "
                    "reference/guide/machines.md, \"When it gets slow\"")
            else:
                report.notes.append(f"{target}: {late} of {WINDOW} frames late")

    def late(self, folder: pathlib.Path, target: str, last: int) -> int | None:
        """How many of the frames up to `last` show the picture before once more."""
        with tempfile.TemporaryDirectory(prefix="studio-pace-") as name:
            copy = pathlib.Path(name) / "game"
            shutil.copytree(folder, copy, ignore=shutil.ignore_patterns(
                ".git", "reference", "build", "tests", "design", "art"))
            (copy / "src" / "zz_studio_probe.rv").write_text(PROBE, "utf-8")
            paths = [copy / f"{number}.png" for number in range(WINDOW + 1)]
            options = [word for number, path in enumerate(paths)
                       for word in ("--shot", f"{last - WINDOW + number}:{path}")]

            def same(machine: str) -> int | None:
                code, _ = self.run(copy, "test", ".", "--target", machine, "--script",
                                   "play/smoke.keys", "--frames", str(last + 1), *options)
                if code:
                    return None
                pictures = [path.read_bytes() for path in paths]
                return sum(one == two for one, two in zip(pictures, pictures[1:]))

            found = same(target)
            if found == WINDOW and same("pc") in (None, WINDOW):
                # Nothing moves on a PC either: the letter is hidden, by the dark or by a
                # scrolled playfield. If it moves there, the console stands still.
                return None
            return found

    def release(self, folder: pathlib.Path, to: pathlib.Path) -> tuple[list[str], list[str]]:
        """Builds everything that can be played into `to`: the files, and their sizes in
        words. Raises `ValueError` if something does not build."""
        shutil.rmtree(folder / "build", ignore_errors=True)
        player = self.program.with_name("rivet-player.html")
        extra = ["--web"] if player.is_file() else []
        code, said = self.run(folder, "build", ".", *extra)
        if code:
            raise ValueError(said[-1500:])
        to.mkdir(parents=True, exist_ok=True)
        names = []
        for path in sorted((folder / "build").glob("*/*")):
            name = "play.html" if path.suffix == ".html" else path.name
            draft = to / f"{name}.new"
            shutil.copyfile(path, draft)
            os.replace(draft, to / name)
            names.append(name)
        return names, [line.strip() for line in said.splitlines() if " of " in line]


def _at_once(work, targets: tuple[str, ...]) -> list[tuple]:
    """What `work` gives for each machine. They play side by side, as each is a program of its
    own that only reads the game."""
    with concurrent.futures.ThreadPoolExecutor(max_workers=len(targets)) as pool:
        return list(zip(targets, pool.map(work, targets)))


def _run(command: list[str], folder: pathlib.Path) -> tuple[int, str]:
    try:
        done = subprocess.run(command, cwd=folder, capture_output=True, timeout=SECONDS,
                              check=False, stdin=subprocess.DEVNULL)
    except subprocess.TimeoutExpired:
        return 1, f"it did not end within {SECONDS} seconds"
    return done.returncode, (done.stdout + done.stderr).decode("utf-8", "replace")


def _problem(line: str) -> tuple[bool, str]:
    """Whether a line of `rivet check --json` is an error, and what it says."""
    try:
        told = json.loads(line)
        place = ":".join(str(told[key]) for key in ("file", "line", "column") if key in told)
        advice = f" ({told['help']})" if told.get("help") else ""
        return told["severity"] == "error", f"{place}: {told['message']}{advice}".lstrip(": ")
    except (ValueError, KeyError, TypeError):
        return True, line


def shots_of(path: pathlib.Path) -> list[tuple[int, str]]:
    """The pictures that a script of buttons asks for, by lines `# shot FRAME CAPTION`."""
    name = f"play/{path.name}"
    if not path.is_file():
        raise ValueError(f"there is no {name}, which plays the game from its title into the "
                         "middle of a level")
    found = SHOT.findall(path.read_text("utf-8", "replace"))
    shots = sorted({int(frame): caption.strip() for frame, caption in found}.items())
    if not 2 <= len(shots) <= MOST_SHOTS or shots[-1][0] > MOST_FRAMES:
        raise ValueError(f"{name} needs 2 to {MOST_SHOTS} lines `# shot FRAME CAPTION`, "
                         f"none after frame {MOST_FRAMES}")
    return shots


def emptiness(path: pathlib.Path) -> float:
    """The part of a picture that its commonest colour takes."""
    with Image.open(path) as picture:
        counts = picture.convert("RGB").getcolors(1 << 20)
        return max(count for count, _ in counts) / (picture.width * picture.height)
