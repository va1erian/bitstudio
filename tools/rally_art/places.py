"""The places that tracks are in: their ground and their light. Colours are linear light."""

from dataclasses import dataclass

# How wide the gravel beside a road looks. It ends before the ground there does, as each tile
# that has some of it is one more.
GRAVEL = 9

Color = tuple[float, float, float]


@dataclass(frozen=True)
class Place:
    # Of the road, of what lies directly beside it if that is something else, and of the rest.
    earth: Color
    turf: Color
    gravel: Color | None = None
    # The sun and the sky. The sun stands in the same direction everywhere, as the cars have
    # one light for all places.
    sun: Color = (1.0, 0.93, 0.80)
    sky: Color = (0.62, 0.78, 1.0)
    # How bright the sun is.
    bright: float = 3.3


PLACES = {
    "meadow": Place(earth=(0.52, 0.31, 0.13), turf=(0.095, 0.27, 0.035)),
    "quarry": Place(earth=(0.66, 0.36, 0.17), turf=(0.33, 0.085, 0.035), gravel=(0.40, 0.33, 0.30),
                    sun=(1.0, 0.80, 0.52), sky=(0.60, 0.66, 1.0), bright=3.5),
}
