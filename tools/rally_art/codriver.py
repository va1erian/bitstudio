"""What the co-driver says about a road: which corners belong together, and when to name
them."""

from dataclasses import dataclass

import roads
from corners import Corner, corners

# The signs, in the order of the pictures in the game.
QUARTER, HALF, ZIGZAG, LEAP, SLIGHT, WIDE = range(6)
# In the table of the road: a sign plus 1, and these.
TO_LEFT, HOPS = 8, 16
# How many stops before a group its sign appears: two seconds at top speed, which are 312
# pixels of the ground, and a stop is about 18.
BEFORE = 17
# The straight stops between two corners that are still one thing to say.
APART = 2
# Turns of less than this, of 256, are slight, and of this and more a half circle. What takes
# more stops for a quarter is wide.
LEAST, MOST, LONG = 48, 100, 10


@dataclass
class Group:
    """What there is to say, and the first stop of what it is about."""

    first: int
    said: int


def groups(ground: roads.World, leaps: set[tuple[tuple[int, int], str]] = frozenset()) -> list[Group]:
    """Corners that follow each other are one thing to say. `leaps` are pieces with the
    side from which the road comes to its mound."""
    before = roads.to_line(ground)
    made = [Group(i * roads.STOPS - before, LEAP + 1) for i, passage in enumerate(roads.passages(ground))
            if (passage.at, passage.into) in leaps]
    rest = corners(ground)
    while rest:
        first = last = rest.pop(0)
        sign, tight = _sign(first), first.tight
        while rest and rest[0].first - last.first - last.stops <= APART and sign != HALF:
            if rest[0].side == last.side:
                break
            sign, last = ZIGZAG, rest.pop(0)
        hops = HOPS if tight and sign != ZIGZAG else 0
        made.append(Group(first.first, sign + 1 + hops + (TO_LEFT if first.turn < 0 else 0)))
    return sorted(made, key=lambda group: group.first)


def _sign(corner: Corner) -> int:
    far = abs(corner.turn)
    if far >= MOST:
        return HALF
    if far < LEAST:
        return SLIGHT
    return WIDE if corner.stops > LONG else QUARTER


def table(ground: roads.World, leaps: set[tuple[tuple[int, int], str]]) -> list[int]:
    """For each stop what to say on the way to it: the next group, if it is near. It stays
    until the group begins."""
    stops = len(roads.passages(ground)) * roads.STOPS
    named = groups(ground, leaps)
    said = []
    for stop in range(stops):
        away, what = min(((group.first - stop) % stops, group.said) for group in named)
        said.append(what if away < BEFORE else 0)
    return said
