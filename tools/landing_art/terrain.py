"""Puts renders of pieces together to levels, and reduces those to the tiles and colours of the
consoles."""

import pathlib

import numpy as np
from PIL import Image

import casts
import cliffs
import inks
import skies

TILE = 8
RENDERS = pathlib.Path(__file__).parents[2] / "target/landing_art"
# Pieces that Nano Banana 3 has painted over their renders: see `tools/pixel_forge`.
PAINTED = pathlib.Path(__file__).parent / "painted"
# How deep things sink into the ground, in pixels. Painted ones stand on it instead: where both are in one
# tile, each thing would need tiles of its own at each place.
FEET = 4
DITHER = 0.0
VIEW_DITHER = 0.03
# How much stronger the colours of the ground are than in the render, whose light is soft.
RICH = 1.25
# How much more than its pixels the colour of a whole tile says when alike ones are looked for: a
# tile that is lighter than its neighbours is seen as a square.
WHOLE = 14.0
# The darkest colours besides black and grey: next to those they look like dirt.
MURKY = [i for i, color in enumerate(inks.GRID) if color.max() <= 52 and color.min() == 0 and color.max() > 0]
# The kinds of cells: see `ground.rv`.
AIR, SOLID, PLANK, DEADLY, UP, DOWN, BELT, SEA = -1, 1, 2, 3, 4, 6, 8, 9
# How deep the ground of a slope is as its picture has it, in pixels.
CRUST = 24
# Where it gets dark below the surface, in pixels, and how dark.
SOIL = 28
DEEP = 0.55


def is_painted(name: str) -> bool:
    """Whether there is a piece that was painted, which goes before its render."""
    return (PAINTED / f"{name}.png").is_file()


def piece(name: str) -> tuple[np.ndarray, np.ndarray]:
    """The light of a piece at the size of the game, and where something is."""
    if not is_painted(name):
        return rendered(name)
    dots = _painted_dots(name)
    return inks.to_linear(dots[..., :3]), dots[..., 3] > 0


def painted_strip(name: str) -> tuple[tuple[np.ndarray, np.ndarray], int]:
    """A painted strip of ground as `cliffs.py` takes it, and the row of its surface."""
    origin = casts.CASTS[f"{name}-"].at[1]
    return piece(name), origin


def _painted_dots(name: str) -> np.ndarray:
    return np.asarray(Image.open(PAINTED / f"{name}.png").convert("RGBA"))


def inks_of(name: str) -> np.ndarray:
    """The colours of a painted piece as numbers in `inks.GRID`."""
    dots = _painted_dots(name)
    colors = np.unique(dots[dots[..., 3] > 0][:, :3], axis=0)
    return np.unique(inks.distances(inks.to_lab(inks.to_linear(colors)), inks.GRID_LAB).argmin(1))


def rendered(name: str) -> tuple[np.ndarray, np.ndarray]:
    """The light of a render at the size of the game, and where something is."""
    picture = np.asarray(Image.open(RENDERS / f"{name}-0.png").convert("RGBA"), float)
    width, height = casts.CASTS[f"{name}-"].size
    fine = picture.shape[1] // width
    cover = picture[..., 3:] / 255
    both = np.dstack((inks.to_linear(picture[..., :3]) * cover, cover))
    both = both.reshape(height, fine, width, fine, 4).mean((1, 3))
    return both[..., :3] / np.maximum(both[..., 3:], 1e-6), both[..., 3] >= 0.5


def distant(name: str) -> tuple[np.ndarray, np.ndarray]:
    """A piece of what is far behind, in the colours of its ramp."""
    light, there = piece(name)
    return skies.shaded(name, light, there), there


def width_of(name: str) -> int:
    """How many cells a piece is wide."""
    return (_painted_dots(name).shape[1] if is_painted(name) else casts.CASTS[f"{name}-"].size[0]) // TILE


def joined(parts: tuple[tuple[str, int], ...]) -> tuple[np.ndarray, np.ndarray]:
    """Pieces over each other, each from its row of cells on."""
    pieces = [(piece(name), row * TILE) for name, row in parts]
    height = max(there.shape[0] + top for (_, there), top in pieces)
    light, seen = np.zeros((height, pieces[0][0][1].shape[1], 3)), np.zeros((height, pieces[0][0][1].shape[1]), bool)
    for (shine, there), top in pieces:
        spot = np.s_[top:top + there.shape[0]]
        light[spot][there] = shine[there]
        seen[spot] |= there
    return light, seen


def patched(under, over, x: int, y: int) -> tuple[np.ndarray, np.ndarray]:
    """The part of a picture that another covers, with that on it. `x`, `y` is its cell there."""
    shine, there = over
    spot = np.s_[y * TILE:y * TILE + there.shape[0], x * TILE:x * TILE + there.shape[1]]
    light, seen = under[0][spot], under[1][spot]
    return np.where(there[..., None], shine, light), there | seen


def lit(light: np.ndarray, there: np.ndarray, middle: float | None) -> tuple[np.ndarray, np.ndarray]:
    """A picture in Oklab, so bright that half of it is above `middle`, in lightness from 0 to 1.
    Its darkest parts lose some colour: the consoles have only 8 steps of each colour, of which
    the first is far from black, and a dark brown would become a bright red. What was painted
    has its light already: `middle` is None."""
    lab = inks.to_lab(light)
    if middle is None:
        return lab, there
    seen = lab[there][:, 0]
    seen = seen[seen > 0.08]
    power = np.log(middle) / np.log(np.clip(np.median(seen), 0.05, 0.95)) if seen.size else 1.0
    before = np.clip(lab[..., 0], 0, 1)
    lab[..., 0] = before ** power
    lab[..., 1:] *= np.clip(lab[..., :1] / 0.42, 0.25, 1.0) * RICH
    return lab, there


class Land:
    """A picture of cells that pieces are put on, and what one stands on in it."""

    def __init__(self, width: int, height: int = 28):
        self.width, self.height = width, height
        self.light = np.zeros((height * TILE, width * TILE, 3))
        self.there = np.zeros(self.light.shape[:2], bool)
        self.solid = np.full((height, width), AIR)

    def put(self, name: str, x: int, y: int, left=0, top=0, wide=None, high=None, light=1.0):
        """Puts a piece, or the part of it from `left`, `top` on, with its origin on the cell
        x, y. All are counted in cells. Strips go on after their end."""
        if name not in _known:
            _known[name] = distant(name) if name in skies.RAMPS else piece(name)
        shine, there = _known[name]
        cast = casts.CASTS.get(f"{name}-")
        at_x, at_y = cast.at if cast else (0, 0)
        rows, columns = there.shape
        if is_painted(name) and 0 < rows - at_y <= FEET:
            rows = at_y
        high = rows - top * TILE if high is None else high * TILE
        wide = columns - left * TILE if wide is None else wide * TILE
        for row in range(high):
            to = y * TILE - at_y + row + top * TILE
            if not 0 <= to < self.light.shape[0]:
                continue
            across = np.arange(wide)
            into = x * TILE - at_x + across + (left * TILE if at_x else 0)
            fits = (into >= 0) & (into < self.light.shape[1])
            from_ = (left * TILE + across[fits]) % columns
            row_from = min(row + top * TILE, rows - 1)
            seen = there[row_from, from_]
            self.light[to, into[fits][seen]] = shine[row_from, from_][seen] * light
            self.there[to, into[fits][seen]] = True

    def drown(self, row: int):
        """Repeats the two rows of cells before `row` down to the lowest."""
        last = np.s_[(row - 2) * TILE:row * TILE]
        for at in range(row, self.height, 2):
            here = np.s_[at * TILE:(at + 2) * TILE]
            rows = self.light[here].shape[0]
            self.light[here] = self.light[last][:rows] * 0.8
            self.there[here] = self.there[last][:rows]

    def mark(self, x: int, y: int, wide: int, high: int, kind: int):
        self.solid[max(y, 0):y + high, max(x, 0):x + wide] = kind

    # ---- What most stages have ----

    def ground(self, x: int, y: int, wide: int, name: str, phase=0, left=True, right=True, deep=True):
        """A piece of ground from its strip, with the ends that are seen. If it is `deep` it goes on
        below the strip."""
        if is_painted(name):
            self._painted_ground(name, x, y, wide, phase, left, right)
            return
        rows = casts.CASTS[f"{name}-"].size[1] // TILE
        columns = casts.CASTS[f"{name}-"].size[0] // TILE
        for i in range(0, wide, columns):
            self.put(name, x + i, y, (phase + x) % columns, wide=min(columns, wide - i))
        if deep:
            self.fill(x, y + rows - -(-casts.CASTS[f"{name}-"].at[1] // TILE), wide, y)
        if left:
            self._end(name, "left", x, y)
        if right:
            self._end(name, "right", x + wide, y)
        self.mark(x, y, wide, self.height - y, SOLID)

    def _painted_ground(self, name, x, y, wide, phase, left, right):
        strip, origin = painted_strip(name)
        cliffs.ground(self, strip, origin, x, y, wide, phase)
        for seen, side, at in ((left, -1, x), (right, 1, x + wide)):
            if seen:
                cliffs.end(self, strip, origin, at, y, phase, side)
        self.mark(x, y, wide, self.height - y, SOLID)

    def _end(self, name, side, x, y):
        width, height = casts.CASTS[f"{name}{side}-"].size
        at_x, at_y = casts.CASTS[f"{name}{side}-"].at
        left = x * TILE - at_x
        top = y * TILE - at_y
        clear = np.s_[max(top, 0):, max(left, 0):left + width]
        # Below the end the last rows of it go on.
        self.there[clear] = False
        self.put(f"{name}{side}", x, y)
        bottom = top + height
        while bottom < self.height * TILE:
            for row in range(16):
                if bottom + row < self.height * TILE:
                    self.light[bottom + row, max(left, 0):left + width] = self.light[bottom + row - 16, max(left, 0):left + width] * 0.8
                    self.there[bottom + row, max(left, 0):left + width] = self.there[bottom + row - 16, max(left, 0):left + width]
            bottom += 16

    def fill(self, x: int, y: int, wide: int, surface: int):
        """Repeats the last two rows of cells of a strip down to the lowest. `y` is the row below
        it, and what lies deep is dark: the eye belongs to the surface."""
        across = np.s_[x * TILE:(x + wide) * TILE]
        deep = np.s_[surface * TILE + SOIL:y * TILE, across]
        self.light[deep] = _deep(self.light[deep])
        for row in range(y * TILE, self.height * TILE):
            self.light[row, across] = self.light[row - 2 * TILE, across]
            self.there[row, across] = self.there[row - 2 * TILE, across]

    def slope(self, x: int, y: int, name: str, wide: int, up: bool, phase=0):
        """A slope of `wide` cells, from the height `y` on: every second cell it is one higher, or
        one lower."""
        strip, low = name.removesuffix("up" if up else "down"), y if up else y + wide // 2
        for i in range(wide):
            step = i // 2
            row = y - 1 - step if up else y + step
            self.mark(x + i, row, 1, self.height - row, SOLID)
            self.solid[row, x + i] = (UP if up else DOWN) + i % 2
        if is_painted(strip):
            cliffs.slope(self, *painted_strip(strip), x, low, wide, up, phase)
        else:
            self.put(name, x, y)
            self._stand(strip, x, low, wide, up)

    def _stand(self, strip: str, x: int, low: int, wide: int, up: bool):
        """What is below a slope leans like it and goes on like the strips on both sides, the
        lower of which has its surface on the row `low`: the picture of a slope ends as a cliff."""
        shine, there = _known.get(strip) or piece(strip)
        origin = casts.CASTS[f"{strip}-"].at[1]
        rows, columns = there.shape
        for i in range(wide * TILE):
            surface = low * TILE - (i if up else wide * TILE - i) // 2
            for to in range(surface + CRUST, self.height * TILE):
                row = to - surface + origin
                while row >= rows:
                    row -= 2 * TILE
                at = np.s_[row, (x * TILE + i) % columns]
                self.light[to, x * TILE + i] = _deep(shine[at]) if to - surface >= SOIL else shine[at]
                self.there[to, x * TILE + i] = there[at]

    def plank(self, x: int, y: int, wide: int, name: str):
        columns = casts.CASTS[f"{name}-"].size[0] // TILE
        for i in range(0, wide, columns):
            self.put(name, x + i, y, wide=min(columns, wide - i))
        self.mark(x, y, wide, 1, PLANK)


def _deep(light: np.ndarray) -> np.ndarray:
    """Dark, and rather grey: a dark colour would get the loudest of the few dark inks."""
    return (light + light.mean(-1, keepdims=True)) / 2 * DEEP


_known: dict[str, tuple[np.ndarray, np.ndarray]] = {}


# ---- Tiles ----

class Sheet:
    """The different tiles of several pictures in Oklab, as few as wanted: those that are most alike
    become one."""

    def __init__(self, pictures: list[tuple[np.ndarray, np.ndarray]], most: int, dither=DITHER):
        labs = [inks.dithered(lab, dither) for lab, _ in pictures]
        self.tiles: list[tuple[np.ndarray, np.ndarray]] = []
        known: dict[bytes, int] = {}
        counts: list[int] = []
        self.grids = []
        for lab, (_, there) in zip(labs, pictures):
            rows, columns = there.shape[0] // TILE, there.shape[1] // TILE
            grid = np.full((rows, columns), -1)
            for r, c in np.ndindex(rows, columns):
                spot = np.s_[r * TILE:(r + 1) * TILE, c * TILE:(c + 1) * TILE]
                mask = there[spot]
                if not mask.any():
                    continue
                look = np.where(mask[..., None], lab[spot], 0)
                key = np.round(look, 5).tobytes() + mask.tobytes()
                if key not in known:
                    known[key] = len(self.tiles)
                    self.tiles.append((look, mask))
                    counts.append(0)
                counts[known[key]] += 1
                grid[r, c] = known[key]
            self.grids.append(grid)
        self.found = len(self.tiles)
        if len(self.tiles) > most:
            self._merge(most, np.array(counts))

    def _merge(self, most: int, counts: np.ndarray):
        """Takes the pair whose difference is seen least again and again. What is there and what
        is not has to be the same."""
        flat = np.array([np.concatenate((look.reshape(-1), look.mean((0, 1)) * WHOLE, mask.reshape(-1) * 0.9))
                         for look, mask in self.tiles])
        size = (flat ** 2).sum(1)
        far = size[:, None] + size[None] - 2 * flat @ flat.T
        # What is seen often costs more to change.
        weight = np.sqrt(np.minimum(counts[:, None], counts[None]))
        cost = far * weight
        np.fill_diagonal(cost, np.inf)
        owner = np.arange(len(flat))
        alive = np.ones(len(flat), bool)
        left = len(flat)
        while left > most:
            a, b = np.unravel_index(cost.argmin(), cost.shape)
            if counts[a] < counts[b]:
                a, b = b, a
            owner[owner == b] = a
            counts[a] += counts[b]
            alive[b] = False
            cost[b, :] = cost[:, b] = np.inf
            line = far[a] * np.sqrt(np.minimum(counts[a], counts))
            line[~alive] = np.inf
            line[a] = np.inf
            cost[a, :] = cost[:, a] = line
            left -= 1
        names = {old: new for new, old in enumerate(np.flatnonzero(alive))}
        self.tiles = [self.tiles[i] for i in np.flatnonzero(alive)]
        numbers = np.array([names[owner[i]] for i in range(len(owner))])
        self.grids = [np.where(grid < 0, -1, numbers[np.maximum(grid, 0)]) for grid in self.grids]


def own_inks(sheet: Sheet) -> np.ndarray:
    """The inks of a sheet that was painted in no more than there are, and black, which each has."""
    points = np.unique(np.concatenate([look[mask] for look, mask in sheet.tiles]).round(5), axis=0)
    found = np.unique([0, *inks.distances(points, inks.GRID_LAB).argmin(1)])
    if len(found) > inks.INKS:
        raise SystemExit(f"what was painted has {len(found)} colours, and there is room for {inks.INKS}")
    return found


def colored(sheets: list[Sheet], fixed: tuple, columns=16) -> list[np.ndarray]:
    """The sheets as pictures, each with a palette of its own: what is far has few colours that are
    near each other, which something near would take away from it. `fixed` has for each sheet the
    colours that it needs, whatever else is in it."""
    looks = [tile for sheet in sheets for tile in sheet.tiles]
    found = [chosen(sheet, needed) for sheet, needed in zip(sheets, fixed)]
    owners = [n for n, sheet in enumerate(sheets) for _ in sheet.tiles]
    # The darkest of each is black, which is what shadows and the inside of the ground are.
    for palette in found:
        palette[inks.GRID_LAB[palette][:, 0].argmin()] = 0
    made, at = [], 0
    for sheet in sheets:
        rows = -(-len(sheet.tiles) // columns)
        picture = np.zeros((rows * TILE, columns * TILE, 4), np.uint8)
        for i, (look, mask) in enumerate(sheet.tiles):
            y, x = divmod(i, columns)
            spot = picture[y * TILE:(y + 1) * TILE, x * TILE:(x + 1) * TILE]
            spot[..., :3] = inks.paint(look, found[owners[at + i]])
            spot[..., 3] = 255
            spot[~mask] = 0
        made.append(picture)
        at += len(sheet.tiles)
    return made


def painted(light: np.ndarray, there: np.ndarray, count: int) -> tuple[np.ndarray, np.ndarray]:
    """A large picture in `count` palettes, of which each tile has one. Its light stays as it is."""
    lab = inks.to_lab(light)
    lab[..., 0] = 0.10 + 0.95 * lab[..., 0]
    lab[..., 1:] *= np.clip(lab[..., :1] / 0.42, 0.15, 1.0)
    spots = [np.s_[r:r + TILE, c:c + TILE] for r in range(0, there.shape[0], TILE) for c in range(0, there.shape[1], TILE)
             if there[r:r + TILE, c:c + TILE].any()]
    if count == 1:
        palettes, owners = [clear_inks(lab[there], inks.INKS)], [0] * len(spots)
    else:
        palettes, owners = inks.share_palettes([lab[spot][there[spot]] for spot in spots], count, 8)
    grey = int(np.flatnonzero((inks.GRID == 52).all(1))[0])
    palettes = [np.unique(np.where(np.isin(palette, MURKY), grey, palette)) for palette in palettes]
    soft = inks.dithered(lab, VIEW_DITHER)
    for spot, owner in zip(spots, owners):
        lab[spot] = inks.to_lab(inks.to_linear(inks.paint(soft[spot], palettes[owner])))
    return lab, there


def staged(name: str, size: tuple[int, int], at: tuple[int, int]) -> tuple[np.ndarray, np.ndarray]:
    """A painted piece in Oklab on an empty picture of `size`, with its corner `at` a place in it or beside it."""
    light, there = piece(name)
    (wide, high), (x, y) = size, at
    lab, seen = np.zeros((high, wide, 3)), np.zeros((high, wide), bool)
    part = np.s_[max(0, -y):high - y, max(0, -x):wide - x]
    rows, columns = there[part].shape
    spot = np.s_[max(0, y):max(0, y) + rows, max(0, x):max(0, x) + columns]
    lab[spot], seen[spot] = inks.to_lab(light)[part], there[part]
    return lab, seen


def placed(sheet: Sheet, columns=16) -> np.ndarray:
    """The tiles of a sheet whose pictures have their colours already."""
    picture = np.zeros((-(-len(sheet.tiles) // columns) * TILE, columns * TILE, 4), np.uint8)
    for i, (look, mask) in enumerate(sheet.tiles):
        y, x = (part * TILE for part in divmod(i, columns))
        picture[y:y + TILE, x:x + TILE, :3] = inks.paint(look, np.arange(len(inks.GRID)))
        picture[y:y + TILE, x:x + TILE, 3] = 255
        picture[y:y + TILE, x:x + TILE][~mask] = 0
    return picture


def clear_inks(points: np.ndarray, count: int) -> np.ndarray:
    """The inks for some pixels, with more of the clear ones instead of those that are murky."""
    for more in range(8):
        found = inks.choose_inks(points, count + more)
        found = found[~np.isin(found, MURKY)]
        if len(found) >= count:
            break
    return found[:count]


def chosen(sheet: Sheet, fixed) -> np.ndarray:
    """The inks of a sheet: some that are given, and as many others as there is room for, for what
    is far from those."""
    points = np.concatenate([look[mask] for look, mask in sheet.tiles])
    if not len(fixed):
        return clear_inks(points, inks.INKS)
    left = points[inks.distances(points, inks.GRID_LAB[fixed]).min(1) > 0.0012]
    # A picture in few colours may need fewer than there is room for.
    room = min(inks.INKS - len(fixed), len(np.unique(left.round(3), axis=0)) - 8)
    if room <= 0:
        return fixed
    return np.unique(np.concatenate((fixed, clear_inks(left, room))))


def shown(picture: np.ndarray, grid: np.ndarray, columns=16) -> np.ndarray:
    """What a grid of tiles looks like."""
    out = np.zeros((grid.shape[0] * TILE, grid.shape[1] * TILE, 4), np.uint8)
    for r, c in np.ndindex(*grid.shape):
        if grid[r, c] >= 0:
            y, x = divmod(grid[r, c], columns)
            out[r * TILE:(r + 1) * TILE, c * TILE:(c + 1) * TILE] = picture[y * TILE:(y + 1) * TILE, x * TILE:(x + 1) * TILE]
    return out
