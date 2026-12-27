"""Draws the pictures and builds the models of `examples/yard` and of the template for 3D
projects: a walled yard with trees, crates and gems.

Needs `pip install pillow`.
"""

import pathlib
import random

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
YARD = ROOT / "examples/yard"
WALK = ROOT / "crates/rivet-project/templates/walk"

GRASS = ("#2d5a2b", "#35682f", "#3f7836", "#4b883c", "#5d9a44")
STONE = ("#4a4650", "#5a5662", "#6a6672", "#7b7783", "#8d8994")
MORTAR = "#37333d"
WOOD = ("#5b3a1e", "#704a27", "#875b31", "#9d6d3d")
LEAVES = ("#1f4a26", "#2a6130", "#37793a", "#4b9146", "#6bab55")
BARK = ("#4a3020", "#5e3f2a", "#745036")
GLOW = ("#ffffff", "#c8f4ff", "#86d8ff", "#4a9ce8")


def rgb(colour: str) -> tuple[int, int, int, int]:
    return tuple(int(colour[at : at + 2], 16) for at in (1, 3, 5)) + (255,)


def save(picture: Image.Image, name: str, *projects: pathlib.Path) -> None:
    for project in projects:
        path = project / "gfx" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        picture.save(path)


def grass(dice: random.Random) -> Image.Image:
    """Tufts that go on over the edges, so that no seam is seen."""
    side = 32
    picture = Image.new("RGBA", (side, side), rgb(GRASS[1]))
    for _ in range(170):
        x, y, tone = dice.randrange(side), dice.randrange(side), dice.choice(GRASS)
        for step in range(dice.randint(1, 3)):
            picture.putpixel((x, (y - step) % side), rgb(tone))
    return picture


def wall(dice: random.Random) -> Image.Image:
    """Rows of stones, each lit from above."""
    picture = Image.new("RGBA", (32, 32), rgb(MORTAR))
    for row in range(4):
        shift = 8 * (row % 2)
        for column in range(2):
            tone = dice.randint(1, 3)
            for y in range(7):
                for x in range(15):
                    shade = tone + (y == 0) - (y == 6)
                    shade += dice.choice((0, 0, 0, 0, 1, -1))
                    place = ((column * 16 + shift + x) % 32, row * 8 + y)
                    picture.putpixel(place, rgb(STONE[max(0, min(4, shade))]))
    return picture


def crate(dice: random.Random) -> Image.Image:
    """Boards in a frame, with a brace from corner to corner."""
    side = 32
    picture = Image.new("RGBA", (side, side))
    for y in range(side):
        for x in range(side):
            edge = min(x, y, side - 1 - x, side - 1 - y)
            if edge == 0 or edge == 4:
                tone = 0
            elif edge < 4 or abs(x - y) < 3:
                tone = 3 if (x + y) % 9 else 2
            else:
                tone = 0 if x % 6 == 4 else 1 + (dice.random() < 0.3)
            picture.putpixel((x, y), rgb(WOOD[tone]))
    return picture


def tree(dice: random.Random) -> Image.Image:
    """Three heaps of leaves on a trunk, lit from the upper left."""
    picture = Image.new("RGBA", (48, 64))
    for y in range(40, 64):
        for x in range(21, 28):
            tone = 2 if x < 23 else 1 if x < 26 else 0
            picture.putpixel((x, y), rgb(BARK[tone]))
    for cx, cy, radius in ((24, 36, 17), (15, 27, 13), (32, 25, 14), (24, 15, 14)):
        for y in range(64):
            for x in range(48):
                dx, dy = (x + 0.5 - cx) / radius, (y + 0.5 - cy) / radius
                rough = 1 - dice.random() * 0.22
                if dx * dx + dy * dy > rough:
                    continue
                light = 2.1 - 1.5 * dx - 1.9 * dy + dice.uniform(-0.6, 0.6)
                picture.putpixel((x, y), rgb(LEAVES[max(0, min(4, round(light)))]))
    return picture


def wisp() -> Image.Image:
    """A light that breathes, in four frames."""
    side = 16
    picture = Image.new("RGBA", (side * 4, side))
    for frame, radius in enumerate((4.5, 5.6, 6.6, 5.6)):
        for y in range(side):
            for x in range(side):
                far = ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** 0.5 / radius
                spark = (x + y + frame) % 2 == 0
                if far > 1.15 or far > 0.85 and not spark:
                    continue
                picture.putpixel((frame * side + x, y), rgb(GLOW[min(3, int(far * 4))]))
    return picture


def ground(half: int, cell: int) -> str:
    """Grass in cells, as a texture bends on a large face that is near the camera, and does
    not go on beyond its edges."""
    text = f"# {half * 2} units of grass in cells of {cell}.\ntexture grass gfx/grass.png\n\n"
    line = range(-half, half + 1, cell)
    for row, z in enumerate(line):
        for column, x in enumerate(line):
            text += f"point g{column}_{row} {x} 0 {z}\n"
    text += "\n"
    for row in range(len(line) - 1):
        for column in range(len(line) - 1):
            corners = ((0, 1, "0,0"), (1, 1, "32,0"), (1, 0, "32,32"), (0, 0, "0,32"))
            words = [f"g{column + x}_{row + z}:{place}" for x, z, place in corners]
            text += f"face {' '.join(words)} texture=grass\n"
    return text


def walls(half: int, high: int) -> str:
    """A texture is as wide as the walls are high."""
    text = f"# A wall around the yard, {high} units high, seen from inside.\n"
    text += "texture stone gfx/wall.png\n\n"
    line = range(-half, half, high)
    around = [(at, half) for at in line] + [(half, -at) for at in line]
    around += [(-at, -half) for at in line] + [(-half, at) for at in line]
    for n, (x, z) in enumerate(around):
        text += f"point top{n} {x} {high} {z}\npoint foot{n} {x} 0 {z}\n"
    text += "\n"
    for n in range(len(around)):
        m = (n + 1) % len(around)
        text += f"face top{n}:0,0 top{m}:32,0 foot{m}:32,32 foot{n}:0,32 texture=stone\n"
    return text


def terrace(high: float) -> str:
    """Stones to stand on, 4 by 4 units, that go down to the ground."""
    text = f"# A terrace of 4 by 4 units, {high:g} units high.\ntexture stone gfx/wall.png\n\n"
    line = (-2, 0, 2)
    for row, z in enumerate(line):
        for column, x in enumerate(line):
            text += f"point t{column}_{row} {x} {high:g} {z}\n"
    around = [(0, 0), (1, 0), (2, 0), (2, 1), (2, 2), (1, 2), (0, 2), (0, 1)]
    for column, row in around:
        text += f"point f{column}_{row} {line[column]} 0 {line[row]}\n"
    text += "\n"
    for row in range(2):
        for column in range(2):
            corners = ((0, 1, "0,0"), (1, 1, "32,0"), (1, 0, "32,32"), (0, 0, "0,32"))
            words = [f"t{column + x}_{row + z}:{place}" for x, z, place in corners]
            text += f"face {' '.join(words)} texture=stone\n"
    deep = round(high / 3 * 32)
    for left, right in zip(around, around[1:] + around[:1]):
        (a, b), (c, d) = left, right
        text += f"face t{a}_{b}:0,0 t{c}_{d}:32,0 f{c}_{d}:32,{deep} f{a}_{b}:0,{deep} texture=stone\n"
    return text


def ramp(high: float) -> str:
    """Two units wide and four long, up to where `z` is 2."""
    text = f"# A ramp that goes up {high:g} units along 4 units of z.\ntexture stone gfx/wall.png\n\n"
    for name, z, y in (("low", -2, 0), ("half", 0, high / 2), ("top", 2, high)):
        text += f"point {name}_l -1 {y:g} {z}\npoint {name}_r 1 {y:g} {z}\n"
    text += "point foot_l -1 0 2\npoint foot_r 1 0 2\n\n"
    for low, up in (("low", "half"), ("half", "top")):
        text += f"face {up}_l:0,0 {up}_r:32,0 {low}_r:32,32 {low}_l:0,32 texture=stone\n"
    deep = round(high / 3 * 32)
    text += f"face top_l:0,0 low_l:32,{deep} foot_l:0,{deep} texture=stone\n"
    text += f"face low_r:0,{deep} top_r:32,0 foot_r:32,{deep} texture=stone\n"
    return text


def write(text: str, name: str, *projects: pathlib.Path) -> None:
    for project in projects:
        path = project / "models" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, newline="\n")


def main() -> None:
    dice = random.Random(3)
    save(grass(dice), "grass.png", YARD, WALK)
    save(wall(dice), "wall.png", YARD, WALK)
    save(crate(dice), "crate.png", YARD, WALK)
    save(tree(dice), "tree.png", YARD, WALK)
    save(wisp(), "wisp.png", YARD)
    write(ground(12, 3), "ground.mesh", YARD)
    write(walls(12, 3), "walls.mesh", YARD)
    write(terrace(1.5), "terrace.mesh", YARD, WALK)
    write(ramp(1.5), "ramp.mesh", YARD, WALK)
    write(ground(9, 3), "ground.mesh", WALK)
    write(walls(9, 3), "walls.mesh", WALK)


if __name__ == "__main__":
    main()
