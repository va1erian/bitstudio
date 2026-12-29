"""Charts of what has no model: the hero with a knife, and the special grenade. The hero has the head that was
painted before, so that it does not change its size when they draw the knife. All else is flat shapes."""

import numpy as np
from PIL import Image, ImageDraw

import casts
from colors import HERO
from terrain import PAINTED

# The rows of the head in the first of the painted bodies, and the first column of the gun below it.
HEAD = np.s_[4:14]
SIZE = casts.CASTS["body0_"].size
# For each picture: how far the head goes ahead and down, the shoulders and the hips from left to right, the elbow and
# the hand of the arm that rests, those of the arm with the knife, and the tip of the blade.
STROKES = (
    {"head": (2, 1), "body": ((5, 15), (14, 15), (12, 27), (6, 27)), "rests": ((14, 17), (19, 19), (24, 18)),
     "strikes": ((6, 17), (2, 16), (3, 10)), "tip": (2, 1)},
    {"head": (4, 2), "body": ((7, 16), (16, 16), (12, 27), (5, 27)), "rests": ((8, 18), (4, 22), (7, 24)),
     "strikes": ((13, 18), (18, 18), (22, 18)), "tip": (31, 18)},
    {"head": (4, 4), "body": ((7, 18), (16, 18), (12, 27), (5, 27)), "rests": ((8, 19), (4, 22), (7, 24)),
     "strikes": ((13, 20), (16, 24), (20, 25)), "tip": (28, 29)},
)


def chart(number: int) -> np.ndarray:
    """One of the pictures as RGBA, in flat colours."""
    stroke = STROKES[number]
    body = np.asarray(Image.open(PAINTED / "hero_body.png").convert("RGBA"))[:, :SIZE[0]]
    picture = Image.new("RGBA", SIZE)
    draw = ImageDraw.Draw(picture)
    _arm(draw, *stroke["rests"], HERO["s1"])
    draw.polygon(stroke["body"], (*HERO["n1"], 255), (*HERO["k"], 255))
    right, down = stroke["head"]
    picture.alpha_composite(Image.fromarray(body[HEAD].copy()), (right, HEAD.start + down))
    _arm(draw, *stroke["strikes"], HERO["s2"])
    draw.line([stroke["strikes"][-1], stroke["tip"]], (*HERO["w"], 255), 2)
    x, y = stroke["strikes"][-1]
    draw.rectangle((x - 1, y - 1, x + 1, y + 1), (*HERO["g1"], 255))
    return np.array(picture)


def _arm(draw: ImageDraw.ImageDraw, shoulder, elbow, hand, color) -> None:
    draw.line([shoulder, elbow, hand], (*HERO["k"], 255), 5, "curve")
    draw.line([shoulder, elbow, hand], (*color, 255), 3, "curve")


def grenade() -> np.ndarray:
    """The special grenade in flat colours."""
    picture = Image.new("RGBA", (24, 24))
    draw = ImageDraw.Draw(picture)
    line = (*HERO["k"], 255)
    draw.ellipse((3, 6, 20, 23), (*HERO["r"], 255), line)
    draw.rectangle((4, 13, 19, 17), (*HERO["o"], 255))
    draw.rectangle((9, 2, 14, 6), (*HERO["g3"], 255), line)
    draw.line([(13, 2), (18, 4), (21, 9), (21, 14)], (*HERO["g2"], 255), 2)
    draw.ellipse((3, 1, 8, 6), None, (*HERO["o"], 255))
    return np.array(picture)
