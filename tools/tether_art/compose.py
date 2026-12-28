"""Puts the renders together: the level, the city behind it and the sprites."""

import pathlib

import numpy as np
from PIL import Image

import inks as colors
import layout
import levels
from layout import AIR, CELL, TILE

# How many tiles a cell of the level is wide and high.
SIDE = CELL // TILE

# Blender's Python has `bpy`, which the models need; this one only needs their sizes.
SAMPLES = 4
SPRITES = {"robot": (32, 39), "drone": (24, 2), "cell": (16, 4), "beacon": (16, 2),
           "hook": (16, 1), "bead": (8, 1), "spark": (16, 4)}
# Pictures in a row of a sheet, which can be 1024 pixels wide.
IN_ROW = 13
PIECES = ("hull", "beam", "glass", "acid", "reactor", "mast", "lamp", "tank", "dish",
          "spire", "slab", "dome", "machine")

# The level has two palettes, the city one, and the sprites and the font the last.
LEVEL_PALETTES = 2
# Playfield cells reach 1024 tiles (`CELL_TILES` in
# `crates/rivet-assets/src/packer/layout.rs`), of which the font takes 96.
MOST_TILES = 900
# The built-in font always has two entries of a palette: white, and a dark blue that
# only it uses (`INK` and `SHADOW` in `crates/rivet-assets/src/font.rs`).
WHITE = (255, 255, 255)
DITHER = 0.045
# How much light what is only for the eye gets: it must not look like something to stand on.
ASIDE = 0.4
DISTANT = 0.62
CITY = (512, 256)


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


class Level:
    """The level as light, and what kind each of its cells is."""

    def __init__(self, renders: Renders):
        self.pieces = {name: renders.piece(name) for name in PIECES}
        for name in {name for name, _, _ in layout.PROPS}:
            light, there = self.pieces[name]
            self.pieces[name] = light * ASIDE, there
        size = (layout.HEIGHT * CELL, layout.WIDTH * CELL)
        self.light = np.zeros((*size, 3))
        self.there = np.zeros(size, bool)
        for name, x, y in layout.PROPS:
            _, there = self.pieces[name]
            rows, columns = there.shape[0] // TILE, there.shape[1] // TILE
            self._put(name, x * SIDE, y * SIDE - rows, lambda r, c: (r, c), rows, columns)
        for x, y in layout.MASTS:
            self._put("mast", x * SIDE, 0, lambda r, c: ((r - y * SIDE) % 4, c), y * SIDE, 2)
        for style, *place in layout.BLOCKS:
            x, y, w, h = (part * SIDE for part in place)
            _, there = self.pieces[style]
            rows, columns = there.shape[0] // TILE, there.shape[1] // TILE

            def source(r, c):
                if style == "reactor":
                    return r, c
                if style == "acid":
                    return min(r, rows - 1), 4 + c % 4
                return _part(r, h, rows), _part(c, w, columns)

            self._put(style, x, y, source, h, w)

    def _put(self, name, x, y, source, rows, columns):
        """Puts tiles of a piece from the tile x, y on; `source` says which."""
        light, there = self.pieces[name]
        for r in range(rows):
            for c in range(columns):
                if not (0 <= y + r < layout.HEIGHT * SIDE and 0 <= x + c < layout.WIDTH * SIDE):
                    continue
                row, column = source(r, c)
                from_ = np.s_[row * TILE:(row + 1) * TILE, column * TILE:(column + 1) * TILE]
                to = np.s_[(y + r) * TILE:(y + r + 1) * TILE, (x + c) * TILE:(x + c + 1) * TILE]
                mask = there[from_]
                self.light[to][mask] = light[from_][mask]
                self.there[to] |= mask

    def sheet(self) -> tuple[np.ndarray, list[list[int | None]], dict[int, int]]:
        """The different cells as one picture, the number of each in the level, and the
        first of each kind."""
        shown = colors.dithered(colors.to_lab(self.light), DITHER)
        cells = layout.grid()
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
        # `ground` in `src/ground.rv` holds each as a byte, and 0 for none.
        if len(order) > 255:
            raise SystemExit("the level has too many different cells")
        numbers = {key: i for i, key in enumerate(order)}
        first = {kind: sum(key[0] < kind for key in order) for kind in layout.KIND_NAMES}
        inks, owners = colors.share_palettes([looks[key][0][looks[key][1]] for key in order], LEVEL_PALETTES)
        # `draw_part` in `src/world.rv` counts on 16 in a row.
        columns = 16
        picture = np.zeros((-(-len(order) // columns) * CELL, columns * CELL, 4), np.uint8)
        for i, (key, owner) in enumerate(zip(order, owners)):
            lab, there = looks[key]
            y, x = divmod(i, columns)
            picture[y * CELL:(y + 1) * CELL, x * CELL:(x + 1) * CELL] = _inked(lab, there, inks[owner])
        return picture, [[None if key is None else numbers[key] for key in line] for line in keys], first


def _inked(lab, there, inks) -> np.ndarray:
    picture = np.zeros((*there.shape, 4), np.uint8)
    picture[..., :3] = colors.paint(lab, inks)
    picture[..., 3] = there * 255
    picture[~there] = 0
    return picture


def city(renders: Renders) -> np.ndarray:
    """The city on the other playfield, which leaves the sky to a gradient. Towers further
    back are seen through more of the evening's haze."""
    width, height = CITY
    light, seen = np.zeros((height, width, 3)), np.zeros((height, width), bool)
    haze = colors.to_linear(np.array(layout.HAZE))
    for name, far, column, row in layout.CITY:
        piece, there = renders.piece(name)
        piece = (piece * (1 - far) + haze * far) * DISTANT
        # The windows below the crown go on down to the ground.
        body = 0 if name == "machine" else 32
        x, y = column * TILE, row * TILE
        while y < height:
            rows = min(len(piece), height - y)
            to = np.ix_(range(y, y + rows), [(x + i) % width for i in range(piece.shape[1])])
            mask = there[:rows]
            light[to] = np.where(mask[..., None], piece[:rows], light[to])
            seen[to] |= mask
            y += rows
            if not body:
                break
            piece, there = piece[-body:], there[-body:]
    lab = colors.dithered(colors.to_lab(light), DITHER * 0.4)
    return _inked(lab, seen, colors.choose_inks(lab[seen]))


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
    shown = {name: _rows([_inked(colors.dithered(colors.to_lab(light), 0.02), there, inks)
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


def write(renders_in: pathlib.Path, project: pathlib.Path) -> None:
    """Makes the pictures, the map and `src/layout.rv`."""
    renders = Renders(renders_in)
    land, cells, first = Level(renders).sheet()
    pictures = {"land": land, "city": city(renders), **sprites(renders)}
    tiles = {name: different_tiles(pictures[name]) for name in ("land", "city")}
    print(f"{tiles} different tiles, at most {MOST_TILES} together")
    if sum(tiles.values()) > MOST_TILES:
        raise SystemExit("there are too many different tiles")
    for name, picture in pictures.items():
        Image.fromarray(picture).save(project / "gfx" / f"{name}.png", optimize=True)
    levels.write(project / "maps/level.map", ["Made by tools/tether_art.", "tiles gfx/land.png", "block 16"],
                 [["." if cell is None else cell for cell in row] for row in cells])
    (project / "src/layout.rv").write_text(layout.source(first), "utf-8", newline="\n")
