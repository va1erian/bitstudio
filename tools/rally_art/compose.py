"""Puts the renders together: the playfields, the car and its dust."""

import math
import pathlib

import numpy as np
from PIL import Image

import colors
import layout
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
# The blocks of the world are in rows of this many in their sheet. All sheets of a
# program have at most 16384 tiles (docs/language.md), and a block has 64 on each playfield.
BLOCKS_WIDE = 16
MOST_BLOCKS = 128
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


def blocks(layers: list[np.ndarray], ground: np.ndarray) -> tuple[np.ndarray, ...]:
    """Cuts the world into blocks as large as the texture of the ground, as many of
    them are the same: the number of each, and the different ones in rows of
    `BLOCKS_WIDE`, as a picture with the front below the back, and as surfaces."""
    known: dict[bytes, int] = {}
    parts, floors = [], []
    numbers = np.zeros((WORLD[1] // TEXTURE, WORLD[0] // TEXTURE), int)
    for (row, column), _ in np.ndenumerate(numbers):
        spot = _square(row, column, TEXTURE)
        floor = ground[_square(row, column, TEXTURE // TILE)]
        both = [layer[spot] for layer in layers]
        key = b"".join(each.tobytes() for each in (*both, floor))
        if key not in known:
            known[key] = len(parts)
            parts.append(both)
            floors.append(floor)
        numbers[row, column] = known[key]
    sheets = [_in_rows([part[layer] for part in parts]) for layer in (0, 1)]
    return numbers, np.vstack(sheets), _in_rows(floors)


def _square(row: int, column: int, side: int) -> tuple[slice, slice]:
    return np.s_[row * side:(row + 1) * side, column * side:(column + 1) * side]


def _in_rows(parts: list[np.ndarray]) -> np.ndarray:
    rows = -(-len(parts) // BLOCKS_WIDE)
    filled = parts + [np.zeros_like(parts[0])] * (rows * BLOCKS_WIDE - len(parts))
    return np.vstack([np.hstack(filled[i * BLOCKS_WIDE:(i + 1) * BLOCKS_WIDE])
                      for i in range(rows)])


def _parts(sheet: np.ndarray, count: int) -> list[np.ndarray]:
    """The blocks in a sheet, the other way round from `_in_rows`."""
    return [sheet[_square(i // BLOCKS_WIDE, i % BLOCKS_WIDE, TEXTURE)] for i in range(count)]


def write(renders_in: pathlib.Path, project: pathlib.Path) -> None:
    """Makes the pictures, the maps and the route of the game."""
    renders = Renders(renders_in)
    ground = np.array(surfaces())
    away = layout.from_middle()[TILE // 2::TILE, TILE // 2::TILE]
    if ((ground == SOLID) & (away <= ROAD)).any():
        raise SystemExit("something stands on the road")
    numbers, land, floors = blocks(World(renders).pictures(), ground)
    tiles, different = different_tiles(land), numbers.max() + 1
    print(f"{tiles} different tiles of scenery, at most {MOST_TILES}")
    print(f"{different} different blocks, at most {MOST_BLOCKS}")
    if tiles > MOST_TILES or different > MOST_BLOCKS:
        raise SystemExit("the scenery is too rich")
    pictures = {"land": land, "title": title.picture(renders), **sprites(renders)}
    for folder in ("gfx", "maps", "src"):
        (project / folder).mkdir(parents=True, exist_ok=True)
    for name, picture in pictures.items():
        Image.fromarray(picture).save(project / "gfx" / f"{name}.png", optimize=True)
    _write_map(project / "maps/world.map", numbers, "the block in each square of the world")
    _write_map(project / "maps/surface.map", floors,
               f"in each block {EARTH} road, {GRASS} grass, {SOLID} what stops a car")
    # Most of the world is grass.
    plain = np.bincount(numbers.ravel()).argmax()
    _write_track(project / "src/track.rv", land.shape[0] // 2 * land.shape[1] // TILE ** 2, plain,
                 [bool(top[..., 3].any()) for top in _parts(land[len(land) // 2:], different)])


def _write_map(path: pathlib.Path, numbers: np.ndarray, what: str) -> None:
    lines = [f"# Made by tools/rally_art: {what}.", f"map {numbers.shape[1]} {numbers.shape[0]}",
             *(" ".join(map(str, row)) for row in numbers)]
    path.write_text("\n".join(lines) + "\n", "utf-8", newline="\n")


def _write_track(path: pathlib.Path, tops: int, plain: int, high: list[bool]) -> None:
    points = layout.route()
    # Where a car on the road looks: a clockwise turn from the east, as on the screen.
    turns = [round(math.atan2(point[3], point[2]) * 128 / math.pi) % 256 for point in points]
    lines = ["// Made by tools/rally_art.", "",
             "// Where the tops begin in the sheet of the scenery, and a block that is only grass.",
             f"const TOPS: i16 = {tops};", f"const PLAIN: i16 = {plain};",
             "// Whether a block has any tops.", f"const HIGH_BLOCK: [bool; {len(high)}] = [",
             *("    " + ", ".join(str(each).lower() for each in high[i:i + 12]) + ","
               for i in range(0, len(high), 12)), "];", "",
             "// Pixels of the world along the road, in the direction of the drive from the start",
             "// line on, the way the road goes there over the ground, 16 long, and its heading.",
             f"const STOPS: u16 = {len(points)};"]
    columns = [[point[axis] for point in points] for axis in range(4)]
    for name, kind, numbers in (("STOP_X", "i16", columns[0]), ("STOP_Y", "i16", columns[1]),
                                ("AHEAD_X", "i16", columns[2]), ("AHEAD_Y", "i16", columns[3]),
                                ("HEADING", "u8", turns)):
        lines.append(f"const {name}: [{kind}; {len(points)}] = [")
        lines += ["    " + ", ".join(map(str, numbers[i:i + 12])) + "," for i in range(0, len(numbers), 12)]
        lines.append("];")
    path.write_text("\n".join(lines) + "\n", "utf-8", newline="\n")
