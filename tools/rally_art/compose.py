"""Puts the renders together: the playfields, the car and its dust."""

import pathlib

import numpy as np
from PIL import Image

import alike
import grey
import inks as colors
import levels
import marks
import pieces
import roads
import signs
import tables
import title
import tracks
import wares
from pieces import MARGIN
from places import GRAVEL, PLACES
from space import (CAR_AT, CAR_DOWN, CAR_UP, CAR_WIDE, CELL, DUST_FRAMES, DUST_SIDE, HEADINGS,
                   PAINTS, ROAD, SAMPLES, SQUASH, TEXTURE, THINGS, TILE, WORLD)
from track import Track

# The car and its dust have the fourth palette.
SCENERY_PALETTES = 3
# Playfield cells reach 1024 tiles (`CELL_TILES` in
# `crates/rivet-assets/src/packer/layout.rs`); some stay free for a font and more.
MOST_TILES = 900
# The cells of the world are in rows of this many in their sheets, which have two halves and
# are at most 1024 pixels high (`MAX_SIDE` in `crates/rivet-assets/src/picture.rs`).
SHEET_WIDE = 32
MOST_CELLS = 64 * SHEET_WIDE
# How much of the light a white ground gets where a shadow is dark enough to draw.
SHADE = 0.55
SHADOW = (0, 0, 0)
# The built-in font always has two entries of a palette: white, and a dark blue that
# only it uses (`INK` and `SHADOW` in `crates/rivet-assets/src/font.rs`).
WHITE = (255, 255, 255)
# Chosen by hand, as one colour would do for both of these cars else.
BLUE, VIOLET = (52, 116, 206), (144, 52, 172)
SPRITE_INKS = colors.INKS - 1
DUST_INKS = 2

SOLID = roads.SURFACES.index("solid")
# How large the renders of the pieces of the ground are.
SIDE = CELL + 2 * MARGIN
# From the middle of the road, where nothing of it is left in the light of the grass.
ALL_GRASS = ROAD + 9
# Pixels by which a road can be off before one sees it.
SEEN = 0.4


def _alike_on_all_sides(picture: np.ndarray) -> np.ndarray:
    """Its first quarter, and that in a mirror three times."""
    quarter = picture[:SIDE // 2, :SIDE // 2]
    half = np.hstack([quarter, quarter[:, ::-1]])
    return np.vstack([half, half[::-1]])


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

    def ground(self, place: str, piece: str) -> tuple[np.ndarray, np.ndarray]:
        """The light of a piece of the ground, and the pattern to dither it with. Both are in a
        mirror where the piece is, as consoles can show a tile that way too."""
        kind, *leap = piece.split("-")
        name, *mirrored = pieces.drawn(kind)
        light, pattern = self._drawn(place, "-".join([name, *leap])), colors.pattern_of(SIDE, SIDE)
        if name in ("we", "ns", "start", "x"):
            pattern = _alike_on_all_sides(pattern)
        for axis, turned in ((1, mirrored[0]), (0, mirrored[1])):
            if turned:
                light, pattern = np.flip(light, axis), np.flip(pattern, axis)
        return light, pattern

    def _drawn(self, place: str, kind: str) -> np.ndarray:
        """What looks the same in several places is taken from one, or the noise of the renders
        would tell them apart."""
        light = self.over(f"{place}-{kind}")[0]
        if kind == "start":
            line = slice(SIDE // 2 + roads.LINE_AT - 8, SIDE // 2 + roads.LINE_AT + 8)
            straight = self._drawn(place, "we")
            straight[:, line] = light[:, line]
            return straight
        if kind.startswith("x"):
            return self._crossing(place, light)
        if kind in ("we", "ns"):
            return np.mean([light, light[::-1], light[:, ::-1], light[::-1, ::-1]], 0)
        if kind == "grass":
            return np.tile(light[:TEXTURE, :TEXTURE], (SIDE // TEXTURE,) * 2 + (1,))
        return light

    def _crossing(self, place: str, light: np.ndarray) -> np.ndarray:
        """A crossing as `light` has it, but beyond both of its roads as beside a straight one."""
        west_east, north_south = (self._drawn(place, kind) for kind in ("we", "ns"))
        away = np.abs(np.arange(SIDE) + 0.5 - SIDE / 2)
        # Where the verge of the one road ends, and the mounds on the other one.
        light = np.where((away > ROAD + roads.VERGE)[None, :, None], west_east, light)
        return np.where((away > roads.FEATURES["leap"][1])[:, None, None], north_south, light)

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

    def __init__(self, renders: Renders, track: Track):
        self.renders = renders
        width, height = WORLD
        edge = ROAD + GRAVEL + 4 if PLACES[track.place].gravel else ALL_GRASS
        away, owner = roads.nearest(track.ground)
        self.back, self.pattern = self._roads(track, away, owner, edge)
        grass = np.tile(renders.ground(track.place, "grass")[0][MARGIN:-MARGIN, MARGIN:-MARGIN],
                        (height // CELL, width // CELL, 1))
        # Whole tiles that have nothing of a road are those of the grass.
        least = away.reshape(height // TILE, TILE, width // TILE, TILE).min((1, 3))
        plain = np.kron(least > edge, np.ones((TILE, TILE), bool))
        self.back = np.where(plain[..., None], grass, self.back)
        self.pattern = np.where(plain, colors.pattern_of(height, width), self.pattern)
        self.front = np.zeros((height, width, 3))
        self.covered = np.zeros((height, width), bool)
        places = sorted(track.things, key=lambda place: place[1][1])
        for name, at in places:
            self._shade(name, at)
        for name, at in places:
            self._stand(name, at)

    def _roads(self, track: Track, away: np.ndarray, owner: np.ndarray, edge: float) -> tuple:
        """The light of the ground, and its pattern. A pixel is from its own piece, but where the
        road beside it bends in the next one, or would without it, it is from there."""
        rows, columns = np.indices(away.shape)
        own = rows // CELL * 8 + columns // CELL
        drawn = roads.as_drawn(track.ground)
        wrong = (np.minimum(away, drawn) < edge) & (np.abs(drawn - away) > SEEN)
        owner = np.where(wrong, owner, own)
        light, pattern = np.zeros((*away.shape, 3)), np.zeros(away.shape)
        for number in np.unique(owner):
            row, column = divmod(int(number), 8)
            there = owner == number
            down, across = (((each[there] - at * CELL + CELL) % WORLD[0] - CELL + MARGIN)
                            for each, at in ((rows, row), (columns, column)))
            looks = self.renders.ground(track.place, track.piece((column, row)))
            light[there], pattern[there] = (each[down, across] for each in looks)
        return light, pattern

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
        shown = [colors.dithered(colors.to_lab(self.back), 0.055, self.pattern),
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


def surfaces(track: Track) -> np.ndarray:
    """For each tile of a track, what a car drives on there."""
    ground = roads.surfaces(track.ground, track.features, track.gravel)
    taken = np.array([[_taken(track, column * TILE + TILE / 2, row * TILE + TILE / 2)
                       for column in range(WORLD[0] // TILE)] for row in range(WORLD[1] // TILE)])
    if (taken & (ground == roads.SURFACES.index("road"))).any():
        raise SystemExit(f"something stands on the road of {track.map}")
    return np.where(taken, SOLID, ground)


def _taken(track: Track, x: float, y: float) -> bool:
    for name, (at_x, at_y) in track.things:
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
    fixed = [np.flatnonzero((colors.GRID == each).all(1)) for each in (SHADOW, WHITE, BLUE, VIOLET, *marks.INKS)]
    inks = np.concatenate((colors.choose_inks(points, SPRITE_INKS - DUST_INKS - len(fixed)),
                           colors.choose_inks(dusty, DUST_INKS), *fixed))
    inks = np.unique(inks)
    # These have to do with the colours that there are.
    moving = {name: [_with_shadow(renders, f"{name}{each}") for each in range(count)]
              for name, count in (("ball", wares.BALLS), ("roller", wares.ROLLERS))}
    # The ball has the colour of clay, as the roads do.
    moving["ball"] = [(lab, there, shadow | (signs.around(there) & ~there)) for lab, there, shadow in moving["ball"]]
    moving["flat"] = [_with_shadow(renders, f"flat{paint}") for paint in PAINTS]
    made = {**cars, "dust": puffs, **moving, **signs.pictures(renders)}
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
    different ones with their tops below all of the ground, and the surface of each."""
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
    return numbers[keys], np.vstack(sheets), kinds[order]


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
    """Makes the pictures, the maps and the roads of the game."""
    renders = Renders(renders_in)
    _save({"title": title.picture(renders)}, project)
    write_sprites(renders, project)
    write_tracks(project, renders, {each.map for each in tracks.ALL if each.place})


def write_sprites(renders: Renders, project: pathlib.Path) -> None:
    """Makes the cars, their dust and the large signs."""
    _save(sprites(renders), project)


def _save(pictures: dict[str, np.ndarray], project: pathlib.Path) -> None:
    for name, picture in pictures.items():
        Image.fromarray(picture).save(project / "gfx" / f"{name}.png", optimize=True)


def write_tracks(project: pathlib.Path, renders: Renders, anew: set[str]) -> None:
    """Writes the worlds of all tracks, the tables of their roads, and small pictures. Only the
    tracks in `anew` need renders: the scenery of the others is taken from the game."""
    _save({**marks.pictures(), **wares.pictures()}, project)
    made = []
    for track in tracks.ALL:
        ground = surfaces(track)
        if not track.place:
            layers = grey.pictures(track, ground)
        elif track.map in anew:
            layers = alike.merge(World(renders, track).pictures(), MOST_TILES)
        else:
            layers = playfields(project, track)
        made.append(write_world(project, track, layers, ground))
    tables.write(project / "src", made)


def write_world(project: pathlib.Path, track: Track, layers: list[np.ndarray],
                ground: np.ndarray) -> tables.Road:
    """Writes the two sheets of the scenery and the map of their cells."""
    numbers, sheet, kinds = cells(layers, ground)
    tiles = different_tiles(sheet)
    print(f"{track.map}: {tiles} different tiles of scenery, at most {MOST_TILES}")
    print(f"{track.map}: {len(kinds)} different cells, at most {MOST_CELLS}")
    if tiles > MOST_TILES or len(kinds) > MOST_CELLS:
        raise SystemExit("the scenery is too rich")
    Image.fromarray(sheet).save(project / f"gfx/{track.sheet}.png", optimize=True)
    levels.write(project / f"maps/{track.map}.map",
                 ["Made by tools/rally_art: the cell of the sheet in each tile of the world.",
                  f"tiles gfx/{track.sheet}.png"], numbers)
    return tables.Road(track, kinds, sheet.size // 2 // 4 // TILE ** 2, plain_grass(numbers))


def playfields(project: pathlib.Path, track: Track) -> list[np.ndarray]:
    """Both playfields of a track, put together again from what the game has."""
    sheet = np.asarray(Image.open(project / f"gfx/{track.sheet}.png").convert("RGBA"))
    numbers = levels.cells(project / f"maps/{track.map}.map")
    halves = np.split(sheet, 2)
    return [np.vstack([np.hstack([half[_square(*divmod(cell, SHEET_WIDE))] for cell in row])
                       for row in numbers]) for half in halves]
