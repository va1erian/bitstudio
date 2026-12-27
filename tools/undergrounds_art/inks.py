"""The colours of what is new here, in linear light, beside those of Emberfall's `looks.py`."""

OWN = {
    "coat": (0.80, 0.42, 0.06),
    "scarf": (0.03, 0.36, 0.36),
    "pack": (0.34, 0.17, 0.08),
    "tile": (0.16, 0.36, 0.40),
}

# What shines by itself, whatever light falls on it.
GLOWS = {"core", "flare", "heart", "glare", "gleam", "rune", "glint", "blaze"}


def colours(looks: dict) -> dict:
    """The colour of each material."""
    return {name: look[0] for name, look in looks.items()} | OWN
