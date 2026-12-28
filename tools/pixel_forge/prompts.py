"""What the model is told. The rules that make its answer usable are here, and the recipe
only says what is to be seen."""

RULES = """Rules for the pixels, which matter more than anything else:
- The canvas is a grid of exactly {wide} x {high} large square pixels. Every square has one flat colour and hard edges.
- No anti-aliasing, no gradients, no blur, no glow, no half-size pixels, no texture inside a square.
- Use only these colours: {colors}.
- No text, no numbers, no frames, no grid lines, no drop shadow."""

CLEAR = "- Around each figure there is nothing at all: transparent, down to the last square."

WALK = """The first attached picture is the TEMPLATE: one character of the game, enlarged so that each pixel is a square.
It has 3 x 3 frames of 24 x 32 pixels. Paint the same sheet with a NEW character in the place of the old one.
Copy from the template exactly: the size of the canvas, where each figure stands, how tall it is (about 30 of the 32 pixels, with
a head that is half of it), how large the eyes are, the poses and the dark coloured outline. Change only who it is.
Top row: seen from the FRONT, standing, then a step with one foot, then a step with the other.
Middle row: seen from BEHIND, the same three. Bottom row: seen from the side, looking to the LEFT, the same three.
It is the same person nine times, with the same clothes, colours and height. Leave two clear pixels between the figures.
Other attached pictures show more people of the same game, for the style only.

The new character: {what}"""

PROPS = """The attached picture shows the land of the game, enlarged so that each pixel is a square: match its style, its outlines,
its view from obliquely above, its light from the upper left and its colours.
Paint a sheet of {count} separate things for this land, in {columns} columns and {rows} rows. Each box is {box_wide} x {box_high} pixels,
and each thing stays inside its box with at least two clear pixels on every side, and stands on the lower end of it.
A person of this game is 24 x 32 pixels: keep the things at that scale. Row by row they are:
{what}"""

GROUND = """The attached picture shows the land of the game, enlarged so that each pixel is a square: match its style and its colours.
Paint four patches of GROUND seen straight from above, as the four quarters of a square canvas. Each quarter is 64 x 64 pixels,
filled to its edges with one material only, and the same everywhere: an even texture that could go on for ever, with no
large single things, no light or dark side, no path, no border and no gap between the quarters. Its pattern is small: it repeats about every 16 pixels.
Few colours for each, and calm, because people walk on it and have to be seen.
{what}"""

QUARTERS = ("Upper left", "Upper right", "Lower left", "Lower right")


def colors(wish):
    """All colours of a wish in the words of a prompt."""
    if not wish.palettes:
        return "at most 14 flat colours of your choice, clearly different from each other"
    kinds = dict.fromkeys(color for palette in wish.palettes for color in palette)
    return " ".join("#%02x%02x%02x" % color for color in kinds)


def written(wish, style):
    """The whole prompt for a wish."""
    wide, high = wish.size
    rules = RULES.format(wide=wide, high=high, colors=colors(wish))
    if wish.kind == "walk":
        task = WALK.format(what=wish.what[0])
    elif wish.kind == "props":
        things = "\n".join(f"{number}. {what}" for number, what in enumerate(wish.what, 1))
        task = PROPS.format(count=len(wish.what), columns=wish.columns, rows=wish.rows, box_wide=wish.frame[0],
                            box_high=wish.frame[1], what=things)
    else:
        task = GROUND.format(what="\n".join(f"{where}: {what}" for where, what in zip(QUARTERS, wish.what)))
    return "\n\n".join([style, task, rules if wish.kind == "ground" else f"{rules}\n{CLEAR}"])
