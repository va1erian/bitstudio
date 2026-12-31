"""What makes one room another one than the last. Things that hang on walls have their back at `z = 0` and look to
where `z` is less; what stands on the floor has its middle at 0. None of it
is smooth: with a colour for each corner it looks round enough, and a console needs half the time. Nothing on a wall is deeper than 1.4, which is as
near as anybody comes to one, so it needs no edges of its own.
"""

import math
import random

from shapes import Mesh, far_away

WOOD, DARK, PALE = (0.58, 0.35, 0.18), (0.36, 0.21, 0.13), (0.78, 0.58, 0.36)
IRON, RUST, BRASS = (0.40, 0.41, 0.52), (0.52, 0.30, 0.20), (0.88, 0.64, 0.28)
STONE, BONE, WAX = (0.62, 0.44, 0.32), (0.90, 0.86, 0.74), (0.96, 0.90, 0.74)
CLAY, GLAZE, MOSS, WINE = (0.78, 0.44, 0.27), (0.22, 0.50, 0.52), (0.34, 0.46, 0.22), (0.50, 0.12, 0.20)
LINEN, STRAW, MEAT = (0.76, 0.66, 0.50), (0.84, 0.66, 0.30), (0.66, 0.26, 0.22)
BLACK, GLOW = (0.03, 0.02, 0.05), (1.0, 0.72, 0.30)


def tube(mesh: Mesh, x: float, z: float, rings: list, sides: int = 6, open_below: bool = True) -> None:
    """Something round that stands: rings of (y, how wide, colour of what is below it, light), the first on top."""
    mesh.loft([(y, wide, wide, x, z, colour, light) for y, wide, colour, light in rings], sides, 0.5, (True, not open_below))


def candle(mesh: Mesh, x: float, y: float, z: float, high: float) -> None:
    tube(mesh, x, z, [(y + high, 0.14, WAX, 1.1), (y, 0.18, WAX, 0.7)], 4)
    tube(mesh, x, z, [(y + high + 0.45, 0.02, GLOW, 1.4), (y + high, 0.10, GLOW, 1.4)], 3)


def bottle(mesh: Mesh, x: float, y: float, z: float, size: float, colour: tuple) -> None:
    tube(mesh, x, z, [(y + size, size * 0.14, colour, 1.2), (y + size * 0.6, size * 0.16, colour, 1.0), (y + size * 0.48, size * 0.30, colour, 1.0), (y, size * 0.27, colour, 0.6)], 4)


def pot(mesh: Mesh, x: float, y: float, z: float, size: float, colour: tuple) -> None:
    tube(mesh, x, z, [(y + size, size * 0.36, colour, 1.15), (y + size * 0.84, size * 0.28, colour, 0.95), (y + size * 0.5, size * 0.52, colour, 1.0), (y, size * 0.30, colour, 0.55)], 5)


def cask(mesh: Mesh, x: float, y: float, z: float, wide: float, deep: float) -> None:
    """A barrel that lies with its end to the room."""
    lying = Mesh()
    lying.loft([(deep / 2, wide * 0.84, wide * 0.84, 0, 0, IRON, 1.0), (-deep / 2, wide, wide, 0, 0, WOOD, 0.4)], 7, 0.5, (False, False))
    lying.loft([(deep / 2 - 0.10, wide * 0.84, wide * 0.84, 0, 0, PALE, 0.72), (deep / 2 - 0.12, 0.01, 0.01, 0, 0, PALE, 0.7)], 7, 0.5, (True, False))
    for one in lying.faces:
        one.corners = [(x + a, y - c, z - b) for a, b, c in one.corners]
    mesh.add(lying)
    mesh.face([(x - 0.12, y - wide * 0.34, z - deep / 2 - 0.1), (x + 0.12, y - wide * 0.34, z - deep / 2 - 0.1), (x + 0.12, y - wide * 0.62, z - deep / 2 - 0.1), (x - 0.12, y - wide * 0.62, z - deep / 2 - 0.1)], BRASS, 1.2)


# ---- On walls ----

def shelf(seed: int) -> Mesh:
    """Boards on brackets, and what people keep in cellars and forget."""
    chance, mesh = random.Random(seed), Mesh()
    for y in (3.0, 5.6):
        mesh.box((-2.9, y, -1.25), (2.9, y + 0.22, 0), WOOD, 0.6, 1.0, under=True)
        for x in (-2.3, 2.3):
            mesh.box((x - 0.12, y - 0.8, -0.8), (x + 0.12, y, 0), DARK, 0.5, 0.9)
        x = -2.4
        while x < 2.4:
            kind, size = chance.randrange(4), chance.uniform(0.9, 1.5)
            if kind == 0:
                pot(mesh, x, y + 0.22, -0.62, size, chance.choice((CLAY, GLAZE, BONE)))
            elif kind == 1:
                bottle(mesh, x, y + 0.22, -0.55, size * 1.2, chance.choice((MOSS, WINE, GLAZE)))
            elif kind == 2:
                mesh.box((x - 0.35, y + 0.22, -1.0), (x + 0.35, y + 0.22 + size * 0.7, -0.2), chance.choice((DARK, WINE, PALE)), 0.6, 1.0)
            x += chance.uniform(1.2, 1.7)
    return mesh


def casks() -> Mesh:
    """Three casks in a rack, with their taps to the room."""
    mesh = Mesh()
    for x in (-2.9, 0.0, 2.9):
        mesh.box((x - 0.16, 0, -1.3), (x + 0.16, 4.9, 0), DARK, 0.45, 0.9)
    mesh.box((-3.0, 2.7, -1.32), (3.0, 3.0, -1.0), DARK, 0.8, under=True)
    for x, y in ((-1.45, 1.75), (1.45, 1.75), (-1.45, 4.15)):
        cask(mesh, x, y, -0.62, 1.12, 1.24)
    pot(mesh, 1.3, 3.0, -0.65, 1.5, CLAY)
    return mesh


def banner(colour: tuple) -> Mesh:
    """Cloth on a pole, whose lower end is in rags, with the sign of whoever once paid for it."""
    mesh = Mesh()
    mesh.box((-1.9, 9.5, -0.45), (1.9, 9.75, -0.2), BRASS, 0.9, under=True)
    rows = ((9.5, -0.30, 1.0), (7.4, -0.42, 1.1), (5.2, -0.26, 0.85), (3.6, -0.40, 0.7))
    for column in range(3):
        left, right = -1.6 + column * 3.2 / 3, -1.6 + (column + 1) * 3.2 / 3
        for (y, z, light), (to, on, lower) in zip(rows, rows[1:]):
            sag = 0.10 if column == 1 else 0
            mesh.face([(left, y, z - sag), (right, y, z - sag), (right, to, on - sag), (left, to, on - sag)], colour, (light, light, lower, lower))
        mesh.face([(left, 3.6, -0.40), (right, 3.6, -0.40), ((left + right) / 2, 2.5 + column % 2 * 0.5, -0.36)], colour, (0.7, 0.7, 0.5))
    # A flame in a ring.
    mesh.face([(0, 8.4, -0.56), (0.62, 7.0, -0.60), (0, 6.2, -0.54), (-0.62, 7.0, -0.60)], BRASS, (1.2, 1.0, 0.7, 1.0))
    return mesh


def niche(seed: int) -> Mesh:
    """A frame of stone around a dark hole, with a candle for somebody."""
    mesh = Mesh()
    for sign in (-1, 1):
        low, high = sorted((sign * 1.5, sign * 2.1))
        mesh.box((low, 2.4, -0.7), (high, 6.4, 0), STONE, 0.7, 1.05, under=True)
    mesh.box((-2.4, 1.9, -1.2), (2.4, 2.4, 0), STONE, 0.7, 1.15, under=True)
    mesh.box((-2.4, 6.4, -0.9), (2.4, 7.0, 0), STONE, 0.8, 1.1, under=True)
    mesh.face([(-1.5, 6.4, -0.08), (1.5, 6.4, -0.08), (1.5, 2.4, -0.08), (-1.5, 2.4, -0.08)], BLACK)
    if seed % 2:
        skull(mesh, 0.1, 2.4, -0.55, 0.62)
    else:
        # Somebody small, of clay, with both hands together.
        tube(mesh, 0, -0.5, [(4.7, 0.20, CLAY, 1.1), (4.4, 0.34, CLAY, 1.0), (4.05, 0.22, CLAY, 0.8), (3.8, 0.46, CLAY, 1.0), (2.4, 0.62, CLAY, 0.6)], 6)
    for x, high in ((-0.95, 0.8), (0.95, 0.5), (1.3, 0.3)):
        candle(mesh, x, 2.4, -0.8, high)
    return mesh


def skull(mesh: Mesh, x: float, y: float, z: float, size: float) -> None:
    mesh.loft([(y + size * 1.5, size * 0.35, size * 0.4, x, z, BONE, 1.1), (y + size * 1.2, size * 0.68, size * 0.74, x, z, BONE, 1.0), (y + size * 0.62, size * 0.66, size * 0.74, x, z, BONE, 0.85),
               (y + size * 0.4, size * 0.42, size * 0.6, x, z - size * 0.08, BONE, 0.7), (y, size * 0.34, size * 0.46, x, z - size * 0.14, BONE, 0.5)], 6, 0.5, (True, False))
    for sign in (-1, 1):
        a, front = x + sign * size * 0.27, z - size * 0.80
        mesh.face([(a - size * 0.17, y + size * 1.02, front), (a + size * 0.17, y + size * 1.02, front), (a + size * 0.13, y + size * 0.70, front), (a - size * 0.13, y + size * 0.70, front)], BLACK)


def tools() -> Mesh:
    """A spade, a pick and a saw on a board, for whoever is to dig here next."""
    mesh = Mesh()
    mesh.box((-2.8, 5.8, -0.25), (2.8, 6.4, 0), DARK, 0.7, 1.1, under=True)
    for x, long in ((-1.9, 4.4), (0.0, 4.0)):
        tube(mesh, x, -0.5, [(6.2, 0.13, PALE, 1.0), (6.2 - long, 0.13, PALE, 0.6)], 4)
    mesh.loft([(2.4, 0.5, 0.10, -1.9, -0.5, IRON, 1.1, 4), (1.4, 0.55, 0.12, -1.9, -0.5, IRON, 0.9, 4), (0.8, 0.10, 0.06, -1.9, -0.5, IRON, 1.1, 4)], 6)
    for sign in (-1, 1):
        mesh.face([(0, 2.7, -0.7), (0, 2.1, -0.7), (sign * 1.3, 1.7, -0.5)][::sign], IRON, (1.1, 0.8, 1.2))
    mesh.face([(1.2, 5.9, -0.4), (2.4, 5.9, -0.4), (2.2, 2.4, -0.4), (1.7, 2.4, -0.4)], IRON, (1.1, 1.0, 0.7, 0.8))
    mesh.box((1.2, 5.3, -0.6), (2.4, 6.1, -0.3), WOOD, 0.8, under=True)
    return mesh


def shackles() -> Mesh:
    """Chains that nobody asks about."""
    mesh = Mesh()
    for x, long in ((-1.4, 3.0), (1.4, 4.2)):
        mesh.box((x - 0.4, 8.2, -0.35), (x + 0.4, 9.0, 0), IRON, 0.8, under=True)
        chain(mesh, x, 8.2, -0.45, long)
        tube(mesh, x, -0.5, [(8.2 - long, 0.42, RUST, 1.2), (7.8 - long, 0.46, RUST, 0.8)], 6)
    return mesh


def chain(mesh: Mesh, x: float, top: float, z: float, long: float) -> None:
    """Links, each across the last one."""
    count = 1 if Mesh.rough else max(2, round(long / 0.9))
    for n in range(count):
        y, foot = top - n * long / count, top - (n + 1) * long / count - 0.06
        a, b = (0.17, 0.0) if n % 2 else (0.0, 0.17)
        corners = [(x - a, y, z - b), (x + a, y, z + b), (x + a * 0.8, foot, z + b * 0.8), (x - a * 0.8, foot, z - b * 0.8)]
        mesh.face(corners, IRON, (1.1, 0.9, 0.7, 0.9))
        mesh.face(corners[::-1], IRON, (0.9, 0.7, 0.9, 1.1))


def larder() -> Mesh:
    """Hams, sausages and garlic from hooks."""
    mesh = Mesh()
    mesh.box((-2.9, 8.0, -0.9), (2.9, 8.3, -0.6), DARK, 0.9, under=True)
    for x in (-2.8, 2.8):
        mesh.box((x - 0.15, 7.5, -0.9), (x + 0.15, 8.6, 0), DARK, 0.8, under=True)
    for x, size in ((-2.0, 1.0), (0.2, 1.15)):
        tube(mesh, x, -0.75, [(8.0, 0.06, BONE, 1.0), (6.9, 0.25 * size, MEAT, 1.1), (5.9, 0.62 * size, MEAT, 1.0), (4.9, 0.3, MEAT, 0.6)], 5, False)
    for n in range(3):
        tube(mesh, -0.9 + (n % 2) * 0.16, -0.75, [(7.65 - n * 0.6, 0.28, LINEN, 1.1), (7.2 - n * 0.6, 0.18, LINEN, 0.7)], 4)
    for n in range(3):
        x = 1.5 + n * 0.45
        tube(mesh, x, -0.75, [(8.0, 0.12, RUST, 1.2), (5.9 - n % 2 * 0.5, 0.15, RUST, 0.8), (5.7 - n % 2 * 0.5, 0.05, RUST, 0.7)], 4, False)
    return mesh


def window() -> Mesh:
    """Bars before a shaft, from which a little of the night comes."""
    mesh, sky = Mesh(), (0.34, 0.44, 0.66)
    for x0, x1, y0, y1 in ((-2.2, -1.6, 6.0, 9.6), (1.6, 2.2, 6.0, 9.6), (-2.2, 2.2, 5.4, 6.0), (-2.2, 2.2, 9.6, 10.2)):
        mesh.box((x0, y0, -0.7), (x1, y1, 0), STONE, 0.7, 1.05, under=True)
    mesh.face([(-1.6, 9.6, -0.05), (1.6, 9.6, -0.05), (1.6, 6.0, -0.05), (-1.6, 6.0, -0.05)], sky, (1.2, 1.2, 0.5, 0.5))
    for x in (-0.9, 0.0, 0.9):
        tube(mesh, x, -0.4, [(9.6, 0.11, IRON, 0.8), (6.0, 0.11, IRON, 0.8)], 4)
    # Ivy that has found its way in.
    for x, y, to in ((-1.2, 6.0, 3.6), (0.4, 6.0, 4.4), (1.1, 6.0, 2.9)):
        for n in range(3):
            a, b = y - (y - to) * n / 3, y - (y - to) * (n + 1) / 3
            side = 0.34 if n % 2 else -0.34
            mesh.face([(x, a, -0.75), (x + side, (a + b) / 2, -0.95), (x, b, -0.75), (x - side * 0.4, (a + b) / 2, -0.7)][::1 if side > 0 else -1], MOSS, (1.3, 1.1, 0.8, 0.9))
    return mesh


def pipes() -> Mesh:
    """What the halls below have grown into the cellars: pipes with a wheel, and nobody knows what they feed."""
    mesh = Mesh()
    for x, colour in ((-1.6, BRASS), (1.5, IRON)):
        tube(mesh, x, -0.7, [(12.0, 0.42, colour, 0.4), (6.6, 0.42, colour, 1.0), (6.5, 0.60, colour, 1.2), (6.1, 0.60, colour, 1.0), (6.0, 0.42, colour, 1.0), (0, 0.42, colour, 0.5)], 6)
    mesh.box((-1.6, 3.6, -1.0), (1.5, 4.3, -0.4), BRASS, 0.8, 1.1, under=True)
    for n in range(6):
        a, b = math.radians(n * 60), math.radians(n * 60 + 60)
        mesh.face([(math.sin(a), 3.95 + math.cos(a), -1.25), (math.sin(b), 3.95 + math.cos(b), -1.25), (0.72 * math.sin(b), 3.95 + 0.72 * math.cos(b), -1.25), (0.72 * math.sin(a), 3.95 + 0.72 * math.cos(a), -1.25)], WINE, 1.3)
    mesh.box((-0.85, 3.85, -1.22), (0.85, 4.05, -1.12), WINE, 1.0, under=True)
    mesh.box((-0.10, 3.10, -1.22), (0.10, 4.80, -1.12), WINE, 1.0, under=True)
    return mesh


def roots() -> Mesh:
    """Something large lives upstairs, with its feet in the wall."""
    mesh, bark = Mesh(), (0.42, 0.30, 0.20)
    for path in (((-2.4, 13, 0), (-1.6, 9, -0.5), (-2.2, 5.5, -0.4), (-1.2, 2.0, -0.4), (-2.0, 0, -0.9)), ((-1.8, 9.6, -0.4), (0.3, 7.0, -0.6), (0.0, 4.0, -0.4), (1.3, 1.0, -0.5)), ((0.3, 7.2, -0.5), (2.2, 5.2, -0.4), (2.6, 2.6, -0.2))):
        for n, (a, b) in enumerate(zip(path, path[1:])):
            thick, on = 0.46 - n * 0.09, 0.46 - (n + 1) * 0.09
            top = [(a[0] - thick, a[1], a[2] + 0.2), (a[0], a[1], a[2] - thick), (a[0] + thick, a[1], a[2] + 0.2)]
            foot = [(b[0] - on, b[1], b[2] + 0.2), (b[0], b[1], b[2] - on), (b[0] + on, b[1], b[2] + 0.2)]
            for m in range(2):
                mesh.face([top[m], top[m + 1], foot[m + 1], foot[m]], bark, (1.0, 0.9, 0.7, 0.8) if m else (1.2, 1.1, 0.9, 1.0))
    return mesh


def notes() -> Mesh:
    """A board with papers. The Return Office was here before."""
    mesh = Mesh()
    mesh.box((-2.3, 3.6, -0.3), (2.3, 7.2, 0), DARK, 0.7, 1.0, under=True)
    for x, y, lean, colour in ((-1.3, 6.6, 0.1, BONE), (0.1, 6.8, -0.12, WAX), (1.3, 6.4, 0.06, BONE), (-0.7, 5.0, -0.08, WAX), (0.9, 4.9, 0.14, LINEN)):
        mesh.face([(x - 0.5, y + lean, -0.36), (x + 0.5, y - lean, -0.36), (x + 0.5 - lean, y - 1.3 - lean, -0.42), (x - 0.5 - lean, y - 1.3 + lean, -0.42)], colour, (1.0, 1.0, 0.85, 0.85))
        mesh.face([(x - 0.3, y - 0.35, -0.44), (x + 0.3, y - 0.4, -0.44), (x + 0.3, y - 0.5, -0.44), (x - 0.3, y - 0.45, -0.44)], DARK)
    return mesh


# ---- On the floor: for a cell of 4 by 4 ----

def crates() -> Mesh:
    """Three crates with their boards, one of them open, with straw in it."""
    mesh = Mesh()
    for (x, y, z), size, colour in (((-0.2, 0, 0.1), 1.6, WOOD), ((0.2, 3.2, -0.1), 1.15, PALE)):
        mesh.box((x - size, y, z - size), (x + size, y + size * 2, z + size), colour, 0.45, 0.95)
        for low in (0.0, 1.62):
            mesh.box((x - size - 0.08, y + low * size, z - size - 0.08), (x + size + 0.08, y + (low + 0.38) * size, z + size + 0.08), DARK, 0.6, 1.0, under=low > 0)
    return mesh


def sacks() -> Mesh:
    mesh = Mesh()
    for x, y, z, size, lean in ((-0.8, 0, 0.5, 1.15, 0.1), (0.9, 0, 0.6, 1.05, -0.1), (0.1, 0, -0.9, 1.0, 0.0), (0.1, 1.75, 0.2, 1.0, 0.25)):
        mesh.loft([(y + size * 2.15, size * 0.34, size * 0.30, x + lean, z, LINEN, 1.1), (y + size * 1.85, size * 0.16, size * 0.16, x + lean, z, DARK, 1.0), (y + size * 1.55, size * 0.62, size * 0.56, x + lean * 0.6, z, LINEN, 1.0),
                   (y + size * 0.6, size * 1.02, size * 0.90, x, z, LINEN, 0.9), (y, size * 0.86, size * 0.78, x, z, LINEN, 0.45)], 5, 0.5, (True, False))
    return mesh


def tuns() -> Mesh:
    """A barrel that is too large to lift, and two smaller ones."""
    mesh = Mesh()
    for x, z, wide, high in ((-0.4, 0.4, 1.45, 4.6), (1.3, -1.1, 0.75, 2.4), (-1.3, -1.35, 0.6, 1.9)):
        tube(mesh, x, z, [(high - 0.15, wide * 0.76, PALE, 0.7), (high, wide * 0.84, WOOD, 1.1), (high * 0.76, wide * 0.97, IRON, 1.0), (high * 0.64, wide, WOOD, 1.0), (high * 0.20, wide * 0.93, IRON, 0.7), (0, wide * 0.80, IRON, 0.45)], 8 if wide > 1 else 6)
    return mesh


def table() -> Mesh:
    """Somebody has eaten here, and left in a hurry."""
    mesh = Mesh()
    mesh.box((-1.9, 2.5, -1.4), (1.9, 2.85, 1.4), WOOD, 0.7, 1.05, under=True)
    for x in (-1.5, 1.5):
        for z in (-1.0, 1.0):
            mesh.box((x - 0.18, 0, z - 0.18), (x + 0.18, 2.5, z + 0.18), DARK, 0.45, 0.8)
    candle(mesh, -1.0, 2.85, 0.2, 0.7)
    tube(mesh, 0.5, -0.4, [(2.95, 0.55, BONE, 0.8), (3.0, 0.72, BONE, 1.1), (2.86, 0.4, BONE, 0.8)], 7)
    tube(mesh, 1.4, 0.7, [(3.6, 0.26, BLACK, 1.0), (3.62, 0.32, CLAY, 1.1), (2.85, 0.28, CLAY, 0.8)], 6)
    bottle(mesh, -0.2, 2.85, 0.8, 1.5, MOSS)
    return mesh


def cart() -> Mesh:
    """A barrow with one wheel, full of stones."""
    mesh = Mesh()
    lower, upper = [(-0.9, 1.2, -1.1), (0.9, 1.2, -1.1), (0.9, 1.2, 1.0), (-0.9, 1.2, 1.0)], [(-1.4, 2.7, -1.6), (1.4, 2.7, -1.6), (1.4, 2.7, 1.5), (-1.4, 2.7, 1.5)]
    for n in range(4):
        mesh.face([upper[(n + 1) % 4], upper[n], lower[n], lower[(n + 1) % 4]][::-1], WOOD, (0.6, 0.6, 1.0, 1.0))
        mesh.face([upper[(n + 1) % 4], upper[n], lower[n], lower[(n + 1) % 4]], DARK, 0.6)
    for x, z, size in ((-0.5, -0.4, 0.8), (0.5, 0.3, 0.9), (-0.3, 0.8, 0.6)):
        tube(mesh, x, z, [(1.9 + size * 1.5, size * 0.5, STONE, 1.1), (1.9 + size * 0.6, size, STONE, 0.9), (1.5, size * 0.8, STONE, 0.6)], 5)
    for x in (-0.95, 0.95):
        mesh.box((x - 0.12, 1.2, -2.0), (x + 0.12, 1.45, 1.6), DARK, 0.8, under=True)
        mesh.box((x - 0.12, 0, -0.9), (x + 0.12, 1.2, -0.65), DARK, 0.5)
    wheel = Mesh()
    wheel.loft([(0.16, 0.8, 0.8, 0, 0, IRON, 1.0), (-0.16, 0.8, 0.8, 0, 0, IRON, 0.8)], 8)
    for one in wheel.faces:
        one.corners = [(b, 0.8 - a, 1.55 + c) for a, b, c in one.corners]
    mesh.add(wheel)
    return mesh


def logs() -> Mesh:
    mesh = Mesh()
    for row, count in enumerate((3, 2, 1)):
        for n in range(count):
            x, y = (n - (count - 1) / 2) * 1.2, 0.6 + row * 1.02
            log = Mesh()
            log.loft([(1.7, 0.6, 0.6, 0, 0, DARK, 1.0), (-1.7, 0.6, 0.6, 0, 0, DARK, 0.6)], 6, 0.5, (False, False))
            log.loft([(1.70, 0.6, 0.6, 0, 0, PALE, 1.0), (1.69, 0.6, 0.6, 0, 0, PALE, 1.0)], 6, 0.5, (True, False))
            for one in log.faces:
                one.corners = [(x + a, y - c, b) for a, b, c in one.corners]
            mesh.add(log)
    return mesh


def statue() -> Mesh:
    """Whoever built all this, with a lantern, and by now without a nose."""
    mesh, grey = Mesh(), (0.56, 0.52, 0.56)
    mesh.box((-1.5, 0, -1.5), (1.5, 1.0, 1.5), STONE, 0.5, 1.0)
    mesh.box((-1.2, 1.0, -1.2), (1.2, 1.5, 1.2), STONE, 0.7, 1.05)
    mesh.loft([(7.9, 0.22, 0.24, 0, 0, grey, 1.2), (7.6, 0.44, 0.48, 0, 0, grey, 1.1), (7.0, 0.42, 0.48, 0, -0.02, grey, 0.9), (6.7, 0.26, 0.28, 0, 0, grey, 0.7), (6.4, 0.95, 0.55, 0, 0, grey, 1.1), (5.2, 0.86, 0.62, 0, 0, grey, 0.95),
               (4.3, 0.70, 0.52, 0, 0, grey, 0.85), (1.5, 1.05, 0.90, 0, 0, grey, 0.55)], 7, 0.5)
    for sign in (-1, 1):
        arm = Mesh()
        arm.loft([(6.3, 0.24, 0.26, sign * 0.98, 0, grey, 1.05), (5.0, 0.24, 0.26, sign * 1.12, -0.15, grey, 0.9), (4.7, 0.2, 0.22, sign * 0.7, -0.8, grey, 0.9)], 5, 0.5)
        mesh.add(arm)
    tube(mesh, 0, -0.95, [(5.2, 0.12, grey, 1.1), (4.9, 0.36, grey, 1.0), (4.2, 0.36, grey, 0.8), (4.0, 0.3, grey, 0.6)], 6)
    return mesh


def books() -> Mesh:
    """A case of books that nobody has brought back. It is as wide as its cell, and thin."""
    chance, mesh = random.Random(5), Mesh()
    mesh.box((-1.9, 0, 0.3), (1.9, 7.0, 1.9), DARK, 0.4, 1.0)
    for y in (0.3, 2.6, 4.9):
        mesh.box((-1.95, y - 0.15, -0.9), (1.95, y + 0.05, 0.4), WOOD, 0.7, 1.0, under=True)
        x = -1.7
        while x < 1.5:
            wide, high = chance.uniform(0.6, 1.2), chance.uniform(1.4, 1.9)
            if chance.random() > 0.16:
                mesh.box((x, y + 0.05, -0.6), (x + wide, y + 0.05 + high, 0.35), chance.choice((WINE, GLAZE, PALE, MOSS, LINEN)), 0.65, 1.0)
            x += wide + 0.03
    for x in (-1.95, 1.75):
        mesh.box((x, 0, -0.95), (x + 0.2, 7.1, 0.4), WOOD, 0.5, 1.0)
    return mesh


# ---- Flat on the floor, and from the ceiling ----

def rug() -> Mesh:
    """Pieces beside each other, as a console does not know which of two that lie on each other is on top."""
    mesh, y = Mesh(), 0.05

    def piece(colour: tuple, *corners: tuple) -> None:
        """Corners (x, z), whichever way around."""
        around = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(corners, corners[1:] + corners[:1]))
        mesh.face([(x, y, z) for x, z in (corners if around < 0 else corners[::-1])], colour, 0.95)

    for (out_x, out_z), (in_x, in_z), colour in (((5.0, 3.4), (4.4, 2.8), WINE), ((4.4, 2.8), (4.1, 2.5), BRASS)):
        for sign in (-1, 1):
            piece(colour, (-out_x, sign * out_z), (out_x, sign * out_z), (in_x, sign * in_z), (-in_x, sign * in_z))
            piece(colour, (sign * out_x, -out_z), (sign * out_x, out_z), (sign * in_x, in_z), (sign * in_x, -in_z))
    # A sign in the middle, and what is around it.
    piece(BRASS, (0, 1.5), (1.7, 0), (0, -1.5), (-1.7, 0))
    for x in (-1, 1):
        for z in (-1, 1):
            piece(WINE, (0, z * 1.5), (0, z * 2.5), (x * 4.1, z * 2.5), (x * 1.7, 0))
            piece(WINE, (x * 1.7, 0), (x * 4.1, z * 2.5), (x * 4.1, 0))
    return mesh


def puddle() -> Mesh:
    """Water, which shows a little of what is above it."""
    mesh = Mesh()
    ring = [(2.6 * math.sin(a) * (1 + 0.22 * math.sin(3 * a + 1)), 0.05, 1.9 * math.cos(a) * (1 + 0.25 * math.cos(2 * a))) for a in (math.radians(n * 36) for n in range(10))]
    for n in range(10):
        mesh.face([(0, 0.05, 0), ring[n], ring[(n + 1) % 10]], (0.30, 0.40, 0.56), (1.1, 0.5, 0.5), mix="half")
    return mesh


def bones() -> Mesh:
    mesh = Mesh()
    skull(mesh, -0.7, 0, 0.2, 0.55)
    for x, z, to_x, to_z in ((0.0, 0.9, 1.6, 0.3), (0.2, -0.6, 1.5, -1.1), (-1.6, -1.0, -0.2, -0.8)):
        side = (to_z - z) * 0.1, (x - to_x) * 0.1
        a, b, c, d = (x - side[0], 0.12, z - side[1]), (x + side[0], 0.12, z + side[1]), (to_x + side[0], 0.12, to_z + side[1]), (to_x - side[0], 0.12, to_z - side[1])
        mesh.face([d, c, b, a], BONE, 0.95)
    for n in range(4):
        x = 0.5 + n * 0.34
        mesh.face([(x, 0.05, -0.3), (x + 0.1, 0.95 - n * 0.12, 0.0), (x + 0.12, 0.05, 0.4)], BONE, (0.6, 1.1, 0.7))
        mesh.face([(x + 0.12, 0.05, 0.4), (x + 0.1, 0.95 - n * 0.12, 0.0), (x, 0.05, -0.3)], BONE, (0.7, 1.1, 0.6))
    return mesh


def straw() -> Mesh:
    chance, mesh = random.Random(3), Mesh()
    for _ in range(16):
        x, z, a = chance.uniform(-2, 2), chance.uniform(-2, 2), chance.uniform(0, math.pi)
        dx, dz = math.cos(a) * 0.8, math.sin(a) * 0.8
        mesh.face([(x - dx, 0.05, z - dz), (x - dz * 0.12, 0.09, z + dx * 0.12), (x + dx, 0.05, z + dz), (x + dz * 0.12, 0.09, z - dx * 0.12)], STRAW, chance.uniform(0.6, 1.1))
    return mesh


def cage() -> Mesh:
    """It hangs from a beam, and it is empty, which is a relief."""
    mesh = Mesh()
    chain(mesh, 0, 13.6, 0, 2.8)
    tube(mesh, 0, 0, [(10.8, 0.2, IRON, 1.0), (10.3, 1.0, IRON, 0.9), (10.15, 1.0, IRON, 0.7)], 6, False)
    tube(mesh, 0, 0, [(7.6, 1.0, IRON, 0.9), (7.4, 1.0, IRON, 0.6)], 6, False)
    for n in range(6):
        a = math.radians(n * 60 + 30)
        tube(mesh, 0.92 * math.sin(a), 0.92 * math.cos(a), [(10.2, 0.07, IRON, 1.0), (7.6, 0.07, IRON, 0.7)], 3)
    return mesh


def hoist() -> Mesh:
    """A hook on a chain."""
    mesh = Mesh()
    chain(mesh, 0, 13.6, 0, 3.9)
    mesh.box((-0.35, 9.0, -0.22), (0.35, 9.7, 0.22), RUST, 0.8, 1.1, under=True)
    mesh.box((-0.10, 8.2, -0.10), (0.10, 9.0, 0.10), IRON, 0.9, under=True)
    mesh.box((-0.10, 8.0, -0.10), (0.65, 8.25, 0.10), IRON, 0.9, under=True)
    mesh.box((0.45, 8.25, -0.10), (0.65, 8.7, 0.10), IRON, 1.1, under=True)
    return mesh


def web() -> Mesh:
    """In a corner of the room, high up: its middle is where both walls meet."""
    mesh = Mesh()
    a, b, c = (0, 12.0, 0), (-5.0, 11.0, -0.1), (-0.1, 11.0, -5.0)
    for n in range(4):
        s, t = n / 4, (n + 1) / 4
        near = lambda way, far: tuple(p + (q + (r - q) * way - p) * far for p, q, r in zip(a, b, c))
        for far, to in ((0.35, 0.42), (0.62, 0.69), (0.9, 0.96)):
            corners = [near(s, far), near(t, far), near(t, to), near(s, to)]
            mesh.face(corners, BONE, 0.45, mix="half")
        corners = [near(s, 0.05), near(s + 0.02, 0.98), near(s, 0.98)]
        mesh.face(corners, BONE, 0.5, mix="half")
    return mesh


WALL = {
    "shelf_a": lambda: shelf(1), "shelf_b": lambda: shelf(4), "casks": casks, "banner_red": lambda: banner(WINE), "banner_blue": lambda: banner((0.18, 0.28, 0.48)),
    "niche_a": lambda: niche(0), "niche_b": lambda: niche(1), "tools": tools, "shackles": shackles, "larder": larder, "window": window, "pipes": pipes, "roots": roots, "notes": notes,
}
FLOOR = {"crates": crates, "sacks": sacks, "tuns": tuns, "table": table, "cart": cart, "logs": logs, "statue": statue, "books": books}
FLAT = {"rug": rug, "puddle": puddle, "bones": bones, "straw": straw}
ABOVE = {"cage": cage, "hoist": hoist, "web": web}


def both(name: str, make) -> None:
    """The mesh, and the one that it is far away."""
    make().save(f"decor/{name}")
    with far_away(1.1):
        make().save(f"decor/{name}_far")


def build() -> None:
    for name, make in WALL.items():
        both(name, lambda: make().before_wall())
    for kit in (FLOOR, ABOVE):
        for name, make in kit.items():
            both(name, make)
    for name, make in FLAT.items():
        make().save(f"decor/{name}")
