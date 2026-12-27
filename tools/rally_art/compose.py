"""Puts the renders together: the playfields, the car and its dust."""

import math
import pathlib

import numpy as np
from PIL import Image

import inks as colors
import layout
import levels
import signs
import title
from space import (CAR_AT, CAR_DOWN, CAR_UP, CAR_WIDE, CELL, DUST_FRAMES, DUST_SIDE, HEADINGS,
                   PAINTS, ROAD, SAMPLES, SQUASH, TEXTURE, THINGS, WORLD)

TILE = 8
# The car and its dust have the fourth palette.
SCENERY_PALETTES = 3
# Playfield cells reach 1024 tiles (`CELL_TILES` in
# `crates/rivet-assets/src/packer/layout.rs`); some stay free for a font and more.
MOST_TILES = 900
# The cells of the world are in rows of this many in their sheets. The numbers in a map
# end at 1023 (docs/language.md).
SHEET_WIDE = 32
MOST_CELLS = 1024
# How much of the light a white ground gets where a shadow is dark enough to draw.
SHADE = 0.55
SHADOW = (0, 0, 0)
# The built-in font always has two entries of a palette: white, and a dark blue that
# only it uses (`INK` and `SHADOW` in `crates/rivet-assets/src/font.rs`).
WHITE = (255, 255, 255)
SPRITE_INKS = colors.INKS - 1
DUST_INKS = 2

EARTH, GRASS, SOLID = 0, 1, 2
# From the middle of the road, where nothing of it is left in the light of the grass.
ALL_GRASS = ROAD + 9


def split(name: str) -> float:
    """The row of a thing, from where it stands, above which it hides the car.

    A car behind it is wholly above this row, and one before it wholly below."""
    return CAR_DOWN - THINGS[name][2][1] * SQUASH


class Renders:
    """The renders in a folder, at the size of the game."""

    def __init__(self, folder: pathlib.Path):
        self.folder = folder

    def over(self, name: str) -> tuple[np.ndarray, np.ndarray]:
        """Light times cover, and cover, per pixel."""
        picture = np.asarray(Image.open(self.folder / f"{name}.png").convert("RGBA"), float)
        cover = picture[..., 3:] / 255
        both = np.dstack((colors.to_linear(picture[..., :3]) * cover, cover))
        rows, columns = both.shape[0] // SAMPLES, both.shape[1] // SAMPLES
        both = both.reshape(rows, SAMPLES, columns, SAMPLES, 4).mean((1, 3))
        return both[..., :3], both[..., 3]

    def ground(self, name: str) -> np.ndarray:
        """The light of a piece of the ground. What looks the same in several places
        is taken from one, or the noise of the renders would tell them apart."""
        light = self.over(name)[0]
        if name == "start":
            line = slice(CELL // 2 + layout.LINE_AT - 8, CELL // 2 + layout.LINE_AT + 8)
            straight = self.ground("we")
            straight[:, line] = light[:, line]
            return straight
        if name in ("grass", "we"):
            light = np.tile(light[:, :TEXTURE], (1, CELL // TEXTURE, 1))
        if name in ("grass", "ns"):
            light = np.tile(light[:TEXTURE], (CELL // TEXTURE, 1, 1))
        return light

    def thing(self, name: str) -> tuple[np.ndarray, np.ndarray]:
        """The light of a model without what is behind it, and where the model is."""
        light, cover = self.over(name)
        return light / np.maximum(cover, 1e-6)[..., None], cover >= 0.5

    def shadow(self, name: str) -> np.ndarray:
        """What part of the light the ground keeps next to a model."""
        light = self.over(f"{name}-shadow")[0]
        return np.clip(light / np.percentile(light, 90, axis=(0, 1)), 0, 1)


class World:
    """Both playfields, as light. Things that cross an edge go on at the other one."""

    def __init__(self, renders: Renders):
        self.renders = renders
        width, height = WORLD
        pieces = {kind: renders.ground(kind) for row in layout.GROUND for kind in row}
        self.back = np.vstack([np.hstack([pieces[kind] for kind in row]) for row in layout.GROUND])
        grass = np.tile(pieces["grass"], (height // CELL, width // CELL, 1))
        self.back = np.where((layout.from_middle() > ALL_GRASS)[..., None], grass, self.back)
        self.front = np.zeros((height, width, 3))
        self.covered = np.zeros((height, width), bool)
        places = sorted(layout.PLACES, key=lambda place: place[1][1])
        for name, at in places:
            self._shade(name, at)
        for name, at in places:
            self._stand(name, at)

    def _spots(self, name, at):
        (width, height), (left, above), _ = THINGS[name]
        rows = (np.arange(height) + at[1] - above) % WORLD[1]
        columns = (np.arange(width) + at[0] - left) % WORLD[0]
        return np.ix_(rows, columns)

    def _shade(self, name, at):
        spots = self._spots(name, at)
        shadow = self.renders.shadow(name)
        # The noise of the render would make tiles of even ground differ.
        self.back[spots] *= np.where(shadow > 0.93, 1, shadow)

    def _stand(self, name, at):
        spots = self._spots(name, at)
        light, there = self.renders.thing(name)
        # What is above the ground a thing takes hides those who drive behind it.
        _, (_, above), _ = THINGS[name]
        top = there & (np.arange(len(there)) < above + split(name))[:, None]
        base = there & ~top
        self.back[spots] = np.where(base[..., None], light, self.back[spots])
        self.front[spots] = np.where(top[..., None], light, self.front[spots])
        self.covered[spots] |= top

    def pictures(self) -> list[np.ndarray]:
        """Both playfields in the colours of the consoles, as RGBA."""
        shown = [colors.dithered(colors.to_lab(self.back), 0.055),
                 colors.dithered(colors.to_lab(self.front), 0.055)]
        masks = [np.ones_like(self.covered), self.covered]
        spots, tiles = [], []
        for layer in (0, 1):
            for y in range(0, WORLD[1], TILE):
                for x in range(0, WORLD[0], TILE):
                    spot = (slice(y, y + TILE), slice(x, x + TILE))
                    if masks[layer][spot].any():
                        spots.append((layer, spot))
                        tiles.append(shown[layer][spot][masks[layer][spot]])
        inks, owners = colors.share_palettes(tiles, SCENERY_PALETTES)
        made = [np.zeros((*self.covered.shape, 4), np.uint8) for _ in shown]
        for (layer, spot), owner in zip(spots, owners):
            mask = masks[layer][spot]
            made[layer][spot][..., :3] = colors.paint(shown[layer][spot], inks[owner])
            made[layer][spot][..., 3] = mask * 255
            made[layer][spot][~mask] = 0
        return made


def different_tiles(picture: np.ndarray) -> int:
    """How many tiles video memory needs, where a mirrored one is no other."""
    seen = set()
    for y in range(0, picture.shape[0], TILE):
        for x in range(0, picture.shape[1], TILE):
            tile = picture[y:y + TILE, x:x + TILE]
            looks = (tile, tile[::-1], tile[:, ::-1], tile[::-1, ::-1])
            seen.add(min(look.tobytes() for look in looks))
    return len(seen)


def surfaces() -> list[list[int]]:
    """For each tile of the world, what a car drives on there."""
    away = layout.from_middle()[TILE // 2::TILE, TILE // 2::TILE]
    made = []
    for row in range(WORLD[1] // TILE):
        line = []
        for column in range(WORLD[0] // TILE):
            x, y = column * TILE + TILE / 2, row * TILE + TILE / 2
            line.append(SOLID if _taken(x, y) else EARTH if away[row, column] <= ROAD else GRASS)
        made.append(line)
    return made


def _taken(x: float, y: float) -> bool:
    for name, (at_x, at_y) in layout.PLACES:
        wide, deep = THINGS[name][2]
        dx = (x - at_x + WORLD[0] / 2) % WORLD[0] - WORLD[0] / 2
        dy = (y - at_y + WORLD[1] / 2) % WORLD[1] - WORLD[1] / 2
        north = split(name) - CAR_DOWN
        south = max(deep * SQUASH, split(name) + CAR_UP)
        # The middle of a tile is up to half a tile from where the car is.
        beside = abs(dx) >= wide + CAR_WIDE / 2 + TILE / 2
        if not beside and north - TILE / 2 < dy < south + TILE / 2:
            return True
    return False


def sprites(renders: Renders) -> dict[str, np.ndarray]:
    """Each car in all headings, and the dust as it thins, in one palette."""
    cars = {paint: [_with_shadow(renders, f"{paint}{i}") for i in range(HEADINGS)]
            for paint in PAINTS}
    puffs = [_torn(renders, i) for i in range(DUST_FRAMES)]
    for paint, pictures in cars.items():
        for i, (_, there, shadow) in enumerate(pictures):
            _check_room(f"{paint}{i}", there, shadow)
    points = np.concatenate([lab[there] for car in cars.values() for lab, there, _ in car])
    dusty = np.concatenate([lab[there] for lab, there, _ in puffs])
    fixed = [np.flatnonzero((colors.GRID == each).all(1)) for each in (SHADOW, WHITE)]
    inks = np.concatenate((colors.choose_inks(points, SPRITE_INKS - DUST_INKS - len(fixed)),
                           colors.choose_inks(dusty, DUST_INKS), *fixed))
    inks = np.unique(inks)
    made = {**cars, "dust": puffs, **signs.pictures(renders)}
    return {name: np.hstack([_inked(*each, inks) for each in pictures])
            for name, pictures in made.items()}


def _check_room(name, there, shadow):
    """Stops if a car or its shadow does not fit in its picture."""
    beyond = there.copy()
    beyond[CAR_AT[1] - CAR_UP:CAR_AT[1] + CAR_DOWN,
           CAR_AT[0] - CAR_WIDE:CAR_AT[0] + CAR_WIDE] = False
    if beyond.any():
        raise SystemExit(f"{name} reaches further than `space.py` says")
    if shadow[:, -1].any() or shadow[-1].any():
        raise SystemExit(f"the shadow of {name} is cut off")


def _with_shadow(renders, name):
    light, there = renders.thing(name)
    dark = renders.shadow(name).mean(-1) < SHADE
    # Sprites cannot dim what is behind them, so every other pixel is black.
    even = np.indices(dark.shape).sum(0) % 2 == 0
    return colors.dithered(colors.to_lab(light), 0.03), there, dark & even & ~there


def _torn(renders, frame):
    light, there = renders.thing(f"dust{frame}")
    pattern = np.tile(colors.DITHER + 0.5, (DUST_SIDE // 4, DUST_SIDE // 4))
    there &= pattern > (0, 0.2, 0.45, 0.7)[frame]
    return colors.dithered(colors.to_lab(light), 0.03), there, np.zeros_like(there)


def _inked(lab, there, shadow, inks):
    picture = np.zeros((*there.shape, 4), np.uint8)
    picture[..., :3] = colors.paint(lab, inks)
    picture[shadow, :3] = SHADOW
    picture[..., 3] = (there | shadow) * 255
    picture[~(there | shadow)] = 0
    return picture


def cells(layers: list[np.ndarray], ground: np.ndarray) -> tuple[np.ndarray, ...]:
    """The different cells of the world, which differ in what is on either playfield or in
    what a car drives on there: the number of each cell of the world, a picture of the
    different ones with their tops below all of the ground, and how many are of earth, of
    grass and solid. Their numbers are in this order, so that one tells the surface too."""
    known: dict[tuple, int] = {}
    keys = np.zeros(ground.shape, int)
    looks = []
    for (row, column), surface in np.ndenumerate(ground):
        both = [layer[_square(row, column)] for layer in layers]
        key = (surface, *(each.tobytes() for each in both))
        if key not in known:
            known[key] = len(known)
            looks.append(both)
        keys[row, column] = known[key]
    kinds = np.array([key[0] for key in known])
    order = np.argsort(kinds, kind="stable")
    numbers = np.empty_like(order)
    numbers[order] = np.arange(len(order))
    sheets = [_in_rows([looks[i][layer] for i in order]) for layer in (0, 1)]
    return numbers[keys], np.vstack(sheets), np.bincount(kinds, minlength=SOLID + 1)


def _square(row: int, column: int) -> tuple[slice, slice]:
    return np.s_[row * TILE:(row + 1) * TILE, column * TILE:(column + 1) * TILE]


def _in_rows(parts: list[np.ndarray]) -> np.ndarray:
    rows = -(-len(parts) // SHEET_WIDE)
    filled = parts + [np.zeros_like(parts[0])] * (rows * SHEET_WIDE - len(parts))
    return np.vstack([np.hstack(filled[i * SHEET_WIDE:(i + 1) * SHEET_WIDE])
                      for i in range(rows)])


def plain_grass(numbers: np.ndarray) -> tuple[int, int]:
    """The column and the row of a square of the world that is only grass: the one there
    are most of, as large as the texture of the ground."""
    side = TEXTURE // TILE
    squares = {(column, row): numbers[row:row + side, column:column + side].tobytes()
               for row in range(0, len(numbers), side) for column in range(0, len(numbers[0]), side)}
    looks = list(squares.values())
    return max(squares, key=lambda at: looks.count(squares[at]))


def write(renders_in: pathlib.Path, project: pathlib.Path) -> None:
    """Makes the pictures, the maps and the route of the game."""
    renders = Renders(renders_in)
    ground = np.array(surfaces())
    away = layout.from_middle()[TILE // 2::TILE, TILE // 2::TILE]
    if ((ground == SOLID) & (away <= ROAD)).any():
        raise SystemExit("something stands on the road")
    pictures = {"title": title.picture(renders), **sprites(renders)}
    for folder in ("gfx", "maps", "src"):
        (project / folder).mkdir(parents=True, exist_ok=True)
    write_world(World(renders).pictures(), ground, project)
    for name, picture in pictures.items():
        Image.fromarray(picture).save(project / "gfx" / f"{name}.png", optimize=True)


def write_world(layers: list[np.ndarray], ground: np.ndarray, project: pathlib.Path) -> None:
    """Writes the two sheets of the scenery, the map of their cells, and the route."""
    numbers, sheet, counts = cells(layers, ground)
    tiles = different_tiles(sheet)
    print(f"{tiles} different tiles of scenery, at most {MOST_TILES}")
    print(f"{counts.sum()} different cells, at most {MOST_CELLS}")
    if tiles > MOST_TILES or counts.sum() > MOST_CELLS:
        raise SystemExit("the scenery is too rich")
    Image.fromarray(sheet).save(project / "gfx/land.png", optimize=True)
    levels.write(project / "maps/world.map",
                 ["Made by tools/rally_art: the cell of the sheet in each tile of the world.",
                  "tiles gfx/land.png"], numbers)
    _write_track(project / "src/track.rv", sheet.size // 2 // 4 // TILE ** 2, counts, plain_grass(numbers))


def _write_track(path: pathlib.Path, tops: int, counts: np.ndarray,
                 plain: tuple[int, int]) -> None:
    points = layout.route()
    # Where a car on the road looks: a clockwise turn from the east, as on the screen.
    turns = [round(math.atan2(point[3], point[2]) * 128 / math.pi) % 256 for point in points]
    lines = ["// Made by tools/rally_art.", "",
             "// Where the tops begin in the sheet of the scenery.",
             f"let TOPS: i16 = {tops};", "",
             "// The cells of the world are numbered by what a car drives on there: earth, from",
             "// here on grass, and from here on what stops it.",
             f"let GRASS_FROM: i16 = {counts[EARTH]};",
             f"let SOLID_FROM: i16 = {counts[EARTH] + counts[GRASS]};", "",
             "// The first tile of 8 by 8 in the world that are only grass.",
             f"let PLAIN_X: i16 = {plain[0]};", f"let PLAIN_Y: i16 = {plain[1]};", "",
             "// Pixels of the world along the road, in the direction of the drive from the start",
             "// line on, the way the road goes there over the ground, 16 long, and its heading.",
             f"let STOPS: u16 = {len(points)};"]
    columns = [[point[axis] for point in points] for axis in range(4)]
    for name, kind, numbers in (("STOP_X", "i16", columns[0]), ("STOP_Y", "i16", columns[1]),
                                ("AHEAD_X", "i16", columns[2]), ("AHEAD_Y", "i16", columns[3]),
                                ("HEADING", "u8", turns)):
        lines.append(f"let {name}: [{kind}; {len(points)}] = [")
        lines += ["    " + ", ".join(map(str, numbers[i:i + 12])) + "," for i in range(0, len(numbers), 12)]
        lines.append("];")
    path.write_text("\n".join(lines) + "\n", "utf-8", newline="\n")
