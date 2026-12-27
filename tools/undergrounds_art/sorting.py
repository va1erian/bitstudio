"""How much of each figure is drawn in the wrong order, by a machine that sorts whole faces.

    python tools/undergrounds_art/sorting.py target/undergrounds/renders/figures.json

Every figure is seen from 16 sides by the camera of the game, once with a depth for each pixel, and
once as Rivet3D draws it: faces from far to near by the mean of their corners, in steps of a depth
(`rivet-mir/src/space.rs`, `DEPTH`). A pixel is wrong if it shows another colour than the
figure has before its solids become one skin. A hole is a pixel inside of a figure that shows
nothing. Thin legs have some of these without a hole, so those of the solids are beside them.
The numbers are in `docs/undergrounds/engine.md`.
"""

import json
import sys

import numpy as np

SIDES = 16
LENS, FAR, PITCH = 440, 18.0, np.radians(50)
# Steps of depth in a unit. Rivet3D has 4.
STEPS = (4, 16, 64)
WIDE = 160


def seen(points, yaw):
    """Places on the screen, and depths, of points of a figure that is turned."""
    turn = np.array([[np.cos(yaw), 0, np.sin(yaw)], [0, 1, 0], [-np.sin(yaw), 0, np.cos(yaw)]])
    x, y, z = (points @ turn.T).T
    y = y - 0.9
    up = y * np.cos(PITCH) + z * np.sin(PITCH)
    deep = z * np.cos(PITCH) - y * np.sin(PITCH) + FAR
    return np.stack([np.round(x * LENS / deep) + WIDE / 2, np.round(WIDE / 2 - up * LENS / deep), deep], 1)


def pixels(a, b, c):
    """The pixels of a triangle, each with its depth, if it is seen from in front."""
    size = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    if size <= 0:
        return None
    low = np.maximum(np.min([a, b, c], 0)[:2], 0).astype(int)
    high = np.minimum(np.max([a, b, c], 0)[:2], WIDE - 1).astype(int)
    x, y = np.meshgrid(np.arange(low[0], high[0] + 1), np.arange(low[1], high[1] + 1))
    u = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / size
    v = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / size
    inside = (u >= 0) & (v >= 0) & (u + v <= 1)
    deep = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2])
    return y[inside] * WIDE + x[inside], deep[inside]


def placed(faces, yaw, looks):
    """The faces that are seen: how far away, which, of what colour, and their pixels."""
    for number, (look, corners, _) in enumerate(faces):
        at = seen(np.array(corners), yaw)
        found = [pixels(at[0], at[i], at[i + 1]) for i in range(1, len(at) - 1)]
        for where, deep in (one for one in found if one is not None):
            yield at[:, 2].mean(), number, looks[look], where, deep


def wrong(figure, yaw) -> tuple:
    """How many pixels show the wrong colour with each number of steps, and how many there are.
    What is right comes from the figure before it was cut, so that a hole is wrong too."""
    looks = {name: i + 1 for i, name in enumerate(sorted({face[0] for face in figure["whole"]}))}
    nearest, truth = np.full(WIDE * WIDE, 1e9), np.zeros(WIDE * WIDE, int)
    for _, _, look, where, deep in placed(figure["whole"], yaw, looks):
        nearer = deep < nearest[where]
        nearest[where[nearer]] = deep[nearer]
        truth[where[nearer]] = look
    drawn, counts = list(placed(figure["faces"], yaw, looks)), []
    for steps in STEPS:
        picture = np.zeros(WIDE * WIDE, int)
        # What comes first in a mesh is drawn over what is as deep.
        for _, _, look, where, _ in sorted(drawn, key=lambda one: (-int(one[0] * steps), -one[1])):
            picture[where] = look
        counts.append(int((picture != truth).sum()))
    return counts, int((truth > 0).sum())


def holes(faces, yaw) -> int:
    """Pixels well inside of a figure where one sees nothing, or a face from behind."""
    nearest, front = np.full(WIDE * WIDE, 1e9), np.zeros(WIDE * WIDE, bool)
    for _, corners, _ in faces:
        at = seen(np.array(corners), yaw)
        for i in range(1, len(at) - 1):
            for turned, found in ((False, pixels(at[0], at[i], at[i + 1])), (True, pixels(at[0], at[i + 1], at[i]))):
                if found is None:
                    continue
                where, deep = found
                # Where both sides of an edge touch a pixel, the front has it.
                nearer = deep + 0.03 * turned < nearest[where]
                nearest[where[nearer]] = deep[nearer] + 0.03 * turned
                front[where[nearer]] = not turned
    shown = front.reshape(WIDE, WIDE)
    around = sum(np.roll(shown, step, axis).astype(int) for step in (-1, 1) for axis in (0, 1))
    return int((~shown & (around == 4)).sum())


def main() -> None:
    figures = json.loads(open(sys.argv[1]).read())
    print(f"wrong pixels with {STEPS} steps of depth a unit, and pixels of holes, after the union and before:")
    together, empty = np.zeros(len(STEPS)), np.zeros(2, int)
    for name, one in figures.items():
        rows = [wrong(one, 2 * np.pi * side / SIDES) for side in range(SIDES)]
        gaps = [sum(holes(one[which], 2 * np.pi * side / SIDES) for side in range(SIDES)) for which in ("faces", "whole")]
        empty += gaps
        shares = np.sum([row[0] for row in rows], 0) / sum(row[1] for row in rows)
        together += shares / len(figures)
        print(f"  {name:18} {len(one['faces']):5} faces  " + "  ".join(f"{share:6.1%}" for share in shares) + f"  {gaps[0]:3} and {gaps[1]:3}")
    print(f"  {'mean':18}              " + "  ".join(f"{share:6.1%}" for share in together) + f"  {empty[0]:3} and {empty[1]:3}")


if __name__ == "__main__":
    main()
