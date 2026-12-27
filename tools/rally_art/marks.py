"""Small pictures that need no renders: the signs of the co-driver, sparks, and the shadow of
a car in the air. They are drawn many times as large, in colours that the cars have too."""

import numpy as np

import signs

CLEAR, BLACK, WHITE, YELLOW, RED, BLUE = ((0, 0, 0, 0), (0, 0, 0, 255), (255, 255, 255, 255),
                                          (255, 172, 52, 255), (206, 52, 52, 255),
                                          (52, 116, 206, 255))
# The colours that are not in every palette of sprites anyway.
INKS = (YELLOW[:3], RED[:3], BLUE[:3])
SIDE, FINER = 24, 8
# The arrows of the signs: the points of their middles, on a sign of 24 by 24 pixels.
ARROWS = {
    "quarter": [(8, 20), (8, 13), (9, 10), (12, 9), (14, 9)],
    "half": [(7, 20), (7, 10), (8, 7), (11, 5), (14, 7), (15, 10), (15, 13)],
    "zigzag": [(7, 20), (7, 16), (9, 13), (14, 12), (16, 10), (16, 9)],
    "leap": [(5, 13), (8, 8), (12, 6), (16, 8), (17, 10)],
    "slight": [(9, 20), (9, 14), (10, 12), (15, 7)],
    "wide": [(5, 20), (5, 16), (6, 12), (9, 9), (13, 8), (15, 8)],
}
# Half the width of an arrow, how long its head is, and half as wide.
THICK, HEAD, WING = 1.6, 5.0, 4.4


def pictures() -> dict[str, np.ndarray]:
    return {"corners": np.hstack([_sign(name) for name in ARROWS]), "button": np.hstack([_button("A", RED), _button("C", BLUE)]),
            "sparks": np.hstack(_sparks()), "shadow": _shadow(), "moods": np.hstack(_moods())}


def _sign(name: str) -> np.ndarray:
    """A black arrow on a yellow board with a dark edge."""
    y, x = (np.indices((SIDE * FINER,) * 2) + 0.5) / FINER
    middle = SIDE / 2
    # A square with round corners.
    beyond = np.hypot(np.maximum(np.abs(x - middle) - 7.5, 0), np.maximum(np.abs(y - middle) - 7.5, 0))
    arrow = _arrow(x, y, ARROWS[name])
    if name == "leap":
        # A mound below it.
        arrow |= (np.abs(x - 11) < 6 - (20 - y) * 0.9) & (y > 15.5) & (y < 20)
    made = np.zeros((SIDE, SIDE, 4), np.uint8)
    made[_most(beyond < 4)] = BLACK
    made[_most(beyond < 3)] = YELLOW
    made[_most(arrow)] = BLACK
    return made


def _arrow(x: np.ndarray, y: np.ndarray, points: list) -> np.ndarray:
    there = np.zeros(x.shape, bool)
    for (ax, ay), (bx, by) in zip(points, points[1:]):
        length = (bx - ax) ** 2 + (by - ay) ** 2
        t = np.clip(((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / length, 0, 1)
        there |= np.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay)) < THICK
    (ax, ay), (bx, by) = points[-2:]
    along = np.array((bx - ax, by - ay)) / np.hypot(bx - ax, by - ay)
    far = (x - bx) * along[0] + (y - by) * along[1]
    side = np.abs((y - by) * along[0] - (x - bx) * along[1])
    return there | ((far >= 0) & (side < WING * (1 - far / HEAD)))


def _most(there: np.ndarray) -> np.ndarray:
    """The pixels that are covered by more than half."""
    side = there.shape[0] // FINER
    return there.reshape(side, FINER, side, FINER).mean((1, 3)) > 0.5


def _button(name: str, ink: tuple) -> np.ndarray:
    """A letter on a round button."""
    y, x = np.indices((16, 16)) + 0.5
    away = np.hypot(x - 8, y - 8)
    made = np.zeros((16, 16, 4), np.uint8)
    made[away < 7.8] = BLACK
    made[away < 6.8] = ink
    letter = np.array([[each == "1" for each in row] for row in signs.SMALL[name].split()])
    made[4:11, 5:10][letter] = WHITE
    return made


def _sparks() -> list[np.ndarray]:
    """Two of each kind, to flicker: yellow, orange, and the white lines of a slipstream."""
    star = ["...o....", "...o....", "..oxo...", "ooxxxoo.", "..oxo...", "...o....", "...o....", "........"]
    cross = ["........", ".o...o..", "..o.o...", "...x....", "..o.o...", ".o...o..", "........", "........"]
    line = ["........", "........", "...x....", "..xx....", "..xx....", "...x....", "........", "........"]
    inks = [(star, WHITE, YELLOW), (cross, WHITE, YELLOW), (star, YELLOW, RED), (cross, YELLOW, RED),
            (line, WHITE, WHITE), (line[::-1], WHITE, WHITE)]
    return [np.array([[{".": CLEAR, "x": core, "o": edge}[each] for each in row] for row in rows], np.uint8)
            for rows, core, edge in inks]


# What the rivals feel, as `moods.rv` has it in order: two pictures of each.
MOODS = (
    (WHITE, ["..............", "..............", "..ww......ww..", ".wwww....wwww.", ".wwww....wwww.", "..www....www..",
             "...ww....ww...", "...w......w..."]),
    (WHITE, [".ww........ww.", "wwww......wwww", "wwww......wwww", ".www......www.", "..ww......ww..", "...w......w...",
             "....w....w....", ".............."]),
    (YELLOW, ["....wwwww", "....wwwww", "....w...w", "....w...w", "....w...w", ".wwww.www", "wwwwwwwww", ".www..ww."]),
    (YELLOW, ["...wwwww.", "...wwwww.", "...w...w.", "...w...w.", "...w...w.", "wwww.www.", "wwwwwwww.", ".ww..ww.."]),
    (BLUE, ["..w......w..", "..w......w..", ".www....www.", ".www....www.", "..w......w..", "............"]),
    (BLUE, [".w........w.", ".w........w.", "www......www", "www......www", ".w........w.", "............"]),
    (YELLOW, ["w..w..ww.", "w..w.w..w", "wwww.wwww", "w..w.w..w", "w..w.w..w", ".........", "........."]),
    (YELLOW, [".........", ".........", "w..w..ww.", "w..w.w..w", "wwww.wwww", "w..w.w..w", "w..w.w..w"]),
)


def _moods() -> list[np.ndarray]:
    """In the middle of 16 by 16 pixels, with a dark edge to be seen on any ground."""
    made = []
    for ink, rows in MOODS:
        there = np.zeros((16, 16), bool)
        top, left = (16 - len(rows)) // 2, (16 - len(rows[0])) // 2
        there[top:top + len(rows), left:left + len(rows[0])] = [[each == "w" for each in row] for row in rows]
        picture = np.zeros((16, 16, 4), np.uint8)
        picture[signs.around(there)] = BLACK
        picture[there] = ink
        made.append(picture)
    return made


def _shadow() -> np.ndarray:
    """Chequered, as a sprite cannot dim what is behind it."""
    y, x = np.indices((8, 16))
    there = (((x - 7.5) / 8) ** 2 + ((y - 3.5) / 4) ** 2 <= 1) & ((x + y) % 2 == 0)
    made = np.zeros((8, 16, 4), np.uint8)
    made[there] = BLACK
    return made
