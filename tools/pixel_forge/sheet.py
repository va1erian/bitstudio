"""Cuts what was painted into frames, and sets each where a game expects it."""

import numpy as np

from faults import Fault
from tidy import pieces

# A box with less of a piece than this share of what the fullest box has of it, has only its edge.
EDGE = 0.25


def owners(picture, columns, rows):
    """Which box each pixel belongs to. A piece goes whole to the box that has most of it, so a
    hat that reaches into the next box is not cut off. Figures that touch are one piece with much in
    several boxes, and are parted where the boxes are."""
    high, wide = picture.shape[:2]
    y, x = np.indices((high, wide))
    box = (y * rows // high) * columns + x * columns // wide
    names, count = pieces(picture[..., 3] > 0)
    out = np.full((high, wide), -1)
    for name in range(1, count + 1):
        mine = names == name
        share = np.bincount(box[mine])
        full = share >= share.max() * EDGE
        out[mine] = np.where(full[box[mine]], box[mine], share.argmax())
    return out


def cut(picture, columns, rows):
    """What is in each box, without the clear space around it, row by row; and where it was in there."""
    owner = owners(picture, columns, rows)
    high, wide = picture.shape[:2]
    found, places = [], []
    for number in range(columns * rows):
        mine = owner == number
        if not mine.any():
            raise Fault(f"box {number + 1} of {columns}x{rows} is empty: something was not painted")
        ys, xs = np.nonzero(mine)
        box = np.s_[ys.min() : ys.max() + 1, xs.min() : xs.max() + 1]
        found.append(np.where(mine[box][..., None], picture[box], 0))
        places.append((int(ys.min()) - round(number // columns * high / rows), int(xs.min()) - round(number % columns * wide / columns)))
    return found, places


def walked(parts, places, wide, high):
    """Each part in a frame of its own, where it was painted. The frames move together if they have
    to: a body that sinks at each step, and an arm that swings, are what makes it a walk."""
    moves = []
    for axis, room in ((0, high), (1, wide)):
        first = min(place[axis] for place in places)
        last = max(place[axis] + part.shape[axis] for place, part in zip(places, parts))
        if last - first > room:
            raise Fault(f"the frames need {last - first} pixels {('down', 'across')[axis]}, and there are {room}")
        moves.append(max(0, -first) - max(0, last - room))
    frames = []
    for part, (top, left) in zip(parts, places):
        frame = np.zeros((high, wide, 4), np.uint8)
        y, x = top + moves[0], left + moves[1]
        frame[y : y + part.shape[0], x : x + part.shape[1]] = part
        frames.append(frame)
    return frames


def stood(parts, wide, high):
    """Each part in a frame of its own, in the middle, with its feet on the lowest line."""
    frames = []
    for number, part in enumerate(parts, 1):
        tall, broad = part.shape[:2]
        if broad > wide or tall > high:
            raise Fault(f"frame {number} is {broad}x{tall} pixels, and has to fit into {wide}x{high}")
        frame = np.zeros((high, wide, 4), np.uint8)
        left, top = (wide - broad) // 2, high - tall
        frame[top : top + tall, left : left + broad] = part
        frames.append(frame)
    return frames


def laid(frames, columns):
    """The frames as one picture, `columns` in a row."""
    return np.vstack([np.hstack(frames[i : i + columns]) for i in range(0, len(frames), columns)])
