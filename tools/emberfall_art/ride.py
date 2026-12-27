"""What one sees of the ride through the mine from the side, for Blender's Python: the cart
with three people in it, and what lies on the rails. See `cart.rv`."""

from costumes import knight, mage, pose_of
from dress_peaks import chief
from rig import ball, block, group, limb, look, place, rod
from solids import cone

# Who sits where, from the front of the cart, and how high.
SEATED = ((knight, 12.5, 1.0), (mage, 0.4, 0.0), (chief, -12.0, 2.4))


def wheel(front):
    """A wheel on the side that one sees, with a hub."""
    cone(look("iron"), 5.2, 5.2, 3, place((8.4, front, 5.2)), (0, 90, 0), sides=24)
    cone(look("steel"), 3.7, 3.7, 1, place((11.2, front, 5.2)), (0, 90, 0), sides=24)
    cone(look("iron"), 1.4, 1.4, 1.2, place((12.0, front, 5.2)), (0, 90, 0), sides=12)


def cart():
    """The cart itself: planks between bands of iron, and a lamp at its front."""
    for front in (-10, 10):
        wheel(front)
    block("iron", (15, 38, 3), (0, 0, 8.4), bevel=0.4)
    block("wood", (17, 38, 11), (0, 0, 14.8), bevel=0.6, top=(1.12, 1.1))
    for front in (-14, 0, 14):
        block("iron", (18.6, 2.6, 11.6), (0, front, 14.8), bevel=0.3, top=(1.12, 1.0))
    block("steel", (20.4, 43, 2.4), (0, 0, 20.6), bevel=0.5)
    ball("gold", (2.6, 2.6, 2.8), (3, 22.6, 17.6))
    ball("glint", (1.6, 1.7, 1.8), (4.4, 23.8, 17.8))


def riders(low, pose, eyes=True, sink=0.0):
    """All three, who are deeper in the cart by `low`, and crouch by `sink`."""
    for dress, front, up in SEATED:
        with group((0, front, 12.0 + up - low)):
            posed = pose_of(pose)
            if sink:
                posed.update(nod=(22, 0, 0), sink=sink)
            dress(posed, eyes)


def cart_ride():
    cart()
    riders(0, "stand")


def cart_jolt():
    """The same a little later, as the rails are not even."""
    cart()
    riders(1.2, "stand")


def cart_duck():
    """Everybody has their head in the cart."""
    riders(2.0, "stand", False, 8.6)
    cart()


def cart_crash():
    """The cart as it leaves the rails."""
    with group((0, -3, 1), (0, 0, 8), (16, 0, 0)):
        cart()
        riders(-1, "stand", False)


# ---- What lies on the rails ----

def rail_rock():
    """A boulder that fell from the roof."""
    ball("iron", (12.4, 9.0, 10.4), (0, 0, 9.0))
    ball("iron", (7.4, 6.0, 7.0), (6.4, 4.0, 5.4))
    ball("iron", (6.0, 5.4, 5.2), (-8.0, 4.6, 4.0))
    ball("gem", (3.0, 2.2, 3.4), (-3.0, 8.0, 12.4))
    for side, up in ((-7, 15), (2, 19), (7, 13)):
        ball("white", (4.0, 3.0, 1.8), (side, 2.0, up))


def rail_beam():
    """A timber that hangs across the way, on what is left of its props."""
    block("plank", (30, 7, 7), (0, 0, 19), (0, 4, 0), bevel=0.7)
    for side in (-9, 8):
        limb("iron", (side, 0, 23), (side, 0, 44), 1.0)
        block("iron", (2.6, 7.8, 7.8), (side, 0, 19), (0, 4, 0), bevel=0.3)
    for side, long in ((-12, 6), (-4, 9), (3, 6), (12, 8)):
        rod("gem", (side, 2, 16), (side, 2, 16 - long), 1.7, 0.2)


def rail_bat(up):
    """A bat of the mine, whose wings are thin ice, up or down."""
    ball("iron", (5.0, 4.6, 5.0), (0, 0, 16))
    for side in (-1, 1):
        rod("gem", (side * 2.8, 0, 19), (side * 4.0, 0, 25), 2.0, 0.2)
        tip = (side * 14, 0, 16 + up)
        for back in (0, 1):
            limb("gem", (side * 4, -back, 17 - back * 2), (tip[0] - side * back * 4, -back, tip[2] - back * 4), 1.6)
        limb("gem", (side * 5, 0, 15), (side * 10, 0, 15 + up * 0.4), 2.2)
        ball("glint", (1.0, 0.8, 1.3), (side * 1.9, 4.4, 17))
    for side in (-1.4, 1.4):
        rod("fang", (side, 4.0, 13.4), (side, 4.0, 11.4), 0.7, 0.1)


def rail_bat0():
    rail_bat(8)


def rail_bat1():
    rail_bat(-7)


def rail_ore():
    """A piece of ore with gold in it."""
    ball("iron", (5.0, 4.4, 4.4), (0, 0, 8))
    for side, front, up in ((-2.4, 3.4, 9.6), (1.8, 3.8, 7.6), (2.6, 2.0, 11.2), (-1.4, 4.0, 5.6)):
        ball("gold", (2.0, 1.4, 1.8), (side, front, up))
    ball("glint", (1.0, 0.7, 1.0), (-2.4, 5.0, 10.2))


def rail_arrow(tone):
    """A board that says that the rails part: up, or down."""
    block("wood", (3.0, 2.6, 16), (0, 0, 8), bevel=0.3)
    block("plank", (20, 3, 13), (0, 0.6, 20), bevel=0.5)
    way = tone
    limb("gold", (0, 3.0, 20 - way * 4), (0, 3.0, 20 + way * 4), 1.2)
    for side in (-1, 1):
        limb("gold", (0, 3.0, 20 + way * 4.4), (side * 4, 3.0, 20 + way * 0.6), 1.2)


def rail_up():
    rail_arrow(1)


def rail_down():
    rail_arrow(-1)


BODIES = {make.__name__: make for make in (cart_ride, cart_jolt, cart_duck, cart_crash, rail_rock, rail_beam, rail_bat0,
                                           rail_bat1, rail_ore, rail_up, rail_down)}
