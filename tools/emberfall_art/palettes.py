"""The palettes of 15 colours, and how a painting is made to fit them."""

import numpy as np

from colors import COLORS
from core import INDEX

UI = "ink paper deep white steel iron gold ember red wine brown dark tan sky"
PEOPLE = "ink skin tan brown dark gold white steel iron red wine blue navy green pine"
LAND = "g0 g1 g2 g3 g4 g5 t0 t1 p1 p2 p3 fw w1 w2 w3"
TOWN = "ink r0 r1 r2 r3 s1 s2 s3 s4 t0 t1 p1 p2 p3 g2"
ROOM = "ink r0 r1 r2 r3 s1 s2 s3 s4 t0 t1 p1 p2 p3"
# The hall of the castle: its stone, gold and cloth, and the glass of its windows.
HALL = "ink s1 s2 s3 s4 gold tan brown dark claret red k1 k2 k3 white"
SKY = "h0 h1 h2 h3 h4 m1 m2 n0 n1 n2 g0 g1 g2"
EVENING = "h0 h1 h2 h3 h4 m1 m2 n1 g0 g1 g2 g3 g4 g5"
BEASTS = "ink gold white l1 l2 l3 l4 v0 v1 v2 v3 f0 f1 f2 f3"
STONE = "ink c0 c1 c2 c3 c4 c5 k1 k2 k3 white"
FIRE = "ink c0 c1 c2 c3 c4 c5 x1 x2 x3 x4"
SCALES = "ink x0 x1 x2 x3 x4 brown tan gold white"

FROST = "z0 z1 z2 z3 z4 z5 y1 y2 i1 e1 e2 j1 j2 t1 p1"
HARBOUR = "ink z1 z2 z4 z5 t0 t1 p1 p2 s1 s2 s3 r0 r1 r2"
# Brightholm: glass, white stone and gold; and what is black, red and green there.
GLAZED = "ink q0 q1 q2 q3 q4 u0 u1 u2 u3 u4 u5 gold tan co"
# The moths of glass in it.
MOTHS = "ink k1 k2 k3 white gold v0 v2 v3"
GARDEN = "ink g0 g1 g2 g4 u0 u1 u3 u4 u5 gold tan co navy v0"
# Oster: black slag with fire in it, snow and the sea; and brick, rust and iron.
SLAG = "ink f0 f1 f2 t0 x2 x3 x4 y1 y2 z1 z2 z3 z4 z5"
FORGED = "ink f0 j1 j2 s3 t0 t1 p1 r0 r1 x3 x4 z1 z3 z5"
# Its mine: the rock of the cave with timber and lamps, and what its engine is made of.
PIT = "ink c0 c1 c2 c3 c4 c5 k1 k2 k3 white t1 p1 x3 x4"
GEARS = "ink c0 j1 j2 s3 k1 k2 k3 white t1 p1 gold"
# What is made of iron and ice: the Rimers, the Cold Engine, and what is on its rails.
COLD = "ink navy blue iron steel white k1 k2 k3 dark brown tan gold wine red"
# Low Harbour: its houses, which were ships, in the light of lamps; and what is wet there.
HULLS = "ink t0 t1 p1 p2 p3 r0 r1 r2 r3 gold ember fw lo1 lo2"
BELOW = "ink lo0 lo1 lo2 lo3 lo4 lo5 y2 w2 i1 z5 t0 t1 p1 gold"
# The house of the Harbourmaster on the night of the ball.
SALOON = "ink r0 r1 t0 t1 p1 p2 tan gold fw lo1 lo2 lo3 lo4 lo5"
# Hearthrow and the tower: ice; wood, wool and fire under glass; and ash.
SPIRE = "ink y1 y2 z0 z1 z2 z3 z4 z5 i1 j1 t0 t1 p1 p2"
# The same without anything of wood.
BARE = "ink y1 y2 z0 z1 z2 z3 z4 z5 i1"
GILDED = "ink t0 t1 p1 p2 gold x3 x4 r0 r1 z1 z3 z5 s2 fw"
ASHEN = "ink f0 f1 f2 f3 c1 s2 s3 r0 r1 x3 z0 z1 z2 z4"
# The same place once she has her light.
WARMED = "ink z0 z1 z2 v2 r0 r1 r2 r3 tan h3 h4 gold fw brown"
# The wall of Emberfall by night, and the same land in the last picture.
SIEGE = "ink n0 m1 h0 g1 g2 n1 n2 c3 s1 s2 s3 r1 r2 p1"
DAWN = "w2 w3 h4 fw m2 h1 g0 g1 g2 g3 g4 t1 p1 p2 z3"
# The square by candlelight: what is in the light and at its edge, and what is in the dark.
CANDLELIT = "ink p1 p2 p3 t1 s1 s2 s3 s4 g2 g3 r2 moon-p2 moon-p3 moon-p1"
UNLIT = ("ink moon-g0 moon-g1 moon-g2 moon-g3 moon-p1 moon-p2 moon-p3 moon-s1 moon-s2 moon-s4 moon-r1 moon-r2 moon-fw "
         "moon-t0")
AURORA = "n0 z0 z1 z2 z3 z4 z5 a1 a2 a3 e1 e2 j1 h1"
NIGHT = "n0 n1 g0 g1 g2 g3 g4 g5 t0 t1 p1 p2 p3"
WOODS = "n0 n1 n2 g0 g1 g2 g3 g4 g5 t0 t1 p1"
WILDS = "h0 h1 h2 h3 h4 m1 m2 t0 t1 p1 p2 g2 g3 g4 g5"
PARCHMENT = "o0 o1 o2 o3 o4 o5 o6 o7 b1 b2 d1 d2 r2"
PEAKS = "h0 h1 h2 h3 h4 m1 m2 t0 t1 p1 p2 p3 w3 fw"


def fit(picture, *palettes):
    """Gives every tile the palette that changes it least.

    Where two palettes meet, a few dots take the nearest colour that is there.
    """
    out = picture.copy()
    choices = [np.array([INDEX[name] for name in palette.split()]) for palette in palettes]
    rgb = np.zeros((max(INDEX.values()) + 1, 3))
    for name, color in COLORS.items():
        rgb[INDEX[name]] = color
    for y in range(0, out.shape[0], 8):
        for x in range(0, out.shape[1], 8):
            tile = out[y : y + 8, x : x + 8]
            solid = tile > 0
            best = None
            for colors in choices:
                far = np.abs(rgb[tile[solid]][:, None] - rgb[colors][None]).sum(axis=2)
                cost = far.min(axis=1).sum() if solid.any() else 0
                if best is None or cost < best[0]:
                    best = (cost, colors[far.argmin(axis=1)])
            tile[solid] = best[1]
    return out
