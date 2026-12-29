"""An armoured train at night, on its way through the mountains."""

import random

import stone
from shapes import group
from solids import box, cone, wheel
from stone import plain, rock, rough_look, tube


def _plate(period=64.0):
    return rough_look("plate", ["#14181c", "#30383c", "#4c5652", "#646c5c"], 20, period, 0.35, rough=0.5, metal=0.4, low=0.3, high=0.66)


def _dark():
    return plain("under", "#0c0e12", 0.7, 0.3)


def _car(left, right, period):
    look = _plate(period)
    box(look, (right - left, 44, 5), ((left + right) / 2, 0, -2.5), bevel=1.0)
    box(look, (right - left, 40, 34), ((left + right) / 2, 2, -20), bevel=1.0)
    rust = plain("rib", "#584838", 0.6, 0.4, worn=0.9, period=period)
    for x in range(int(left) // 32 * 32, int(right) + 1, 32):
        if left + 2 < x < right - 2 or period:
            box(rust, (4, 2.4, 33), (x, -19, -21), bevel=0.4)
            box(rust, (3, 45, 1.4), (x, 0, 0.3), bevel=0.3)
        for z in (-9, -18, -27):
            for shift in (10, 22):
                if left < x + shift < right:
                    cone(rust, 1.1, 0.7, 1, (x + shift, -18, z), (90, 0, 0), 8)
    box(rust, (right - left, 2, 3), ((left + right) / 2, -22, -6), bevel=0.4)
    lamp = plain("window", "#d08030", 0.4, glow=1.2)
    for x in range(int(left) // 64 * 64 + 16, int(right), 64):
        if left < x < right:
            box(_dark(), (22, 2, 8), (x, -18.4, -20), bevel=1)
            box(lamp, (18, 2, 4), (x, -18.8, -20), bevel=0.5)
    box(_dark(), (right - left, 30, 8), ((left + right) / 2, 4, -41), bevel=0.5)
    for x in range(int(left) // 32 * 32 + 16, int(right) + 16, 32):
        if left + 6 < x < right - 6 or period:
            wheel(rust, 7.5, 4, (x, -13, -48))


def roof():
    _car(-64, 128, 64)


def roofleft():
    _car(0, 60, 0)


def roofright():
    _car(-60, 0, 0)


def cargo():
    look = plain("container", "#5c3428", 0.6, 0.3, worn=0.8)
    box(look, (60, 38, 40), (32, 2, 21), bevel=1.2)
    for x in range(8, 60, 6):
        box(look, (2.6, 40, 34), (x, 2, 21), bevel=0.8)
    frame = plain("rib", "#584838", 0.6, 0.4, worn=0.9)
    for x in (3, 61):
        box(frame, (4, 41, 43), (x, 2, 21.5), bevel=0.8)
    for z in (2, 41):
        box(frame, (62, 41, 4), (32, 2, z), bevel=0.8)


def vent():
    look = _plate(0)
    box(look, (28, 30, 15), (16, 0, 8), bevel=2)
    for x in range(7, 28, 5):
        box(_dark(), (2.4, 32, 8), (x, -1, 9), bevel=0.4)
    box(look, (31, 34, 3), (16, 0, 17), bevel=0.8)


def coupling():
    rust = plain("rib", "#584838", 0.6, 0.4, worn=0.9)
    box(rust, (46, 7, 5), (16, 0, -30), bevel=1)
    box(_dark(), (12, 12, 10), (16, 0, -30), bevel=1.5)
    for y in (-8, 8):
        tube(rust, [(-6, y, -22), (8, y, -31), (24, y, -31), (38, y, -22)], 1.2)


def mast():
    look = plain("rib", "#584838", 0.6, 0.4, worn=0.9)
    cone(look, 2.2, 1.2, 56, (8, 0, 0))
    for z, wide in ((30, 14), (44, 9)):
        box(look, (wide, 2, 1.6), (8, 0, z), bevel=0.2)
    rock(plain("red", "#e02818", 0.4, glow=2.5), 2.2, (8, 0, 58), 1, 0.05, 2)


def trainfar():
    """Mountains under the moon, a forest before them, and the bed of the rails."""
    stone.haze(0, 420, "#38405c")
    chance = random.Random(3)
    peak = rough_look("peak", ["#0a0c14", "#1c2234", "#3c465c", "#707c94"], 30, 512, 1.0, cracks=34, low=0.24, high=0.72)
    for i in range(12):
        x, high = i * 43 + chance.uniform(-10, 10), chance.uniform(34, 78)
        for shift in (-512, 0, 512):
            rock(peak, (42, 26, high), (x + shift, 280, -40), i, 0.5)
    tree = rough_look("fir", ["#040608", "#0e141a", "#1c2628"], 8, 512, 0.8)
    for i in range(46):
        x, high = i * 11.13 + chance.uniform(-3, 3), chance.uniform(20, 40)
        for shift in (-512, 0, 512):
            for k in range(4):
                cone(tree, high * 0.26 * (1 - k * 0.2), 0.3, high * 0.42, (x + shift, 90, -34 + high * 0.22 * k), sides=9)
    bed = rough_look("gravel", ["#08090c", "#1c1e24", "#383a40"], 6, 512, 1.0)
    box(bed, (1600, 90, 6), (256, 20, -44), bevel=0)
    rail = plain("rail", "#70727c", 0.3, 0.8)
    for y in (-12, 8):
        box(rail, (1600, 2, 3), (256, y, -39), bevel=0.3)
    for i in range(-6, 70):
        box(rough_look("sleeper", ["#0c0a08", "#2c241c"], 5, 0), (6, 36, 2), (i * 8, -2, -41), bevel=0.3)


def build(name, _):
    globals()[name]()
