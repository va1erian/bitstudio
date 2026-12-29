"""Draws the pictures of `examples/lake`: a lake at three hours of a day, as large as the
screen and in as many colours as it takes.

Needs `pip install pillow numpy`.
"""

import pathlib
from dataclasses import dataclass

import numpy as np
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent / "examples/lake/gfx"
WIDTH, HEIGHT = 320, 224
# Drawn so many times as large, and then made smaller.
FINE = 3
# Where a picture with room for words below it begins, and how high it is.
CROP, LOW = 12, 184
# The height of the water, from the top of the picture.
SHORE = 0.62
OCTAVES = 6

Color = tuple[float, float, float]


@dataclass
class Hour:
    """What the light does with the scene."""

    # Colours of the sky by height.
    sky: list[tuple[float, Color]]
    # The sun or the moon: its place, size, colour, and the glow around it.
    sun: tuple[float, float]
    size: float
    disc: Color
    glow: Color
    # Clouds from dark to lit, and how much there is of them.
    clouds: tuple[Color, Color]
    cloudy: float
    # Three ridges, the far one first, and what light adds to them.
    ridges: tuple[Color, Color, Color]
    warmth: Color
    # What the water leaves of the sky, and what it adds.
    water: tuple[Color, Color]
    glitter: Color
    # Trees and grass in shadow, and what light adds.
    trees: tuple[Color, Color]
    grass: tuple[Color, Color]
    stars: float = 0


DAWN = Hour(
    sky=[
        (0, (24, 28, 78)),
        (0.2, (66, 52, 122)),
        (0.36, (168, 84, 132)),
        (0.48, (244, 140, 104)),
        (0.56, (255, 206, 132)),
    ],
    sun=(0.63, 0.5),
    size=0.045,
    disc=(255, 250, 215),
    glow=(90, 70, 20),
    clouds=((70, 50, 104), (255, 168, 128)),
    cloudy=1,
    ridges=((150, 96, 140), (92, 70, 124), (48, 48, 92)),
    warmth=(60, 28, 0),
    water=((0.55, 0.6, 0.78), (8, 14, 32)),
    glitter=(150, 110, 60),
    trees=((14, 24, 36), (80, 62, 50)),
    grass=((18, 26, 34), (26, 46, 34)),
)
NOON = Hour(
    sky=[(0, (36, 96, 190)), (0.3, (92, 160, 226)), (0.56, (206, 232, 244))],
    sun=(0.3, 0.1),
    size=0.05,
    disc=(255, 255, 240),
    glow=(110, 100, 60),
    clouds=((150, 170, 204), (255, 255, 255)),
    cloudy=1.2,
    ridges=((134, 160, 196), (92, 126, 150), (58, 98, 84)),
    warmth=(56, 50, 24),
    water=((0.5, 0.72, 0.8), (6, 30, 44)),
    glitter=(90, 90, 80),
    trees=((16, 46, 34), (104, 140, 50)),
    grass=((40, 84, 36), (110, 120, 40)),
)
NIGHT = Hour(
    sky=[(0, (4, 6, 26)), (0.3, (12, 22, 64)), (0.56, (40, 66, 118))],
    sun=(0.42, 0.2),
    size=0.055,
    disc=(236, 240, 255),
    glow=(56, 70, 104),
    clouds=((14, 20, 52), (104, 124, 176)),
    cloudy=0.7,
    ridges=((40, 56, 104), (24, 36, 76), (12, 20, 48)),
    warmth=(18, 26, 44),
    water=((0.6, 0.66, 0.8), (2, 5, 16)),
    glitter=(130, 150, 190),
    trees=((4, 8, 18), (26, 40, 62)),
    grass=((6, 12, 22), (16, 30, 40)),
    stars=1,
)


def noise(size, cells, seed):
    """Smooth noise of `size` with so many `cells`, both as width and height."""
    (w, h), (across, down) = size, cells
    field = np.random.default_rng(seed).random((down + 2, across + 2))
    x, y = np.linspace(0, across, w, endpoint=False), np.linspace(0, down, h, endpoint=False)
    left, top = x.astype(int), y.astype(int)
    fx, fy = (x - left)[None], (y - top)[:, None]
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    above = field[top][:, left] * (1 - fx) + field[top][:, left + 1] * fx
    below = field[top + 1][:, left] * (1 - fx) + field[top + 1][:, left + 1] * fx
    return above * (1 - fy) + below * fy


def rough(size, cells, seed, octaves=OCTAVES):
    """Noise with finer and finer noise on it, from 0 to 1."""
    layers = (
        noise(size, (cells[0] * 2**i, cells[1] * 2**i), seed + i) / 2**i for i in range(octaves)
    )
    return sum(layers) / sum(0.5**i for i in range(octaves))


def mix(image, color, share):
    share = np.clip(share, 0, 1)[..., None]
    return image * (1 - share) + np.asarray(color, float) * share


def lit(colors, light):
    """The first of two colours, with as much of the second as there is light."""
    return np.array(colors[0], float) + np.array(colors[1], float) * light[..., None]


class Scene:
    def __init__(self, hour):
        self.hour = hour
        self.size = self.w, self.h = WIDTH * FINE, HEIGHT * FINE
        self.y, self.x = np.mgrid[0 : self.h, 0 : self.w]
        self.u, self.v = self.x / self.w, self.y / self.h
        self.image = self.sky()

    def sky(self):
        heights = [height for height, _ in self.hour.sky]
        parts = [
            np.interp(self.v, heights, [color[part] for _, color in self.hour.sky])
            for part in range(3)
        ]
        return np.stack(parts, -1)

    def draw_stars(self):
        rng = np.random.default_rng(8)
        for _ in range(int(150 * self.hour.stars)):
            x, y = rng.integers(self.w), rng.integers(int(self.h * 0.45))
            self.image[y : y + 3, x : x + 3] += rng.random() * 190

    def draw_sun(self):
        x, y = self.hour.sun
        away = np.hypot((self.u - x) * self.w / self.h, self.v - y)
        self.image += np.exp(-away * 5)[..., None] * np.array(self.hour.glow)
        self.image = mix(self.image, self.hour.disc, (self.hour.size - away) * 150)

    def draw_clouds(self):
        cloud = rough(self.size, (5, 14), 3)
        there = np.clip((cloud - 0.5) * 5 * self.hour.cloudy, 0, 1)
        there *= np.clip(1.3 - self.v * 1.9, 0, 1) * 0.85
        light = np.clip((np.roll(cloud, -14, 0) - cloud) * 7 + 0.5, 0, 1)[..., None]
        dark, bright = (np.array(color) for color in self.hour.clouds)
        share = there[..., None]
        self.image = self.image * (1 - share) + (dark * (1 - light) + bright * light) * share

    def draw_ridges(self):
        shapes = [(0.55, 0.22, 11), (0.58, 0.2, 23), (0.6, 0.14, 37)]
        for number, (base, height, seed) in enumerate(shapes):
            line = rough((self.w, 1), (4 + number * 2, 1), seed, 7)[0]
            top = base - height * np.abs(line - 0.32) * 1.6
            rock = rough(self.size, (24, 30), seed + 5)
            light = np.clip(0.5 + (rock - np.roll(rock, 8, 1)) * 6, 0, 1)[..., None]
            color = np.array(self.hour.ridges[number]) * (0.75 + 0.5 * light)
            color = color + np.array(self.hour.warmth) * light * (1 - number * 0.25)
            there = (self.v > top[None]) & (self.v < SHORE)
            self.image = np.where(there[..., None], color, self.image)

    def draw_water(self):
        # What is above it, upside down, and moved about by waves.
        waves = (noise(self.size, (40, 160), 71) - 0.5) * 22 * (self.v - SHORE + 0.1) / 0.3
        row = np.clip((2 * SHORE * self.h - self.y).astype(int), 0, self.h - 1)
        column = np.clip(self.x + waves.astype(int), 0, self.w - 1)
        keeps, adds = (np.array(color) for color in self.hour.water)
        water = self.image[row, column] * keeps + adds
        glitter = rough(self.size, (30, 150), 55) > 0.62
        near = np.exp(-(((self.u - self.hour.sun[0]) / 0.1) ** 2))
        water += (glitter * near)[..., None] * np.array(self.hour.glitter)
        self.image = np.where((self.v >= SHORE)[..., None], water, self.image)

    def draw_shore(self):
        """The near shore, with trees at both ends."""
        u = self.u[0]
        ground = 0.93 - 0.05 * rough((self.w, 1), (5, 1), 91)[0]
        ground -= 0.12 * np.clip(1 - u * 3.2, 0, 1) + 0.1 * np.clip((u - 0.8) * 4, 0, 1)
        blades = rough(self.size, (80, 90), 97)
        there = self.v > ground[None]
        self.image = np.where(there[..., None], lit(self.hour.grass, blades), self.image)
        rng = np.random.default_rng(5)
        for _ in range(34):
            x = rng.random()
            x = x * 0.3 if rng.random() < 0.6 else 0.8 + x * 0.2
            foot = ground[min(int(x * self.w), self.w - 1)]
            self.draw_tree(x, foot, 0.12 + rng.random() * 0.26, rng.random() * 8, blades)

    def draw_tree(self, x, foot, height, haze, blades):
        down = (self.v - (foot - height)) / height
        half = 0.055 * np.clip(down, 0, 1) * (0.55 + 0.45 * (down * 9 % 1))
        half *= self.h / self.w * 2.1
        there = (np.abs(self.u - x) < half) & (down > 0) & (self.v < foot + 0.02)
        light = np.clip((self.u - x) / 0.03 + 0.4, 0, 1) * blades
        self.image = np.where(there[..., None], lit(self.hour.trees, light) + haze, self.image)

    def picture(self):
        fine = np.clip(self.image, 0, 255).reshape(HEIGHT, FINE, WIDTH, FINE, 3)
        return Image.fromarray(np.uint8(fine.mean((1, 3)) + 0.5))


def draw(hour):
    scene = Scene(hour)
    scene.draw_stars()
    scene.draw_sun()
    scene.draw_clouds()
    scene.draw_ridges()
    scene.draw_water()
    scene.draw_shore()
    return scene.picture()


def main():
    ROOT.mkdir(parents=True, exist_ok=True)
    low = (0, CROP, WIDTH, CROP + LOW)
    draw(DAWN).crop(low).save(ROOT / "dawn.png", optimize=True)
    draw(NOON).crop(low).save(ROOT / "noon.png", optimize=True)
    draw(NIGHT).save(ROOT / "night.png", optimize=True)


if __name__ == "__main__":
    main()
