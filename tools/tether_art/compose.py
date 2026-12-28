"""Puts the renders together: the levels, the city behind them and the sprites."""

import pathlib
from collections.abc import Sequence

import numpy as np
from PIL import Image

import city
import coast
import dusk
import inks as colors
import layout
import levels
from layout import AIR, CELL, TILE, Section

# How many tiles a cell of the level is wide and high.
SIDE = CELL // TILE

# Blender's Python has `bpy`, which the models need; this one only needs their sizes.
SAMPLES = 4
SPRITES = {"robot": (32, 39), "drone": (24, 2), "cell": (16, 4), "beacon": (16, 2),
           "hook": (16, 1), "bead": (8, 1), "spark": (16, 4),
           "wash": (16, 4), "exit": (32, 1), "blink": (8, 1)}
# Pictures in a row of a sheet, which can be 1024 pixels wide.
IN_ROW = 13
PIECES = ("hull", "beam", "glass", "acid", "reactor", "mast", "lamp", "tank", "dish",
          "line", "tower", "cab", "chimney", "poster", *city.PIECES)
# What is only for the eye gets less light: it must not look like something to stand on.
ASIDES = ("lamp", "tank", "dish", "tower", "cab", "chimney", "poster")

# The comments of each map, which the editor needs.
ABOUT = ["Made by tools/tether_art.", "tiles gfx/land.png", "block 16"]
# The levels have two palettes, the city one, and the sprites and the font the last.
LEVEL_PALETTES = 2
# Playfield cells reach 1024 tiles (`CELL_TILES` in
# `crates/rivet-assets/src/packer/layout.rs`), of which the font takes 96.
MOST_TILES = 900
# The built-in font always has two entries of a palette: white, and a dark blue that
# only it uses (`INK` and `SHADOW` in `crates/rivet-assets/src/font.rs`).
WHITE = (255, 255, 255)
DITHER = 0.045
ASIDE = 0.4

# The figures of the counter: 5 pixels of each of 7 rows, from the highest bit on.
FIGURES = ("0E 11 13 15 19 11 0E", "04 0C 04 04 04 04 0E", "0E 11 01 06 08 10 1F",
           "0E 11 01 06 01 11 0E", "02 06 0A 12 1F 02 02", "1F 10 1E 01 01 11 0E",
           "06 08 10 1E 11 11 0E", "1F 01 02 04 08 08 08", "0E 11 11 0E 11 11 0E",
           "0E 11 11 0F 01 02 0C")


def everything() -> list[str]:
    return [*PIECES, *(f"{name}{i}" for name, (_, count) in SPRITES.items() for i in range(count))]


class Renders:
    """The renders in a folder, at the size of the game."""

    def __init__(self, folder: pathlib.Path):
        self.folder = folder

    def piece(self, name: str) -> tuple[np.ndarray, np.ndarray]:
        """The light of a model without what is behind it, and where the model is."""
        picture = np.asarray(Image.open(self.folder / f"{name}.png").convert("RGBA"), float)
        cover = picture[..., 3:] / 255
        both = np.dstack((colors.to_linear(picture[..., :3]) * cover, cover))
        rows, columns = both.shape[0] // SAMPLES, both.shape[1] // SAMPLES
        both = both.reshape(rows, SAMPLES, columns, SAMPLES, 4).mean((1, 3))
        light, cover = both[..., :3], both[..., 3]
        return light / np.maximum(cover, 1e-6)[..., None], cover >= 0.5


def _part(at: int, size: int, whole: int) -> int:
    """Which tile of a piece shows tile `at` of `size`: its ends are those of the piece,
    and between them four tiles repeat, in step with the first."""
    if at == 0 or whole == size:
        return at
    return whole - 1 if at == size - 1 else 4 + at % 4


class Place:
    """All sections of a place as light, side by side, and what kind each of their cells is.
    They share one sheet of cells."""

    def __init__(self, renders: Renders, sections: Sequence[Section]):
        self.sections = sections
        self.pieces = {name: renders.piece(name) for name in PIECES}
        for name in ASIDES:
            light, there = self.pieces[name]
            self.pieces[name] = light * ASIDE, there
        self.width = sum(section.width for section in sections)
        size = (layout.HEIGHT * CELL, self.width * CELL)
        self.light = np.zeros((*size, 3))
        self.there = np.zeros(size, bool)
        left = 0
        for section in sections:
            self._build(section, left * SIDE)
            left += section.width

    def _build(self, section: Section, left: int):
        """Puts a section together from the column `left` of tiles on."""
        for x, y in section.masts():
            self._put("mast", left + x * SIDE, 0, lambda r, c: ((r - y * SIDE) % 4, c), y * SIDE, 2)
        for name, x, y in section.props:
            rows, columns = self._size(name)
            self._put(name, left + x * SIDE, y * SIDE - rows, lambda r, c: (r, c), rows, columns)
        for x, y, w in section.lines:
            self._put("line", left + x * SIDE, y * SIDE, lambda r, c: (r, c % SIDE), 1, w * SIDE)
        for style, *place in section.pieces():
            x, y, w, h = (part * SIDE for part in place)
            rows, columns = self._size(style)

            def source(r, c):
                if style == "reactor":
                    return r, c
                if style == "acid":
                    return min(r, rows - 1), 4 + c % 4
                return _part(r, h, rows), _part(c, w, columns)

            self._put(style, left + x, y, source, h, w)

    def _size(self, name: str) -> tuple[int, int]:
        """How many tiles a piece is high and wide."""
        rows, columns = self.pieces[name][1].shape
        return rows // TILE, columns // TILE

    def _put(self, name, x, y, source, rows, columns):
        """Puts tiles of a piece from the tile x, y on; `source` says which."""
        light, there = self.pieces[name]
        for r in range(rows):
            for c in range(columns):
                if not (0 <= y + r < layout.HEIGHT * SIDE and 0 <= x + c < self.width * SIDE):
                    continue
                row, column = source(r, c)
                from_ = np.s_[row * TILE:(row + 1) * TILE, column * TILE:(column + 1) * TILE]
                to = np.s_[(y + r) * TILE:(y + r + 1) * TILE, (x + c) * TILE:(x + c + 1) * TILE]
                mask = there[from_]
                self.light[to][mask] = light[from_][mask]
                self.there[to] |= mask

    def sheet(self) -> tuple[np.ndarray, list[list[int | None]]]:
        """The different cells as one picture, and the number of each in the sections."""
        shown = colors.dithered(colors.to_lab(self.light), DITHER)
        grids = [layout.grid(section) for section in self.sections]
        cells = [[cell for grid in grids for cell in grid[row]] for row in range(layout.HEIGHT)]
        looks: dict[tuple[int, bytes], tuple[np.ndarray, np.ndarray]] = {}
        keys: list[list[tuple[int, bytes] | None]] = []
        for y, row in enumerate(cells):
            line: list[tuple[int, bytes] | None] = []
            for x, cell in enumerate(row):
                spot = np.s_[y * CELL:(y + 1) * CELL, x * CELL:(x + 1) * CELL]
                kind = cell[0] if cell else AIR
                if not self.there[spot].any():
                    if kind != AIR:
                        raise SystemExit(f"nothing is drawn at {x}, {y}")
                    line.append(None)
                    continue
                key = (kind, shown[spot][self.there[spot]].tobytes() + self.there[spot].tobytes())
                looks.setdefault(key, (shown[spot], self.there[spot]))
                line.append(key)
            keys.append(line)
        order = sorted(looks, key=lambda key: key[0])
        numbers = _numbered(order)
        inks, owners = colors.share_palettes([looks[key][0][looks[key][1]] for key in order], LEVEL_PALETTES)
        # `tile_of` in `src/world.rv` counts on 16 in a row.
        columns = 16
        picture = np.zeros((-(-(numbers[order[-1]] + 1) // columns) * CELL, columns * CELL, 4), np.uint8)
        for key, owner in zip(order, owners):
            lab, there = looks[key]
            y, x = divmod(numbers[key], columns)
            picture[y * CELL:(y + 1) * CELL, x * CELL:(x + 1) * CELL] = inked(lab, there, inks[owner])
        return picture, [[None if key is None else numbers[key] for key in line] for line in keys]


def _numbered(order: list[tuple[int, bytes]]) -> dict[tuple[int, bytes], int]:
    """The number of each cell in the sheet, counting from the first of its kind."""
    starts = layout.KIND_STARTS
    numbers: dict[tuple[int, bytes], int] = {}
    for kind, start in starts.items():
        # `ground` in `src/ground.rv` holds each as a byte, and 0 for none.
        end = min((other for other in starts.values() if other > start), default=255)
        same = [key for key in order if key[0] == kind]
        if len(same) > end - start:
            raise SystemExit(f"{len(same)} different cells of kind {kind} are too many")
        numbers |= {key: start + i for i, key in enumerate(same)}
    return numbers


def inked(lab, there, inks) -> np.ndarray:
    """A picture in some inks, see-through where nothing is."""
    picture = np.zeros((*there.shape, 4), np.uint8)
    picture[..., :3] = colors.paint(lab, inks)
    picture[..., 3] = there * 255
    picture[~there] = 0
    return picture


def different_tiles(picture: np.ndarray) -> int:
    """How many tiles video memory needs, where a mirrored one is no other."""
    seen = set()
    for y in range(0, picture.shape[0], TILE):
        for x in range(0, picture.shape[1], TILE):
            tile = picture[y:y + TILE, x:x + TILE]
            looks = (tile, tile[::-1], tile[:, ::-1], tile[::-1, ::-1])
            seen.add(min(look.tobytes() for look in looks))
    return len(seen)


def sprites(renders: Renders) -> dict[str, np.ndarray]:
    """All sprites, in one palette with the font."""
    made = {name: [renders.piece(f"{name}{i}") for i in range(count)]
            for name, (_, count) in SPRITES.items()}
    # Each kind counts the same, or the many pictures of the robot would take every ink.
    chance = np.random.default_rng(4)
    points = []
    for name, pictures in made.items():
        lab = np.concatenate([colors.to_lab(light)[there] for light, there in pictures])
        points.append(lab[chance.choice(len(lab), 4000 if name == "robot" else 500)])
    white = np.flatnonzero((colors.GRID == WHITE).all(1))
    inks = np.unique(np.concatenate((colors.choose_inks(np.concatenate(points), colors.INKS - 2), white)))
    shown = {name: _rows([inked(colors.dithered(colors.to_lab(light), 0.02), there, inks)
                          for light, there in pictures]) for name, pictures in made.items()}
    darkest = colors.GRID[inks][colors.GRID_LAB[inks][:, 0].argmin()]
    return {**shown, "digits": np.hstack([_figure(rows, darkest) for rows in FIGURES])}


def _rows(pictures: list[np.ndarray]) -> np.ndarray:
    return np.vstack([np.hstack(pictures[i:i + IN_ROW]) for i in range(0, len(pictures), IN_ROW)])


def _figure(rows: str, dark) -> np.ndarray:
    """A figure in white, with a shadow to its lower right."""
    bits = np.zeros((TILE, TILE), bool)
    for y, row in enumerate(rows.split()):
        bits[y, :5] = [int(row, 16) >> (4 - x) & 1 for x in range(5)]
    picture = np.zeros((TILE, TILE, 4), np.uint8)
    picture[np.roll(bits, (1, 1), (0, 1))] = (*dark, 255)
    picture[bits] = (*WHITE, 255)
    return picture


def _coast() -> tuple[np.ndarray, list[int]]:
    """The map, and below it its tiles with windows again, with the lights on. Also the
    places of these, in the order in which they are lit."""
    dark, bright, windows = coast.paint()
    both = np.concatenate((dark, bright))
    there = both[..., 3] >= 128
    lab = colors.dithered(colors.to_lab(colors.to_linear(both[..., :3].astype(float))), DITHER * 0.4)
    both = inked(lab, there, colors.choose_inks(lab[there]))
    dark, bright = np.split(both, 2)
    places = sorted({y // TILE * coast.WIDE + x // TILE for x, y in windows})
    np.random.default_rng(3).shuffle(places)
    rows = -(-len(places) // coast.WIDE)
    below = np.zeros((rows * TILE, coast.WIDE * TILE, 4), np.uint8)
    for i, place in enumerate(places):
        (y, x), (row, column) = divmod(place, coast.WIDE), divmod(i, coast.WIDE)
        tile = bright[y * TILE:(y + 1) * TILE, x * TILE:(x + 1) * TILE]
        below[row * TILE:(row + 1) * TILE, column * TILE:(column + 1) * TILE] = tile
    return np.concatenate((dark, below)), places


def write(renders_in: pathlib.Path, project: pathlib.Path) -> None:
    """Makes the pictures, the map and `src/layout.rv`."""
    renders = Renders(renders_in)
    land, cells = Place(renders, dusk.SECTIONS).sheet()
    town, windows = city.paint(renders, inked)
    shore, lit = _coast()
    pictures = {"land": land, "city": town, "coast": shore, **sprites(renders)}
    tiles = {name: different_tiles(pictures[name]) for name in ("land", "city")}
    print(f"{tiles} different tiles, at most {MOST_TILES} together")
    if sum(tiles.values()) > MOST_TILES:
        raise SystemExit("there are too many different tiles")
    for name, picture in pictures.items():
        Image.fromarray(picture).save(project / "gfx" / f"{name}.png", optimize=True)
    left = 0
    for section in dusk.SECTIONS:
        rows = [["." if cell is None else cell for cell in row[left:left + section.width]] for row in cells]
        levels.write(project / f"maps/dusk/{section.name}.map", ABOUT, rows)
        left += section.width
    (project / "src/layout.rv").write_text(layout.source(windows, lit), "utf-8", newline="\n")
