"""Renders the pieces of the rally. Blender runs this: see `make.py`.

Arguments after `--`: the folder for the renders, then the names of those to make.
"""

import math
import pathlib
import sys

import bpy
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "clay")]

import roads  # noqa: E402
import models  # noqa: E402
import stand  # noqa: E402
import studio  # noqa: E402
from solids import material  # noqa: E402
from space import (CAR_AT, CAR_SIDE, CELL, DUST_FRAMES, DUST_SIDE, GROUNDS, HEADINGS, PAINTS,  # noqa: E402
                   ROAD, SAMPLES, SCALE, SIGNS, SQUASH, SUN, TEXTURE, THINGS)
from studio import aim, floor, lay_mesh, new_scene  # noqa: E402

# A higher sun for the shadows of the cars, which have little room in their pictures.
CAR_SUN = (SUN[0] / 3, SUN[1] / 3, SUN[2])
# Where the dust is in its picture.
DUST_AT = (DUST_SIDE // 2, 11)


def shoot(scene, size, at, path, clear=True):
    """Renders with the camera of the rally: see `studio.shoot`."""
    studio.shoot(scene, size, at, path, SQUASH, SAMPLES, clear)


def waves(x, y, seed, low, high):
    """Noise from -1 to 1 that repeats with the texture of the ground."""
    chance = np.random.default_rng(seed)
    total = np.zeros_like(x)
    for _ in range(26):
        kx, ky = chance.integers(-high, high + 1, 2)
        if low <= math.hypot(kx, ky) <= high:
            phase = chance.uniform(0, math.tau)
            total += np.sin(math.tau * (kx * x / TEXTURE + ky * y * SQUASH / TEXTURE) + phase)
    return total / np.abs(total).max()


# The road goes on straight after the edge of a piece, up to this far from its centre.
AHEAD = np.linspace(1.02, 1.7, 30)


def ground(kind: str):
    """A piece of the ground, with enough around it for the light."""
    xs = np.linspace(-0.6, 0.6, 440) * CELL
    x, y = np.meshgrid(xs, xs / SQUASH)
    rough = waves(x, y, 5, 3, 9)
    fine = waves(x, y, 6, 8, 16)
    line = np.array([point for line in roads.lines(kind) for point in line]).reshape(-1, 2)
    away = np.full(x.shape, 99.0)
    if len(line):
        ends = [line[0] * k for k in AHEAD] + [line[-1] * k for k in AHEAD]
        for px, py in [*line, *ends]:
            away = np.minimum(away, np.hypot(x - px, y - py))
    edge = away - ROAD + 1.4 * rough
    grass = 1 / (1 + np.exp(-edge * 1.6))
    ruts = sum(np.exp(-((away - at) / 2.0) ** 2) for at in (5, 13.5, 21))
    height = grass * (2.0 + 0.7 * rough + 0.9 * fine) + (1 - grass) * (0.35 * fine - 0.8 * ruts)
    height += 1.3 * np.exp(-((edge - 1) / 2) ** 2)
    turf = np.array((0.095, 0.27, 0.035))[None, None] * (1 + 0.20 * rough + 0.16 * fine)[..., None]
    earth = np.array((0.52, 0.31, 0.13))[None, None] * (1 - 0.28 * ruts + 0.07 * fine)[..., None]
    if kind == "start":
        squares = (np.floor((x - roads.LINE_AT) / 4) + np.floor(y / 4)) % 2
        line = (np.abs(x - roads.LINE_AT) < roads.LINE_HALF)[..., None]
        earth = np.where(line, 0.04 + 0.8 * squares[..., None], earth)
    color = turf * grass[..., None] + earth * (1 - grass[..., None])
    lay_mesh(x, -y, height, color)


def thing(build, size, at, out, name, turn=0.0, sun=SUN):
    """Renders a model, and the shadow `sun` throws of it on a white ground."""
    scene = new_scene(SUN)
    build()
    parts = [part for part in scene.collection.objects if part.type == "MESH"]
    pivot = bpy.data.objects.new("pivot", None)
    scene.collection.objects.link(pivot)
    for part in parts:
        part.parent = pivot
    pivot.rotation_euler.z = math.radians(turn)
    pivot.scale = (SCALE,) * 3
    plane = floor((0.12, 0.25, 0.05))
    shoot(scene, size, at, out / f"{name}.png")
    plane.data.materials[0] = material("white", (0.5, 0.5, 0.5), 1.0)
    plane.visible_camera = True
    aim(sun)
    for part in parts:
        part.visible_camera = False
    shoot(scene, size, at, out / f"{name}-shadow.png", clear=False)


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    out, wanted = pathlib.Path(arguments[0]), arguments[1:]
    for name in wanted:
        if name in GROUNDS:
            scene = new_scene(SUN)
            ground(name)
            shoot(scene, (CELL, CELL), (CELL // 2, CELL // 2), out / f"{name}.png", clear=False)
        elif name in THINGS:
            size, at, _ = THINGS[name]
            thing(models.THINGS[name], size, at, out, name)
        elif name.startswith(PAINTS):
            paint = next(paint for paint in PAINTS if name.startswith(paint))
            # Headings go round as a clock does, from the east.
            turn = -360 / HEADINGS * int(name.removeprefix(paint))
            thing(lambda: models.car(paint), (CAR_SIDE, CAR_SIDE), CAR_AT, out, name, turn, CAR_SUN)
        elif name.startswith("dust"):
            age = int(name[4:]) / (DUST_FRAMES - 1)
            thing(lambda: models.dust(age), (DUST_SIDE, DUST_SIDE), DUST_AT, out, name)
        elif name.startswith("sign"):
            scene = new_scene(SUN)
            stand.sign(scene, name[4:], SIGNS[name[4:]], out / f"{name}.png")
        elif name == "title":
            stand.title(new_scene(SUN), out / "title.png")
        else:
            raise SystemExit(f"nothing is called {name}")


if __name__ == "__main__":
    main()
