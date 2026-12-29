"""The pictures of Emberfall with finer colours, for a Super Nintendo and a PC.

They are made from the same renders as the others, and stay tile for tile where those have
theirs, so the maps, the numbers in the game and the room in video memory are the same. Only
the colours are others: where a Mega Drive mixes two of them in dots, these have one between.

    python tools/emberfall_art/fine.py                 makes all of them from the renders there are
    python tools/emberfall_art/fine.py village heroes  makes these again, and what shares their palettes
"""

import concurrent.futures
import dataclasses
import pathlib
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "clay"))

import blends
import inks
import quantize
from core import GFX, NAMES, NUMBER, RGBA, ids
from finecast import MACHINES, SPRITES, Family, families
from finepaint import cut, looks
from pallor import LEFT_OUT
from thrift import FLIPS

NUMBERS = {tuple(rgba): number for number, rgba in reversed(list(enumerate(RGBA.tolist()))) if number}


def joined(tiles, shape):
    """The picture of this shape that has these tiles."""
    high, wide = shape[0] // 8, shape[1] // 8
    return tiles.reshape(high, wide, 8, 8, *tiles.shape[3:]).swapaxes(1, 2).reshape(*shape, *tiles.shape[3:])


def read(name):
    """A picture of the game as numbers of colours."""
    picture = np.array(Image.open(GFX / f"{name}.png").convert("RGBA"))
    different, at = np.unique(picture.reshape(-1, 4), axis=0, return_inverse=True)
    numbers = np.array([NUMBERS[tuple(rgba)] if rgba[3] else 0 for rgba in different.tolist()], NUMBER)
    return numbers[at].reshape(picture.shape[:2])


@dataclasses.dataclass
class Sheet:
    """A sheet as the game has it, in all its lights, and which of its tiles are the same."""

    name: str
    shape: tuple
    # For each tile its kind, and how it is flipped from the first of that.
    kind: np.ndarray
    flip: np.ndarray
    # The kinds in the numbers of colours that the game has: `(kind, light, 8, 8)`.
    kinds: np.ndarray


def sheet_of(name, lights):
    """The sheet `name` of a family with these lights."""
    pictures = [read(name)]
    for light, others in lights.items():
        pictures.append(read(others[name]) if name in others else table_of(light)[pictures[0]])
    now = np.stack([cut(each) for each in pictures], 1)
    known, kind, flip, kinds = {}, [], [], []
    for tile in now:
        ways = [tile[(slice(None), *way)] for way in FLIPS]
        words = [way.tobytes() for way in ways]
        way = words.index(min(words))
        if words[way] not in known:
            known[words[way]] = len(kinds)
            kinds.append(ways[way])
        kind.append(known[words[way]])
        flip.append(way)
    return Sheet(name, pictures[0].shape, np.array(kind), np.array(flip), np.array(kinds))


def soft(lab):
    """Tiles as they are seen from afar, where a dither is an even colour."""
    wide = np.pad(lab, ((0, 0), (1, 1), (1, 1), (0, 0)), mode="edge")
    return sum(wide[:, 1 + down : 9 + down, 1 + along : 9 + along] for down in (-1, 0, 1) for along in (-1, 0, 1)) / 9


# From how many looks on a tile of the game is what they have in common: a grain that is only in one
# of them would be seen again and again, like scales.
VARIED = 4
# A look does not count that is seen this many times less often than the most common one.
RARE = 8
# How much lightness the grain of a plain tile spans at most.
GRAIN = 0.06
# What is less off than this only has its colours rounded, and how much worse than the coarse one a
# sheet is before that is seen.
FLAT, SEEN = 0.012, 1.1
# How much more the dots of a small sheet count than those of a large one with the same palette: with
# 2 all sheets would count the same, and the large one be flat.
SMALL = 1.0


def common(book, now, different, often):
    """What looks on a tile have in common. A plain one keeps a grain as that of sand, but the bright
    edge that some of its places have would be a stroke in the middle of the others."""
    mean = book.mean(different, often)
    if (now == now[0, 0]).all() and np.ptp(book.lab(mean)[..., 0]) > GRAIN:
        return np.broadcast_to(book.mean(different.reshape(-1, 1, 1), np.repeat(often, now.size)), now.shape)
    return mean


def usual(book, now, looks, far):
    """The one of the looks on the tile `now` that is most like it, by how `far` each is, or what many
    of them have in common."""
    # Each place has numbers of its own for the same blends.
    seen = np.round(book.lab(looks), 3).reshape(len(looks), -1)
    _, first, often = np.unique(seen, axis=0, return_index=True, return_counts=True)
    # What is only seen in a few places, at the edge of something, is wrong in all others.
    kept = often * RARE >= often.max()
    first, often = first[kept], often[kept]
    if len(first) >= VARIED:
        return common(book, now, looks[first], often)
    return looks[first[np.argmin(far[first])]]


def chosen(book, sheet, places, tiles):
    """For each kind of tile the one of its looks that is most like the tile of the game, or what many of
    them have in common, and how often it is seen: `places` are the numbers of tiles, and `tiles` the
    blends in their places."""
    kind, now = sheet.kind[places], sheet.kinds[:, 0]
    # The first way back is also the one there, as each flip undoes itself.
    turned = np.stack([tile[FLIPS[way]] for tile, way in zip(tiles, sheet.flip[places])])
    own = now[kind]
    turned = np.where(own > 0, np.where(turned > 0, turned, own), 0)
    out, far = now.copy(), np.zeros(len(turned))
    aim = soft(book.lab(now))
    for at in range(0, len(turned), 4096):
        part = slice(at, at + 4096)
        far[part] = ((soft(book.lab(turned[part])) - aim[kind[part]]) ** 2).sum((1, 2, 3))
    order = np.argsort(kind, kind="stable")
    ends = np.searchsorted(kind[order], np.arange(len(now) + 1))
    for number, (one, end) in enumerate(zip(ends, ends[1:])):
        if one < end:
            own = order[one:end]
            look = usual(book, now[number], turned[own], far[own])
            out[number] = np.where(now[number] > 0, look, 0)
    return out, np.maximum(np.bincount(kind, minlength=len(now)), 1)


def table_of(light):
    """What each ink is in another light."""
    table = np.arange(len(NAMES), dtype=NUMBER)
    for number, name in enumerate(NAMES[1:], 1):
        other = f"{light}-{LEFT_OUT.get(name, name) if light == 'wan' else name}"
        if other in NAMES:
            table[number] = ids(other)[0]
    return table


def relit(book, sheet, tiles, at, light):
    """The kinds of tiles in their light number `at`. How the sheet of the game changes in it says
    what becomes of an ink, as fires shine on in tiles of which all else gets dark."""
    table = table_of(light)
    before, after = sheet.kinds[:, 0], sheet.kinds[:, at]
    out = book.lab(tiles, table)
    for number in np.flatnonzero((table[before] != after).any((1, 2))):
        solid = before[number] > 0
        pairs = np.unique(np.stack([before[number][solid], after[number][solid]]), axis=1)
        if len(np.unique(pairs[0])) == pairs.shape[1]:
            own = table.copy()
            own[pairs[0]] = pairs[1]
            out[number] = book.lab(tiles[number], own)
        else:
            # Something else is painted there.
            other = table[before[number]] != after[number]
            out[number][other] = book.lab(after[number][other])
    return out


def lit_sheet(sheet, lights):
    """The colours of the kinds of tiles of a sheet, `(kind, light, 8, 8, 3)`, and how often each is seen."""
    with blends.book() as book:
        tiles, seen = chosen(book, sheet, *looks(sheet.name, len(sheet.kind)))
        others = [relit(book, sheet, tiles, at, light) for at, light in enumerate(lights, 1)]
        return np.stack([book.lab(tiles), *others], 1), seen


def make_family(family):
    """Writes the sheets of a family in all lights, and says how they turned out."""
    sheets = [sheet_of(name, family.lights) for name in family.sheets]
    colors, seen = zip(*(lit_sheet(sheet, family.lights) for sheet in sheets))
    solid = np.concatenate([sheet.kinds[:, 0] > 0 for sheet in sheets])
    counts = [len(sheet.kinds) for sheet in sheets]
    # All but the first are small: `rivet` has one palette for a sheet of few colours.
    alone = np.concatenate([np.arange(counts[0]), *(np.full(count, counts[0] + at) for at, count in enumerate(counts[1:]))])
    seen = np.concatenate(seen)
    if family.palettes == 1:
        # Each sheet is a whole then. The dots of a small one count more, or it would get no colour.
        dots = np.array([each.sum() for each in np.split(solid, np.cumsum(counts)[:-1])])
        alone, seen = np.repeat(np.arange(len(sheets)), counts), np.repeat((dots.max() / dots) ** SMALL, counts)
    levels, numbers = quantized(np.concatenate(colors), solid, seen, alone, family.palettes)
    ends = np.cumsum(counts)[:-1]
    shown = np.vstack([np.zeros(3), quantize.to_lab(levels[:, 0])])
    flat = []
    for sheet, wanted, own in zip(sheets, colors, np.split(numbers, ends)):
        if is_flat(sheet, wanted[:, 0], shown[own]):
            flat.append(sheet.name)
        save(sheet, own, levels[:, 0], sheet.name)
        for at, others in enumerate(family.lights.values(), 1):
            if sheet.name in others:
                save(sheet, own, levels[:, at], others[sheet.name])
    lost = f", and detail is lost in {' '.join(flat)}" if flat else ""
    return f"{' '.join(family.sheets)}: {len(numbers)} tiles, {len(levels)} colours{lost}"


def off(sheet, wanted, shown):
    """How far kinds of tiles are from the colours wanted, seen from afar."""
    solid = sheet.kinds[:, 0] > 0
    return np.sqrt((soft(np.where(solid[..., None], shown - wanted, 0)) ** 2).sum(3)[solid].mean())


def is_flat(sheet, wanted, shown):
    """Whether a sheet has lost what the coarse one shows with its dithers: its palette then has too
    few colours for it, and it needs another one in `finecast.py`."""
    return off(sheet, wanted, shown) > max(FLAT, SEEN * off(sheet, wanted, blends.INKS_LAB[sheet.kinds[:, 0]]))


def quantized(colors, solid, seen, alone, count):
    """The levels of all colours in each light, and for each dot of each tile 1 and the number of its
    colour, or 0 where there is nothing. Tiles with the same number in `alone` have the same palette."""
    at = np.nonzero(solid)
    dots = colors.swapaxes(1, 2).swapaxes(2, 3)[at]
    of_all = np.zeros(alone.max() + 1)
    np.maximum.at(of_all, alone, seen)
    tiles = quantize.Tiles(dots, alone[at[0]], of_all, quantize.CROWDED if count == 1 else quantize.HUE)
    palettes = quantize.palettes_for(tiles, count)
    numbers = np.zeros(solid.shape, int)
    numbers[at] = quantize.painted(tiles, palettes) + 1
    return palettes.colors, numbers


def save(sheet, numbers, levels, name):
    """Writes a sheet whose kinds of tiles have these numbers of colours."""
    tiles = np.stack([numbers[kind][FLIPS[way]] for kind, way in zip(sheet.kind, sheet.flip)])
    picture = joined(tiles, sheet.shape)
    shown = np.vstack([[0, 0, 0, 0], np.hstack([quantize.shown(levels), np.full((len(levels), 1), 255)])]).astype(np.uint8)
    Image.fromarray(shown[picture], "RGBA").save(GFX / f"{name}.{MACHINES}.png", optimize=True)


def make_one(what):
    return make_family(what if isinstance(what, Family) else Family(what, palettes=1))


def save_all(names=()):
    """All of them, or those of the families that have one of these sheets."""
    wanted = [each for each in (*families(), *SPRITES)
              if not names or set(names) & set(each.sheets if isinstance(each, Family) else each)]
    with concurrent.futures.ProcessPoolExecutor(4) as pool:
        for report in pool.map(make_one, wanted):
            print(report, flush=True)


if __name__ == "__main__":
    save_all(sys.argv[1:])
