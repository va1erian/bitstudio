"""Colours that get darker. A console works them out before the game runs, so each step has to be in a
table: for the light of the Cellars, for lamps, and for pictures and words."""

from shapes import GAME

STEPS = 16
COLOURS = {
    "LIGHTS": ("What comes from above", (88, 78, 104)),
    "SHADES": ("What is everywhere", (58, 52, 76)),
    "FLAMES": ("A flame", (232, 146, 66)),
    "EMBERS": ("What burns in a stove", (255, 104, 40)),
    "GREYS": ("White, to tint with", (255, 255, 255)),
}


def step(colour: tuple, n: int) -> str:
    return f"color({', '.join(str(round(c * n / STEPS)) for c in colour)})"


def build() -> None:
    lines = ["// Colours in steps, from dark to light: made by tools/undergrounds_game/shades.py, as a colour has to be known",
             "// when the program is compiled.", "", f"let BRIGHT: u16 = {STEPS};"]
    for name, (what, colour) in COLOURS.items():
        shown = [step(colour, n) for n in range(STEPS + 1)]
        lines += ["", f"// {what}.", f"let {name}: [color; {STEPS + 1}] = ["]
        lines += ["    " + ", ".join(shown[n:n + 5]) + "," for n in range(0, len(shown), 5)] + ["];"]
    (GAME / "src/shades.rv").write_text("\n".join(lines) + "\n", encoding="utf-8")
