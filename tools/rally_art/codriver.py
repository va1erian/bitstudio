"""What the co-driver says about a road: which corners belong together, and when to name
them."""

from dataclasses import dataclass

import roads

# The signs, in the order of the pictures in the game.
QUARTER, HALF, ZIGZAG, LEAP = range(4)
# In the table of the road: a sign plus 1, and these.
TO_LEFT, HOPS = 8, 16
# How many stops before a group its sign appears: two seconds at top speed, which are 312
# pixels of the ground, and a stop is about 18.
BEFORE = 17


@dataclass
class Group:
    """What there is to say, and the first stop of what it is about."""

    first: int
    said: int


def groups(passages: list[roads.Passage], leaps: set[tuple[tuple[int, int], str]]) -> list[Group]:
    """Corners that follow each other are one thing to say. `leaps` are pieces with the
    side from which the road comes to its mound."""
    made = []
    rest = [(i * roads.STOPS, passage) for i, passage in enumerate(passages)]
    while rest:
        first, passage = rest.pop(0)
        if (passage.at, passage.into) in leaps:
            made.append(Group(first, LEAP + 1))
        if not passage.turn:
            continue
        sign, last = QUARTER, passage
        while rest and rest[0][1].turn and sign != HALF:
            turned_back = rest[0][1].turn != last.turn
            if sign == ZIGZAG and not turned_back:
                break
            sign, last = ZIGZAG if turned_back else HALF, rest.pop(0)[1]
        hops = HOPS if passage.kind.endswith("!") and sign != ZIGZAG else 0
        made.append(Group(first, sign + 1 + hops + (TO_LEFT if passage.turn < 0 else 0)))
    return made


def table(ground: roads.World, leaps: set[tuple[tuple[int, int], str]]) -> list[int]:
    """For each stop what to say on the way to it: the next group, if it is near. It stays
    until the group begins."""
    passages = roads.passages(ground)
    stops = len(passages) * roads.STOPS
    line = roads.to_line(ground)
    said = []
    for stop in range(line, line + stops):
        near = [((group.first - stop) % stops, group.said) for group in groups(passages, leaps)]
        away, what = min(near)
        said.append(what if away < BEFORE else 0)
    return said
