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
import quarry  # noqa: E402
import stand  # noqa: E402
import wares  # noqa: E402
import studio  # noqa: E402
from places import GRAVEL, PLACES, Place  # noqa: E402
from solids import material  # noqa: E402
from space import (CAR_AT, CAR_SIDE, CELL, DUST_FRAMES, DUST_SIDE, HEADINGS, PAINTS, ROAD,  # noqa: E402
                   SAMPLES, SCALE, SIGNS, SQUASH, SUN, TEXTURE, THINGS)
from studio import aim, floor, lay_mesh, new_scene  # noqa: E402

# A higher sun for the shadows of the cars, which have little room in their pictures.
CAR_SUN = (SUN[0] / 3, SUN[1] / 3, SUN[2])
# Where the dust is in its picture.
DUST_AT = (DUST_SIDE // 2, 11)


# The same for the ball.
WARE_SIDE, WARE_AT = 16, (7, 11)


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


# What stands in the scenery: whose light it has, and how it is built.
BUILT = {**{name: ("meadow", build) for name, build in models.THINGS.items()},
         **{name: ("quarry", build) for name, build in quarry.THINGS.items()}}

# The road goes on straight after the edge of a piece, up to this far from its centre.
AHEAD = np.linspace(1.02, 1.7, 30)


def away_from(x, y, kind: str):
    """How far each point of a piece is from the middle of the nearest road."""
    away = np.full(x.shape, 99.0)
    for line in roads.lines(kind):
        line = np.array(line)
        ends = [end * k for end in (line[0], line[-1]) for k in AHEAD]
        for px, py in [*line, *ends]:
            away = np.minimum(away, np.hypot(x - px, y - py))
    return away


def mounds(x, y, leap: str):
    """How high, from 0 to 1, the two mounds of a leap are along this road of a crossing: see
    `FEATURES` in `roads.py`."""
    near, far, wide = roads.FEATURES["leap"]
    along, side = (np.abs(x), np.abs(y)) if leap == "we" else (np.abs(y) * SQUASH, np.abs(x))
    up = np.clip(1 - np.abs(along - (near + far) / 2) / ((far - near) / 2), 0, 1)
    return np.sin(up * math.pi / 2) ** 2 * (side < wide + 1)


def ground(place: Place, kind: str, leap: str = ""):
    """A piece of the ground, with enough around it for the light."""
    xs = np.linspace(-0.6, 0.6, 440) * CELL
    x, y = np.meshgrid(xs, xs / SQUASH)
    rough = waves(x, y, 5, 3, 9)
    fine = waves(x, y, 6, 8, 16)
    away = away_from(x, y, kind)
    edge = away - ROAD + 1.4 * rough
    grass = 1 / (1 + np.exp(-edge * 1.6))
    ruts = sum(np.exp(-((away - at) / 2.0) ** 2) for at in (5, 13.5, 21))
    height = grass * (2.0 + 0.7 * rough + 0.9 * fine) + (1 - grass) * (0.35 * fine - 0.8 * ruts)
    height += 1.3 * np.exp(-((edge - 1) / 2) ** 2)
    turf = np.array(place.turf)[None, None] * (1 + 0.20 * rough + 0.16 * fine)[..., None]
    if place.gravel:
        pebbles = waves(x, y, 9, 12, 20)
        beside = (1 / (1 + np.exp((edge - GRAVEL) * 1.6)))[..., None]
        turf = turf * (1 - beside) + np.array(place.gravel) * (1 + 0.35 * pebbles)[..., None] * beside
        height += 0.8 * pebbles * grass * beside[..., 0]
    earth = np.array(place.earth)[None, None] * (1 - 0.28 * ruts + 0.07 * fine)[..., None]
    if kind == "start":
        squares = (np.floor((x - roads.LINE_AT) / 4) + np.floor(y / 4)) % 2
        line = (np.abs(x - roads.LINE_AT) < roads.LINE_HALF)[..., None]
        earth = np.where(line, 0.04 + 0.8 * squares[..., None], earth)
    if leap:
        up = mounds(x, y, leap)
        height += 11 * up
        across = x if leap == "ns" else y
        # A white and red edge on top, for one to see it from afar.
        stripes = np.where(np.floor(across / 7)[..., None] % 2 == 0, (0.85, 0.83, 0.78), (0.55, 0.02, 0.02))
        earth = np.where((up > 0.72)[..., None], stripes, earth)
    color = turf * grass[..., None] + earth * (1 - grass[..., None])
    lay_mesh(x, -y, height, color)


def light(place: Place):
    """An empty scene in the light of a place."""
    scene = new_scene(SUN)
    scene.world.node_tree.nodes["Background"].inputs["Color"].default_value = (*place.sky, 1)
    lamp = bpy.data.objects["sun"].data
    lamp.color, lamp.energy = place.sun, place.bright
    return scene


def thing(build, size, at, out, name, turn=0.0, sun=SUN, place=PLACES["meadow"]):
    """Renders a model, and the shadow `sun` throws of it on a white ground."""
    scene = light(place)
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
        place, _, piece = name.partition("-")
        if piece:
            scene = light(PLACES[place])
            ground(PLACES[place], *piece.split("-"))
            shoot(scene, (CELL, CELL), (CELL // 2, CELL // 2), out / f"{name}.png", clear=False)
        elif name in THINGS:
            size, at, _ = THINGS[name]
            place, build = BUILT[name]
            thing(build, size, at, out, name, place=PLACES[place])
        elif name.startswith(PAINTS):
            paint = next(paint for paint in PAINTS if name.startswith(paint))
            # Headings go round as a clock does, from the east.
            turn = -360 / HEADINGS * int(name.removeprefix(paint))
            thing(lambda: models.car(paint), (CAR_SIDE, CAR_SIDE), CAR_AT, out, name, turn, CAR_SUN)
        elif name.startswith("ball"):
            thing(lambda: wares.ball(int(name[4:])), (WARE_SIDE,) * 2, WARE_AT, out, name, 0, CAR_SUN)
        elif name.startswith("roller"):
            turn = -360 / HEADINGS * int(name[6:])
            thing(wares.roller, (CAR_SIDE, CAR_SIDE), CAR_AT, out, name, turn, CAR_SUN)
        elif name.startswith("flat"):
            thing(lambda: wares.pancake(models.PAINTS[name[4:]]), (CAR_SIDE, CAR_SIDE), CAR_AT, out, name, 0, CAR_SUN)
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
