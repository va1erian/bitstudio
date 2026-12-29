"""From renders to the colours of the game."""

import pathlib

import numpy as np
from PIL import Image

import blends
import inks
from colors import COLORS
from core import INDEX, NUMBER, blank, ids, shift
from looks import FINE, LOOKS, STEP
from space import SAMPLES

RENDERS = pathlib.Path(__file__).parents[2] / "target/emberfall_art"

# What each colour is in a shadow.
SHADES = {
    "g5": "g3", "g4": "g2", "g3": "g2", "g2": "g1", "g1": "g0", "p3": "p1", "p2": "p1", "p1": "t1",
    "z5": "z3", "z4": "z3", "z3": "z2", "z2": "z1", "z1": "z0", "i1": "z2", "j2": "j1",
    "c5": "c3", "c4": "c2", "c3": "c2", "c2": "c1", "c1": "c0",
}
DARKER = np.arange(len(INDEX) + 1)
for _light, _dark in SHADES.items():
    DARKER[INDEX[_light]] = INDEX[_dark]

# The light on white clay at which a material shows its next colour.
STEPS = (0.24, 0.38, 0.64)
# Where it shows nothing but its first and its last one, and how wide the dither is
# between two colours: 1 leaves no even areas, and 0 has hard edges. Monsters are
# larger, and have less of it.
DARK, BRIGHT = 0.08, 0.95
MIXED = 0.8
MIXED_LARGE = 0.45


def samples(name):
    """A render with all samples of a pixel along the last but one axis."""
    picture = np.asarray(Image.open(RENDERS / f"{name}.png").convert("RGBA"), float) / 255
    rows, columns = picture.shape[0] // SAMPLES, picture.shape[1] // SAMPLES
    split = picture.reshape(rows, SAMPLES, columns, SAMPLES, 4)
    return split.swapaxes(1, 2).reshape(rows, columns, SAMPLES ** 2, 4)


def materials(name):
    """The material that each pixel shows most of, or -1."""
    seen = samples(f"{name}-looks")
    number = np.round(seen[..., 0] * 255 / STEP).astype(int) * (seen[..., 3] > 0.5) - 1
    share = np.stack([(number == n).mean(-1) for n in range(len(LOOKS))], -1)
    best = np.where(share.sum(-1) >= 0.5, share.argmax(-1), -1)
    for look, enough in FINE.items():
        n = list(LOOKS).index(look)
        best[share[..., n] >= enough] = n
    return best, number


def light(name, best, number):
    """The light on what each pixel shows, where 1 is a white wall in the sun."""
    shown = samples(name)
    bright = (shown[..., :3] @ (0.2126, 0.7152, 0.0722)) ** 2.2
    own = number == best[..., None]
    return (bright * own).sum(-1) / np.maximum(own.sum(-1), 1)


def person(name, mixed=MIXED):
    """Somebody, drawn with the colours of `LOOKS`, and a line around them. Where the
    light turns, two colours mix in the pattern that the scenery has too."""
    return colored(*lit(name, mixed))


def lit(name, mixed=MIXED):
    """The material that each pixel shows, or -1, and which of its four colours."""
    best, number = materials(name)
    return best, levels(light(name, best, number), mixed)


# By how many pixels a head sinks while the feet are apart.
NOD = 1


def in_step(name, standing):
    """Somebody who takes a step, with the head of the picture in which they stand, dot for
    dot: another render has the light elsewhere, and then eyes and hair seem to twitch."""
    (best, level), (stands, stands_level) = lit(name), lit(standing)
    once = heads(standing, stands)
    # Of its own head only that is seen from which an arm has gone.
    best = np.where(heads(name, best) & (once | (stands < 0)), -1, best)
    kept = shift(once, 0, NOD)
    best = np.where(kept, shift(stands, 0, NOD), best)
    return colored(best, np.where(kept, shift(stands_level, 0, NOD), level))


def heads(name, best):
    """Where a head is seen, whose materials have green: see `rig.py`."""
    seen = samples(f"{name}-looks")
    return (seen[..., 1].sum(-1) >= seen[..., 3].sum(-1) / 2) & (best >= 0)


def colored(best, level):
    """Materials and lights in the colours of the game, with the line around them."""
    out = blank(best.shape[1], best.shape[0])
    for n, (_, ramp, _) in enumerate(LOOKS.values()):
        here = best == n
        out[here] = blends.ramp(ramp, level[here])
    return contoured(out, best)


def levels(value, mixed=MIXED):
    """Which of its four colours a material shows in a light, dithered where nothing is between
    two of them."""
    height, width = value.shape
    pattern = np.tile(inks.DITHER, (height // 4, width // 4))
    # A step lies halfway between two colours.
    exact = np.interp(value, (DARK, *STEPS, BRIGHT), (0, 0.5, 1.5, 2.5, 3))
    if blends.opened():
        return exact
    return np.clip(np.round(exact + pattern * mixed), 0, 3).astype(int)


def contoured(picture, best):
    """`picture` with a line around it, where there is room, in the dark colour of the
    material that it is beside; `best` has the materials."""
    lines = np.concatenate((ids(" ".join(line for *_, line in LOOKS.values())), [0]))[best]
    out = picture.copy()
    for down, along in ((1, 0), (0, 1), (0, -1), (-1, 0)):
        beside = shift(lines, along, down)
        out[(out == 0) & (beside > 0)] = beside[(out == 0) & (beside > 0)]
    return out


class Dots:
    """Every pixel of a painted area as the number of the dot of a render that it
    shows; 0 is nothing. So an area is put together once, and both the colours that
    it has in the game and the light that there was can be looked up."""

    def __init__(self, shades=None):
        """`shades` says what more colours are in a shadow, for those not in `SHADES`."""
        self._darker = DARKER.copy()
        for light, dark in (shades or {}).items():
            self._darker[INDEX[light]] = INDEX[dark]
        self._inks = [np.zeros(1, NUMBER)]
        self._lights = [np.zeros((1, 3))]
        self._count = 1

    def add(self, inks, lights):
        """Numbers the dots of a picture; those without ink are nothing."""
        numbers = np.arange(inks.size, dtype=np.int32).reshape(inks.shape) + self._count
        self._count += inks.size
        self._inks.append(inks.ravel())
        self._lights.append(lights.reshape(-1, 3))
        return np.where(inks > 0, numbers, 0)

    @staticmethod
    def darken(picture, where):
        """Shadow on what is painted. It does not get darker a second time."""
        lit = where & (picture > 0) & (picture < SHADED)
        picture[lit] += SHADED

    def inks(self, picture):
        """The colours of the game."""
        colors = np.concatenate(self._inks)[picture % SHADED]
        dark = picture >= SHADED
        colors[dark] = blends.changed(colors[dark], self._darker, DIM)
        return colors

    def lights(self, picture):
        """The light of the renders."""
        shown = np.concatenate(self._lights)[picture % SHADED]
        shown[picture >= SHADED] *= SHADE
        return shown


# Added to the numbers of dots in a shadow, and what part of the light those get.
SHADED = 1 << 24
SHADE = 0.42
# How much less there is to see in a shadow.
DIM = 0.5


def smaller(name):
    """The light of a render at the size of the game, and how much of each pixel the
    model covers."""
    seen = samples(name)
    cover = seen[..., 3]
    shown = (inks.to_linear(seen[..., :3] * 255) * cover[..., None]).sum(-2)
    return shown / np.maximum(cover.sum(-1), 1e-6)[..., None], cover.mean(-1)


def drawn(name, palettes, dither):
    """A render in the colours of some palettes, and its light."""
    shown, cover = smaller(name)
    names = sorted(set(" ".join(palettes).split()), key=list(COLORS).index)
    if blends.opened():
        blend = blends.opened().near(inks.to_lab(shown), names)
        return np.where(cover >= 0.5, blend, 0), shown
    wanted = inks.to_lab(inks.to_linear([COLORS[each] for each in names]))
    lab = inks.dithered(inks.to_lab(shown), dither)
    nearest = inks.distances(lab.reshape(-1, 3), wanted).argmin(1).reshape(cover.shape)
    out = np.where(cover >= 0.5, ids(names)[nearest], 0)
    return out, shown


def shadow(name):
    """The pixels beside a thing that it keeps the sun from."""
    ground = smaller(f"{name}-shadow")[0].mean(-1)
    return ground < 0.6 * np.percentile(ground, 90)
