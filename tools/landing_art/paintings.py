"""What Pixel Forge has painted for Hard Landing: in the colours of a Mega Drive, as it is in `painted/`, or with all
colours that the model gave it, for the consoles that show more: see `fine.py`."""

import contextlib
import functools
import pathlib
import sys

import numpy as np
from PIL import Image

PAINTED = pathlib.Path(__file__).parent / "painted"
FORGE = PAINTED.parents[1] / "pixel_forge"
RECIPE = FORGE / "recipes/hard_landing.toml"

_full = [False]


@contextlib.contextmanager
def full_colours():
    """Has all pictures made with more colours than a Mega Drive shows, until its end."""
    _full.append(True)
    try:
        yield
    finally:
        _full.pop()


def in_full() -> bool:
    return _full[-1]


def there_is(name: str) -> bool:
    """Whether a piece was painted."""
    return (PAINTED / f"{name}.png").is_file()


def dots(name: str) -> np.ndarray:
    """A painted piece as RGBA."""
    return _all()[name].copy() if in_full() else reduced(name)


def reduced(name: str) -> np.ndarray:
    """A painted piece in the colours of a Mega Drive, whatever is made."""
    return np.array(Image.open(PAINTED / f"{name}.png").convert("RGBA"))


@functools.cache
def _all() -> dict[str, np.ndarray]:
    sys.path.append(str(FORGE))
    import finish
    import recipe

    _, _, wishes = recipe.read(RECIPE)
    return finish.paintings(wishes, FORGE / "sources" / RECIPE.stem)
