"""Reads a recipe: which pictures a game wants, in which colours, and what is to be in them."""

import dataclasses
import pathlib
import re
import tomllib

from colour import on_mega_drive
from faults import Fault
from nano import ROOT

HERE = pathlib.Path(__file__).resolve().parent
KINDS = ("walk", "props", "ground", "pieces", "poses", "design", "scene")
# More pixels than this on a side, and the model has too few dots for each to paint it as a square.
LARGEST = 256
# The widest screen of the consoles. A scene is painted for it one to one, and so is what stands before the scene:
# on another canvas the two would differ in how fine they are.
LARGEST_SCENE = 320
# The sides of a picture that the model paints, as it calls them.
ASPECTS = {"1:1": 1, "3:4": 3 / 4, "4:3": 4 / 3, "2:3": 2 / 3, "3:2": 3 / 2, "9:16": 9 / 16, "16:9": 16 / 9}


@dataclasses.dataclass(frozen=True)
class Part:
    """A piece of a level or a pose, and where it is in the template that is painted over."""

    name: str
    at: tuple
    size: tuple
    # The width after which it goes on in itself, or 0. What is painted beyond that hides the seam.
    repeats: int = 0
    # For a strip without a template: the row in its picture on which its upper edge comes to lie.
    top: int = 0


@dataclasses.dataclass(frozen=True)
class Wish:
    """One picture of a recipe."""

    name: str
    kind: str
    # What is painted: one text for a walker, one for each box of props, one for each ground.
    what: tuple
    # The palettes to choose from. None: the picture gets one of its own.
    palettes: tuple
    like: tuple = ()
    columns: int = 1
    rows: int = 1
    # The size of a box in pixels.
    frame: tuple = (24, 32)
    # For grounds: which lies on which, the rim between them, and whether it is rough.
    borders: tuple = ()
    take: int = 1
    # For pieces and poses: what is painted over, what is cut out of it, and the folder for that.
    template: pathlib.Path = None
    parts: tuple = ()
    folder: pathlib.Path = None

    @property
    def size(self):
        """How many pixels the whole picture has."""
        return self.columns * self.frame[0], self.rows * self.frame[1]

    @property
    def aspect(self):
        """The sides of the picture in the words of the model."""
        wide, high = self.size
        for name, ratio in ASPECTS.items():
            if abs(ratio - wide / high) < 0.01:
                return name
        raise Fault(f"{self.name}: {wide}x{high} pixels are none of the shapes that can be painted: {' '.join(ASPECTS)}")


def hexes(where, values):
    """Colours written as `#rrggbb`."""
    if not isinstance(values, list) or not values:
        raise Fault(f"{where}: a list of colours is needed")
    for value in values:
        if not isinstance(value, str) or not re.fullmatch("#[0-9a-fA-F]{6}", value):
            raise Fault(f"{where}: {value!r} is no colour like #a0b1c2")
    return tuple(tuple(bytes.fromhex(value[1:])) for value in values)


def fits(where, colors):
    """Colours that every console can show in one palette."""
    if len(colors) > 15:
        raise Fault(f"{where} has {len(colors)} colours, and a console has room for 15")
    if len({on_mega_drive(c) for c in colors}) < len(colors):
        raise Fault(f"{where} has colours that are the same on a Mega Drive")
    return colors


def palette(name, values):
    """A palette of a recipe."""
    return fits(f"palette {name}", hexes(f"palette {name}", values))


def field(table, name, kind, default=None):
    """A value of a table that has to be of a kind."""
    value = table.get(name, default)
    if value is None or not isinstance(value, kind) or isinstance(value, bool):
        raise Fault(f"{table.get('name', 'a picture')}: `{name}` is missing or not what it should be")
    return value


def known(table, name, palettes):
    """The palette that a table names."""
    if name not in palettes:
        raise Fault(f"{table['name']}: there is no palette {name!r}")
    return palettes[name]


def texts(table, name, default=None):
    """A list of texts of a table."""
    values = field(table, name, list, default)
    if not all(isinstance(value, str) for value in values):
        raise Fault(f"{table['name']}: `{name}` has to hold texts")
    return tuple(values)


def count(table, name, most):
    """A small whole number of a table."""
    value = field(table, name, int)
    if not 1 <= value <= most:
        raise Fault(f"{table['name']}: `{name}` goes from 1 to {most}")
    return value


def flag(table, name, default=True):
    """A `true` or `false` of a table."""
    value = table.get(name, default)
    if not isinstance(value, bool):
        raise Fault(f"{table['name']}: `{name}` is true or false")
    return value


def walk(table, common):
    """A walker: nine frames, painted three by three."""
    return Wish(**common, what=(field(table, "what", str),), columns=3, rows=3)


def props(table, common):
    """Things that stand around, one in each box."""
    frame = tuple(field(table, "frame", list))
    if len(frame) != 2 or not all(isinstance(n, int) and 8 <= n <= 256 and n % 8 == 0 for n in frame):
        raise Fault(f"{table['name']}: `frame` is two multiples of 8, up to 256")
    wish = Wish(**common, what=texts(table, "what"), columns=count(table, "columns", 16), rows=count(table, "rows", 16), frame=frame)
    if max(wish.size) > LARGEST:
        raise Fault(f"{wish.name}: {wish.size[0]}x{wish.size[1]} pixels are too many for one picture; the most is {LARGEST}")
    if len(wish.what) != wish.columns * wish.rows:
        raise Fault(f"{wish.name}: {len(wish.what)} things for {wish.columns}x{wish.rows} boxes")
    return wish


def ground(table, common, palettes):
    """Four grounds, painted as the quarters of a square. Each has one palette."""
    common["palettes"] = tuple(known(table, name, palettes) for name in texts(table, "palettes"))
    wish = Wish(**common, what=texts(table, "what"), columns=2, rows=2, frame=(64, 64), borders=())
    if len(wish.what) != 4 or len(wish.palettes) != 4:
        raise Fault(f"{wish.name}: a ground needs four texts and four palettes")
    borders = []
    for one in field(table, "borders", list, []):
        named = {"name": wish.name, **one} if isinstance(one, dict) else {"name": wish.name}
        upper, lower = field(named, "upper", int), field(named, "lower", int)
        if not (0 <= upper < 4 and 0 <= lower < 4):
            raise Fault(f"{wish.name}: a border is between two grounds from 0 to 3")
        edge = hexes(f"{wish.name}: edge", field(named, "edge", list))
        # A tile of the border may have all of these, and has one palette.
        fits(f"the border of {upper} on {lower} in {wish.name}", dict.fromkeys(wish.palettes[upper] + wish.palettes[lower] + edge))
        borders.append((upper, lower, edge, flag(named, "rough")))
    if len(borders) > 3:
        raise Fault(f"{wish.name}: a sheet has room for three borders")
    return dataclasses.replace(wish, borders=tuple(borders))


def pair(table, name, least):
    """Two whole numbers of a table."""
    values = field(table, name, list)
    if len(values) != 2 or not all(isinstance(n, int) and not isinstance(n, bool) and n >= least for n in values):
        raise Fault(f"{table.get('name', 'a picture')}: `{name}` is two whole numbers from {least} on")
    return tuple(values)


def canvas_of(table, largest=LARGEST):
    """The size of what is painted."""
    canvas = pair(table, "canvas", 8)
    if max(canvas) > largest:
        raise Fault(f"{table['name']}: a canvas has at most {largest} pixels on a side")
    return canvas


def folder_of(table):
    """The folder of what is made, in this repository."""
    folder = (ROOT / field(table, "folder", str)).resolve()
    if not folder.is_relative_to(ROOT):
        raise Fault(f"{table['name']}: `folder` is one of this repository")
    return folder


def part(table, canvas, scratch):
    """One of the pieces of a template."""
    if not isinstance(table, dict):
        raise Fault("a piece is written as { name = ..., at = [x, y], size = [wide, high], what = ... }")
    name = field(table, "name", str)
    if not re.fullmatch("[a-z0-9_]+", name):
        raise Fault(f"{name!r}: names have small letters, digits and _")
    at, size, repeats = pair(table, "at", 0), pair(table, "size", 1), field(table, "repeats", int, 0)
    if any(start + long > most for start, long, most in zip(at, size, canvas)):
        raise Fault(f"{name}: it is not inside the canvas of {canvas[0]}x{canvas[1]}")
    if repeats != 0 and not 0 < repeats < size[0] <= 2 * repeats:
        raise Fault(f"{name}: what repeats has to be wider than its {repeats} pixels, and at most twice as wide")
    top = field(table, "top", int, 0)
    if top and not (scratch and repeats) or not 0 <= top < size[1]:
        raise Fault(f"{name}: `top` is a row of a strip that has no template")
    return Part(name, at, size, repeats, top)


def pieces(table, common, base):
    """Pieces of a level, painted over a template so that each stays where it is."""
    listed = field(table, "pieces", list)
    # Nothing is painted over: a rough template shows through whatever is painted on it.
    scratch = flag(table, "scratch", False)
    canvas = canvas_of(table, LARGEST_SCENE if scratch else LARGEST)
    parts = tuple(part(one, canvas, scratch) for one in listed)
    if not parts or len({one.name for one in parts}) < len(parts):
        raise Fault(f"{table['name']}: `pieces` needs at least one, and each a name of its own")
    folder = folder_of(table)
    if scratch and len(parts) > 1 and any(one.repeats for one in parts):
        raise Fault(f"{table['name']}: a strip without a template has its canvas alone")
    if not common["palettes"] or len(common["palettes"]) != 1:
        raise Fault(f"{table['name']}: pieces of one level share one palette")
    return Wish(**common, what=(field(table, "what", str), *(field(one, "what", str) for one in listed)), frame=canvas,
                template=None if scratch else base / f"{table['name']}.png", parts=parts, folder=folder)


def poses(table, common, base):
    """Somebody in many poses, each in the middle of a box of its own, over a chart of the poses."""
    canvas, frame = canvas_of(table), pair(table, "frame", 8)
    columns, rows, what = count(table, "columns", 16), count(table, "rows", 16), texts(table, "poses")
    box = canvas[0] // columns, canvas[1] // rows
    if frame[0] > box[0] or frame[1] > box[1]:
        raise Fault(f"{table['name']}: a box has {box[0]}x{box[1]} pixels, and a pose {frame[0]}x{frame[1]}")
    if not 1 <= len(what) <= columns * rows:
        raise Fault(f"{table['name']}: {len(what)} poses for {columns}x{rows} boxes")
    if not common["palettes"] or len(common["palettes"]) != 1:
        raise Fault(f"{table['name']}: all poses share one palette")
    parts = tuple(Part(f"{table['name']} {n}", (n % columns * box[0] + (box[0] - frame[0]) // 2,
                                                n // columns * box[1] + (box[1] - frame[1]) // 2), frame) for n in range(len(what)))
    return Wish(**common, what=(field(table, "what", str), *what), frame=canvas,
                template=base / f"{table['name']}.png", parts=parts, folder=folder_of(table))


def scene(table, common):
    """A picture without gaps, of which the part that a game shows is cut out: the model's edges are not exact."""
    canvas, at, size = canvas_of(table, LARGEST_SCENE), pair(table, "at", 0), pair(table, "size", 8)
    if any(start + long > most for start, long, most in zip(at, size, canvas)) or any(long % 8 for long in size):
        raise Fault(f"{table['name']}: what is shown is inside the canvas, and its size is in multiples of 8")
    if not common["palettes"]:
        raise Fault(f"{table['name']}: a scene needs a palette, or several of which each 8x8 pixels have one")
    return Wish(**common, what=(field(table, "what", str),), frame=canvas, parts=(Part(table["name"], at, size),), folder=folder_of(table))


def wish(table, palettes, base):
    """One `[[picture]]` of a recipe."""
    name, kind = field(table, "name", str), field(table, "kind", str)
    if not re.fullmatch("[a-z0-9_]+", name):
        raise Fault(f"{name!r}: names have small letters, digits and _")
    if kind not in KINDS:
        raise Fault(f"{name}: the kind is one of {' '.join(KINDS)}")
    common = {"name": name, "kind": kind, "like": texts(table, "like", []), "take": field(table, "take", int, 1)}
    if not common["like"] and kind not in ("pieces", "poses", "design", "scene"):
        raise Fault(f"{name}: `like` has to name something of the game that the model is shown")
    if kind == "ground":
        return ground(table, common, palettes)
    names = texts(table, "palettes", [])
    common["palettes"] = tuple(known(table, n, palettes) for n in names) or None
    if kind == "pieces":
        return pieces(table, common, base)
    if kind == "scene":
        return scene(table, common)
    if kind == "design":
        # Nothing is cut out of it: it is there to be shown to the model with what follows it.
        return dataclasses.replace(pieces({**table, "scratch": True}, common, base), kind=kind)
    if kind == "poses":
        return poses(table, common, base)
    return walk(table, common) if kind == "walk" else props(table, common)


def read(path):
    """The folder of the game, a text about its style, and its wishes by name."""
    path = pathlib.Path(path)
    try:
        table = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise Fault(f"{path}: {error}") from error
    table.setdefault("name", path.name)
    project = ROOT / field(table, "project", str)
    if not (project / "rivet.toml").is_file():
        raise Fault(f"{path}: {project} is no project")
    named = field(table, "palettes", dict, {})
    palettes = {name: palette(name, values) for name, values in named.items()}
    tables = field(table, "picture", list, [])
    if not all(isinstance(one, dict) for one in tables):
        raise Fault(f"{path}: pictures are written as [[picture]]")
    base = HERE / "templates" / path.stem
    wishes = [wish(one, palettes, base) for one in tables]
    if len({w.name for w in wishes}) < len(wishes):
        raise Fault(f"{path}: two pictures have the same name")
    return project, field(table, "style", str), {w.name: w for w in wishes}
