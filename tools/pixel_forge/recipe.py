"""Reads a recipe: which pictures a game wants, in which colours, and what is to be in them."""

import dataclasses
import pathlib
import re
import tomllib

from colour import on_mega_drive
from faults import Fault
from nano import ROOT

KINDS = ("walk", "props", "ground")
# More pixels than this on a side, and the model has too few dots for each to paint it as a square.
LARGEST = 256
# The sides of a picture that the model paints, as it calls them.
ASPECTS = {"1:1": 1, "3:4": 3 / 4, "4:3": 4 / 3, "2:3": 2 / 3, "3:2": 3 / 2, "9:16": 9 / 16, "16:9": 16 / 9}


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


def flag(table, name):
    """A `true` or `false` of a table; `true` if nothing is said."""
    value = table.get(name, True)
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


def wish(table, palettes):
    """One `[[picture]]` of a recipe."""
    name, kind = field(table, "name", str), field(table, "kind", str)
    if not re.fullmatch("[a-z0-9_]+", name):
        raise Fault(f"{name!r}: names have small letters, digits and _")
    if kind not in KINDS:
        raise Fault(f"{name}: the kind is one of {' '.join(KINDS)}")
    common = {"name": name, "kind": kind, "like": texts(table, "like", []), "take": field(table, "take", int, 1)}
    if not common["like"]:
        raise Fault(f"{name}: `like` has to name something of the game that the model is shown")
    if kind == "ground":
        return ground(table, common, palettes)
    names = texts(table, "palettes", [])
    common["palettes"] = tuple(known(table, n, palettes) for n in names) or None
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
    wishes = [wish(one, palettes) for one in tables]
    if len({w.name for w in wishes}) < len(wishes):
        raise Fault(f"{path}: two pictures have the same name")
    return project, field(table, "style", str), {w.name: w for w in wishes}
