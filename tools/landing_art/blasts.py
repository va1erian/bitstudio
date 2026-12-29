"""Fire, smoke and shots, which are worked out pixel by pixel: a ball of noise that is hot
inside, grows, tears open and goes out."""

import numpy as np

import inks
import paintings
from colors import HERO

FIRE = ("w", "y", "o", "r", "d", "m")
SMOKE = ("g2", "g1", "k")


def _noise(points: np.ndarray, seed: int) -> np.ndarray:
    """Smooth noise from -1 to 1 at places in space."""
    chance = np.random.default_rng(seed)
    grid = chance.uniform(-1, 1, (16, 16, 16))
    whole = np.floor(points).astype(int)
    part = points - whole
    part = part * part * (3 - 2 * part)
    total = np.zeros(points.shape[:-1])
    for corner in np.ndindex(2, 2, 2):
        share = np.prod(np.where(corner, part, 1 - part), -1)
        total += share * grid[tuple(((whole + corner) % 16).reshape(-1, 3).T)].reshape(share.shape)
    return total


def clouds(points: np.ndarray, seed: int, rough=3) -> np.ndarray:
    """Noise of several sizes."""
    return sum(_noise(points * 2 ** n + 7 * n, seed + n) / 2 ** n for n in range(rough)) / 1.4


def _colored(heat: np.ndarray, there: np.ndarray, inks_: tuple) -> np.ndarray:
    """1 is the first of the colours and 0 the last."""
    height, width = heat.shape
    dither = np.tile(inks.DITHER, (height // 4 + 1, width // 4 + 1))[:height, :width]
    place, colors = (1 - heat) * len(inks_) - 0.5, np.array([HERO[name] for name in inks_])
    step = np.clip(place + dither * 0.7, 0, len(inks_) - 1).round().astype(int)
    out = np.zeros((height, width, 4), np.uint8)
    out[..., :3] = inks.mixed(colors, place) if paintings.in_full() else colors[step]
    out[..., 3] = 255
    out[~there] = 0
    return out


def fireball(size: int, time: float, seed: int, smoky=1.0) -> np.ndarray:
    """A burst at a time from 0, when it is a white flash, to 1, when the last smoke goes."""
    middle = (size - 1) / 2
    y, x = np.mgrid[0:size, 0:size]
    x, y = (x - middle) / middle, (y - middle) / middle
    far = np.hypot(x, y)
    grown = 0.45 + 0.55 * min(1, time * 3) ** 0.6
    # The front of the ball, so that the noise swells on something round.
    front = np.sqrt(np.clip(grown ** 2 - far ** 2, 0, None))
    points = np.stack((x * 2.4, y * 2.4 + time * 1.6, front * 2.4 + time * 2.2), -1)
    swell = clouds(points, seed)
    edge = grown * (0.86 + 0.22 * swell)
    there = far < edge
    # Holes open from the inside once the fuel is burnt.
    there &= swell > -1.15 + 1.5 * max(0, time - 0.58) / 0.42
    light = 0.5 + 0.5 * (-0.5 * x - 0.7 * y + 0.5 * front) + 0.35 * swell
    heat = 1.15 - time * 1.55 + 0.75 * swell + 0.9 * (front - 0.55)
    fire = _colored(np.clip(heat, 0, 1), there, FIRE)
    smoke = _colored(np.clip(light, 0, 1), there, SMOKE)
    burnt = heat < 0.06 * smoky
    return np.where(burnt[..., None], smoke, fire)


BLAST_TIMES = (0.0, 0.14, 0.32, 0.50, 0.68, 0.85)
PUFF_TIMES = (0.0, 0.2, 0.38, 0.56, 0.74, 0.92)
FLAME_TIMES = (0.02, 0.16, 0.30, 0.44)
# How many frames of the game each picture shows on a console. The PC has one for each frame.
HELD = 4


def smooth(times) -> np.ndarray:
    """The times of the frames in between as well."""
    times = (*times, 2 * times[-1] - times[-2])
    return np.interp(np.arange((len(times) - 1) * HELD) / HELD, range(len(times)), times)


def blast(times=BLAST_TIMES) -> list[np.ndarray]:
    return [fireball(32, t, 3) for t in times]


def puff(times=PUFF_TIMES) -> list[np.ndarray]:
    return [fireball(16, t, 11) for t in times]


def flame(times=FLAME_TIMES) -> list[np.ndarray]:
    """What a flamethrower spits: it has no smoke until the end."""
    return [fireball(16, t, 23, 0.1) for t in times]


def _from(rows: list[str]) -> np.ndarray:
    """A picture of letters; a dot is see-through."""
    names = {"w": "w", "y": "y", "o": "o", "r": "r", "d": "d", "m": "m", "b": "b", "n": "n1",
             "g": "g3", "G": "g2", "h": "g1", "k": "k"}
    out = np.zeros((len(rows), len(rows[0]), 4), np.uint8)
    for y, row in enumerate(rows):
        for x, letter in enumerate(row):
            if letter != ".":
                out[y, x] = (*HERO[names[letter]], 255)
    return out


def spark() -> list[np.ndarray]:
    return [_from(rows) for rows in (
        ["........", "...yy...", "..ywwy..", ".ywwwwy.", ".ywwwwy.", "..ywwy..", "...yy...", "........"],
        ["........", "........", "...oo...", "..oyyo..", "..oyyo..", "...oo...", "........", "........"],
        ["........", "........", "...r....", "..ror...", "...r....", "........", "........", "........"],
        ["........", "........", "........", "...d....", "........", "........", "........", "........"])]


def ripple() -> list[np.ndarray]:
    """Water around somebody who swims."""
    return [_from(rows) for rows in (
        ["........................", ".....ww..........w......", "...wwbbbww..wwwbbbww....", ".wwbbggbbbwwbbbbggbbww..",
         "bb.ggGGgggbbgggGGgg..bb.", "....GG...ggg...GG.......", "........................", "........................"],
        ["........................", ".......w.........ww.....", "....wwbbbwww..wwbbbww...", "..wwbbggbbbbwwbbbggbbww.",
         ".bb..ggGGgggbbgggGGgg.bb", ".......GG...ggg...GG....", "........................", "........................"])]


def scrap() -> list[np.ndarray]:
    """A piece of metal that turns."""
    return [_from(rows) for rows in (
        ["........", "..kkk...", ".kggGk..", ".kgGGhk.", "..kGhhk.", "...kkk..", "........", "........"],
        ["........", "...kk...", "..kgGk..", "..kgGk..", "..kGhk..", "..kGhk..", "...kk...", "........"],
        ["........", "....kk..", "..kkgGk.", ".kgGGhk.", ".kGhhk..", "..kkk...", "........", "........"],
        ["........", "........", ".kkkkkk.", "kggGGGhk", "kGGhhhhk", ".kkkkkk.", "........", "........"])]


def _streak(size: int, degrees: float, length: float, thick: float, colors: tuple) -> np.ndarray:
    """A drop of light that flies `degrees` up, with its head in front."""
    middle = (size - 1) / 2
    y, x = np.mgrid[0:size, 0:size] - middle
    angle = np.radians(degrees)
    along = x * np.cos(angle) - y * np.sin(angle)
    across = np.abs(x * np.sin(angle) + y * np.cos(angle))
    back = np.clip((length / 2 - along) / length, 0, 1)
    wide = thick * (1 - back ** 2)
    there = (across <= wide) & (np.abs(along) <= length / 2)
    heat = np.clip(1 - 0.75 * back - 0.45 * across / thick, 0, 1)
    return _colored(heat, there, colors)


ANGLES = (0, 22.5, 45, 67.5, 90)


def tracer() -> list[np.ndarray]:
    return [_streak(16, angle, 14, 2.3, ("w", "w", "y", "o", "r")) for angle in ANGLES]


def dart() -> list[np.ndarray]:
    return [_streak(16, angle, 13, 3.0, ("w", "b", "b", "g3", "g2")) for angle in ANGLES]


def bolt() -> list[np.ndarray]:
    """A piece of a beam, which others go on from."""
    return [_streak(16, angle, 22, 3.6, ("w", "w", "b", "g3")) for angle in ANGLES]


def bullet() -> list[np.ndarray]:
    """What enemies shoot. It blinks, so that nobody overlooks it."""
    return [_from(rows) for rows in (
        ["..kkkk..", ".krrrrk.", "kroyyork", "kryywyrk", "kryywyrk", "kroyyork", ".krrrrk.", "..kkkk.."],
        ["..kkkk..", ".kyyyyk.", "kywwwwyk", "kywwwwyk", "kywwwwyk", "kywwwwyk", ".kyyyyk.", "..kkkk.."])]


def goo() -> list[np.ndarray]:
    """A drop of what the brood has for blood, in the hero's palette, where only fire is as bright."""
    return [_from(rows) for rows in (
        ["..dddd..", ".drrrdd.", "drorrrdd", "drrrrrdd", "drrrrddd", ".drrddd.", "..dddd..", "........"],
        ["........", "..ddd...", ".drrdd..", ".drrrdd.", "..drrdd.", "...ddd..", "........", "........"],
        ["........", "...dd...", "..drdd..", "..ddd...", "...d....", "........", "........", "........"])]


def grenade() -> list[np.ndarray]:
    return [_from(rows) for rows in (
        ["...ky...", "...kGk..", "..kkkk..", ".khGGhk.", ".kGggGk.", ".khGGhk.", "..khhk..", "...kk..."],
        ["........", "..kkkk..", ".khGGhk.", "ykGggGk.", ".kkGGhk.", "..khhkk.", "...kk...", "........"])]


def muzzle() -> list[np.ndarray]:
    """The fire of the gun in front of it, ahead and slanted."""
    made = []
    for degrees in (0, 45, 90):
        size = 16
        middle = (size - 1) / 2
        y, x = np.mgrid[0:size, 0:size] - middle
        angle = np.radians(degrees)
        along = (x * np.cos(angle) - y * np.sin(angle) + 7) / 14
        across = np.abs(x * np.sin(angle) + y * np.cos(angle)) / 7
        wide = np.interp(along, (0, 0.25, 0.45, 0.6, 1), (0.25, 0.85, 0.35, 0.5, 0))
        heat = np.clip(1.1 - along * 0.7 - across * 0.9, 0, 1)
        made.append(_colored(heat, (across < wide) & (along >= 0), ("w", "w", "y", "o", "r")))
    return made


# From which amount of red, green and blue on a dot is as white as a letter.
BRIGHT = 224
# The letters of the four cores.
LETTERS = {"R": ("ww.", "w.w", "ww.", "w.w", "w.w"), "S": (".ww", "w..", ".w.", "..w", "ww."),
           "F": ("www", "w..", "ww.", "w..", "w.."), "H": ("w.w", "w.w", "www", "w.w", "w.w")}


def cores() -> list[np.ndarray]:
    """What a weapon is made of: a medal that was painted, with its letter in its glass. The letters are drawn
    here, because each of their pixels counts."""
    made = []
    for letter, rows in LETTERS.items():
        dots = paintings.dots(f"core_{letter.lower()}")
        # A glint beside a letter would be read as a part of it.
        glass = dots[5:10, 5:11]
        glass[(glass[..., :3] >= BRIGHT).all(-1)] = (*HERO["g1"], 255)
        for y, row in enumerate(rows):
            for x, dot in enumerate(row):
                if dot == "w":
                    dots[5 + y, 5 + x * 2:7 + x * 2] = (*HERO["w"], 255)
        made.append(dots)
    return made


def slash() -> list[np.ndarray]:
    """The light that a knife leaves in the air: an arc from above to below that opens, and then only its tips are left."""
    y, x = np.mgrid[0:32, 0:32] - 15.5
    # The arm is the middle of the stroke, behind the picture.
    far, turn = np.hypot(x + 14, y * 1.25), np.degrees(np.arctan2(y, x + 14))
    made = []
    for begins, ends, thick in ((-72, 20, 8.0), (-58, 58, 6.0), (0, 64, 3.0)):
        along = np.clip((turn - begins) / (ends - begins), 0, 1)
        # Thickest a little before the end, where the blade is.
        wide = thick * np.sin(np.pi * along ** 1.6)
        off = 27 - far
        there = (off >= 0) & (off < wide) & (turn > begins) & (turn < ends)
        made.append(_colored(np.clip(0.35 + 0.65 * along - 0.5 * off / np.maximum(wide, 1), 0, 1), there, ("w", "w", "b", "g3")))
    return made


def special() -> list[np.ndarray]:
    """The grenade that clears the screen."""
    return [paintings.dots("special")]


RADII, WIDTHS = (14, 23, 30), (5, 4, 2)


def ring(radii=RADII, widths=WIDTHS) -> list[np.ndarray]:
    """A quarter of a wave that a large explosion sends out; the others are its mirrors."""
    made = []
    for radius, thick in zip(radii, widths):
        y, x = np.mgrid[0:32, 0:32]
        far = np.hypot(31.5 - x, 31.5 - y)
        off = np.abs(far - radius)
        made.append(_colored(np.clip(1 - off / thick, 0, 1), off < thick, ("w", "y", "o", "r")))
    return made


SHEETS = {"blast": blast, "puff": puff, "flame": flame, "spark": spark, "ripple": ripple, "scrap": scrap, "goo": goo,
          "shots": lambda: tracer() + dart() + bolt(), "bullet": bullet, "grenade": grenade, "muzzle": muzzle, "cores": cores, "ring": ring,
          "slash": slash, "special": special,
          "blast_smooth": lambda: blast(smooth(BLAST_TIMES)), "puff_smooth": lambda: puff(smooth(PUFF_TIMES)),
          "flame_smooth": lambda: flame(smooth(FLAME_TIMES)),
          "ring_smooth": lambda: ring(np.linspace(14, 31, 12), np.linspace(5, 1.5, 12))}
