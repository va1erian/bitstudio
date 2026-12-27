"""What there is to say about a track. The search, the pictures and the tables of the game are
all made from it."""

from dataclasses import dataclass

import roads
from space import CELL, TEXTURE

# Where the player's car stands at the start, in the piece with the line.
STARTS = (22, 54)


@dataclass(frozen=True)
class Track:
    # Of its sheet and its map in the game.
    sheet: str
    map: str
    ground: roads.World
    # What lies on the road, and the pieces with gravel beside it.
    features: tuple[roads.Feature, ...] = ()
    gravel: tuple[tuple[int, int], ...] = ()
    # Its leaps, each with the side from which the road comes.
    leaps: frozenset[tuple[tuple[int, int], str]] = frozenset()
    # The pieces with three lumps side by side in the middle. The road is straight there, but it
    # may be slanted.
    lumps: tuple[tuple[int, int], ...] = ()
    # What stands beside the road, and where in the world.
    things: tuple[tuple[str, tuple[int, int]], ...] = ()
    # Whose light and ground it has: see `places.py`. Without one it is flat colours.
    place: str = ""

    def piece(self, at: tuple[int, int]) -> str:
        """What the ground looks like in a piece: its kind, and which of its roads leaps."""
        kind = self.ground[at[1]][at[0]]
        leaps = [road for name, where, road in self.features if name == "leap" and where == at]
        return "-".join([kind, *leaps])

    def pieces(self) -> set[str]:
        return {self.piece((column, row)) for row in range(len(self.ground)) for column in range(len(self.ground[0]))}

    @property
    def starts(self) -> tuple[int, int]:
        column, row = roads.start(self.ground)
        return column * CELL + STARTS[0], row * CELL + STARTS[1]


def things(squares: tuple[str, ...], stands: dict[str, tuple[str, tuple[int, int]]]) -> tuple:
    """What stands in each square as large as the texture of the ground, by its letter. Each kind
    stands always at the same place of the texture, so that all of it share their tiles."""
    return tuple((name, (column * TEXTURE + x, row * TEXTURE + y))
                 for row, line in enumerate(squares) for column, letter in enumerate(line)
                 if letter in stands for name, (x, y) in [stands[letter]])
