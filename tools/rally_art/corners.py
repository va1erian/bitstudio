"""The corners of a road: where it turns, how far and how fast. The co-driver reads them out, and
the rivals drive by them."""

from dataclasses import dataclass

import numpy as np

import roads

# Stops that are straight between two bends to the same side, which are one corner then.
GAP = 2
# How far a road turns on average from one stop to the next, of 256, where one has to brake.
TIGHT = 10


@dataclass(frozen=True)
class Corner:
    # Of the route, and how many stops it is long.
    first: int
    stops: int
    # Of 256 for a full circle, and fewer than none to the left.
    turn: int

    @property
    def tight(self) -> bool:
        return abs(self.turn) >= TIGHT * self.stops

    @property
    def side(self) -> int:
        return 1 if self.turn > 0 else -1


def corners(ground: roads.World) -> list[Corner]:
    """All of them, from the start line on."""
    heading = np.array([roads.heading(point) for point in roads.route(ground)])
    count = len(heading)
    turn = (np.roll(heading, -1) - heading + 128) % 256 - 128
    way = np.sign(turn)
    for i in range(count):
        # A stop where the road does not turn belongs to the corner on both of its sides.
        if way[i] == 0:
            near = {way[(i - 1 - k) % count] for k in range(GAP)} & {way[(i + 1 + k) % count] for k in range(GAP)}
            way[i] = next((each for each in near if each), 0)
    # The start is on a straight, so no corner goes on over the end.
    edges = np.flatnonzero(np.diff(way, prepend=0, append=0))
    return [Corner(int(first), int(end - first), int(turn[first:end].sum()))
            for first, end in zip(edges, edges[1:]) if way[first]]
