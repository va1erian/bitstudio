"""Whether a console keeps up with a game, at the busiest moment that can be found.

A copy of the game gets a letter that is another one in each turn. It is played by
play/smoke.keys and then by busy hands, and every frame is looked at: where the picture stays
the same, the turn took longer than a frame.
"""

import concurrent.futures
import dataclasses
import itertools
import pathlib
import re
import shutil
import tempfile

# So many frames in a row are judged together, and so many of them may be late.
WINDOW = 120
MOST_LATE = 12
# A picture that stands longer than this is no hitch but a load: a level or a screen is drawn.
# A game may load, but not for more than one of these two seconds.
HITCH = 4
MOST_LOADING = 60
# To begin a level may take a few long turns, one after the other. More of them are no load:
# the game is so slow that each turn takes that long.
MOST_LOADS = 3
# So much of a long script is looked at, back from its end.
MOST_FRAMES = 1800
# The command line of Windows holds 32,767 letters, and each picture has to be asked for.
AT_ONCE = 1000
# A PC loads faster, and is ahead by so much at most.
AHEAD = 60
# What the studio holds after the script, each for so long that anything steered gets from one
# end to the other. Buttons come last, because in some games they pause. Never start.
HOLD = 52
TAP = 13
HANDS = ("right", "left", "right", "left", "up", "down", "right+a", "left+b", "right+c",
         "left+a", "up+a", "down+b")
# `log` would be simpler, but consoles log nothing.
PROBE = """let mut studio_turns: u8 = 0;
system studio_probe {
    studio_turns += 1;
    front.put(1, 1, letter(48 + studio_turns % 8));
}
"""


@dataclasses.dataclass(frozen=True)
class Pace:
    """The worst moment of a game on one console."""

    late: int  # of WINDOW frames
    loading: int  # of the same frames
    frame: int  # the first of them
    held: str  # what the studio held then; empty if play/smoke.keys was playing

    @property
    def slow(self) -> bool:
        """Whether a player would feel it."""
        return self.late > MOST_LATE or self.loading > MOST_LOADING

    def where(self) -> str:
        """The moment, in words for whoever has to mend it."""
        if not self.held:
            return f"from frame {self.frame} of play/smoke.keys"
        return (f"from frame {self.frame}, after the end of play/smoke.keys, where the studio "
                f"goes on to play and holds {self.held}")


def measure(run, folder: pathlib.Path, target: str) -> Pace | None:
    """The worst moment on a console, or None if it cannot be told. `run` is `Rivet.run`."""
    script = (folder / "play" / "smoke.keys").read_text("utf-8", "replace")
    first, last = _span(script)
    with tempfile.TemporaryDirectory(prefix="studio-pace-") as name:
        copy = pathlib.Path(name) / "game"
        shutil.copytree(folder, copy, ignore=shutil.ignore_patterns(
            ".git", "reference", "build", "tests", "design", "art", "shots"))
        (copy / "src" / "zz_studio_probe.rv").write_text(PROBE, "utf-8")
        (copy / "play" / "studio_pace.keys").write_text(f"{script}\n{busy(last)}", "utf-8")
        frames = range(first, last + len(HANDS) * HOLD + 1)
        still = _still(run, copy, target, frames)
        if still is None:
            return None
        moments = _moments(still, first, last)
        if any(moment.slow for moment in moments):
            # Perhaps the letter is only hidden, by the dark or by what the game draws over it.
            # A PC is never late: where its picture stands still too, nothing can be told.
            pc = _still(run, copy, "pc", frames)
            if pc is None:
                return None
            moments = [moment for moment in moments if _seen(pc, moment.frame - first)]
    return max(moments, key=lambda moment: (moment.slow, moment.late, moment.loading),
               default=None)


def busy(last: int) -> str:
    """The lines of a script that goes on after frame `last`."""
    lines = []
    for number, held in enumerate(HANDS):
        way, *button = held.split("+")
        for step in range(HOLD // TAP):
            pressed = held if button and step % 2 == 0 else way
            lines.append(f"{last + 1 + number * HOLD + step * TAP} 1 {pressed}\n")
    return "".join(lines)


def _span(script: str) -> tuple[int, int]:
    """The first frame to look at, and the last one of the script."""
    presses = [int(number) for number in re.findall(r"^\s*(\d{1,5})\s", script, re.MULTILINE)]
    shots = [int(number) for number in re.findall(r"#\s*shot\s+(\d{1,5})\s", script)]
    last = max(presses + shots)
    return max(min(presses, default=last), last - MOST_FRAMES), last


def _still(run, copy: pathlib.Path, target: str, frames: range) -> list[bool] | None:
    """For each frame but the first, whether it shows the same as the one before."""
    def played(part: range) -> list[bytes] | None:
        shots = [word for frame in part for word in ("--shot", f"{frame}:{target}{frame}.png")]
        code, _ = run(copy, "test", ".", "--target", target, "--script",
                      "play/studio_pace.keys", "--frames", str(part[-1] + 1), *shots)
        return None if code else [(copy / f"{target}{frame}.png").read_bytes() for frame in part]

    parts = [frames[start:start + AT_ONCE] for start in range(0, len(frames), AT_ONCE)]
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        found = list(pool.map(played, parts))
    if None in found:
        return None
    return [one == two for one, two in itertools.pairwise(itertools.chain.from_iterable(found))]


def _moments(still: list[bool], first: int, last: int) -> list[Pace]:
    """Each row of WINDOW frames, and what was late and what was loaded in it."""
    late, loading = [], []
    for length, load in _stops(still):
        late += [length > 0 and not load] * abs(length)
        loading += [load] * abs(length)
    moments = []
    for start in range(len(still) - WINDOW + 1):
        frame = first + start
        moments.append(Pace(sum(late[start:start + WINDOW]), sum(loading[start:start + WINDOW]),
                            frame, _held(frame, last)))
    return moments


def _stops(still: list[bool]) -> list[tuple[int, bool]]:
    """How long the picture stands each time, and whether that is a load. In between, how long
    it moves, as a number below 0."""
    runs = [(stands, len(list(group))) for stands, group in itertools.groupby(still)]
    found: list[tuple[int, bool]] = []
    chain: list[int] = []  # places in `found` of stops with one new picture between them
    for stands, length in runs:
        if not stands:
            if length > 1:
                chain = []
            found.append((-length, False))
            continue
        chain.append(len(found))
        found.append((length, length > HITCH))
        if len(chain) > MOST_LOADS:
            for place in chain:
                found[place] = (found[place][0], False)
    return found


def _held(frame: int, last: int) -> str:
    """What the studio holds in the frames from this one on."""
    if frame <= last:
        return ""
    begin = (frame - last - 1) // HOLD
    return ", then ".join(HANDS[begin:begin + WINDOW // HOLD + 1])


def _seen(pc: list[bool], start: int) -> bool:
    """Whether the letter was to be seen on a PC around these frames."""
    return sum(pc[max(0, start - AHEAD):start + WINDOW + AHEAD]) <= MOST_LATE
