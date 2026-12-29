"""What the model is told. The rules that make its answer usable are here, and the recipe
only says what is to be seen."""

RULES = """Rules for the pixels, which matter more than anything else:
- The canvas is a grid of exactly {wide} x {high} large square pixels. Every square has one flat colour and hard edges.
- No anti-aliasing, no gradients, no blur, no glow, no half-size pixels, no texture inside a square.
- Use only these colours: {colors}.
- No text, no numbers, no frames, no grid lines, no drop shadow."""

# The kinds of pictures that have no clear pixels.
FILLED = ("ground", "scene")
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

PIECES = """The attached picture is the TEMPLATE: pieces of a level that is seen exactly from the side, enlarged so that each pixel is a square.
They are rough and muddy renders. Paint the same canvas of {wide} x {high} pixels again as the finished work of a master of 16-bit pixel art.
Copy from the template exactly: the size of the canvas, and for each piece its place, its width, its height and its outline.
Levels are built of these pieces and people walk on them, so nothing may move, grow or shrink, and level tops stay level.
Change how they are painted: clear readable shapes, clean clusters of pixels, three to five shades from dark to light for each
material, hue-shifted shadows, a bright upper rim where the light falls, and deliberate details instead of noise and dirt.
{what}
The pieces are:
{parts}"""

POSES = """The FIRST attached picture is a POSE CHART of {wide} x {high} pixels, enlarged so that each pixel is a square. It has {count} figures.
It is no art: each part of a body has one flat colour, only to show where it is. The OTHER attached pictures are the finished DESIGN.
Paint the canvas of the chart again, with the character of the design in each pose, as the finished sprites of a master of 16-bit pixel art.
Copy from the chart: for each figure its place, its height, its pose, which way it looks, and where the head, the hands, the feet and the end of the gun are. Nothing may move, and nothing may leave its box.
Its outline is that of a mannequin: hair, cloth, gear and muscles of the design may change it by a pixel or two.
Take from the design, and not from the chart: clothes, face, gear, colours, light and shading. It is the same character every time.
These are sprites that are seen at this small size, so simplify the design: big readable shapes, a clear face, chunky guns, strong contrast, two to four shades for each material with hard borders,
a dark outline around the whole figure, light from the upper left, no dithering, no single stray pixels.
{what}
The figures are, row by row from the left:
{poses}"""

SCRATCH = """Paint a canvas of {wide} x {high} pixels for a level that is seen exactly from the side, as the finished work of a master of 16-bit pixel art:
clear readable shapes, clean clusters of pixels, few shades for each material with hard borders between them, hue-shifted shadows, no dithering,
no noise, no speckles and no blotches. Attached pictures, if there are any, are finished art of the same game: match their style and light, and do not paint what is in them.
{what}
On the canvas there is:
{parts}"""

SCENE = """Paint one full-screen SCENE of {wide} x {high} pixels, as an illustration between two levels by a master of 16-bit pixel art:
a clear composition of few large shapes, clean clusters of pixels, few shades for each material with hard borders between them, hue-shifted shadows,
no dithering, no noise, no speckles and no texture of single pixels. Large calm areas are of one flat colour. The picture fills the canvas to all four edges, without a frame and without gaps.
What matters is between row {top} and row {bottom}: above and below it the picture only goes on.
Attached pictures, if there are any, are finished art of the same game: match their style, light and colours, and do not paint what is in them.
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
    elif wish.kind in ("pieces", "design"):
        named = "\n".join(f"- At {part.at[0]}, {part.at[1]}, {part.size[0]} x {part.size[1]} pixels: {what}"
                          for part, what in zip(wish.parts, wish.what[1:]))
        task = (PIECES if wish.template else SCRATCH).format(wide=wide, high=high, what=wish.what[0], parts=named)
    elif wish.kind == "poses":
        named = "\n".join(f"{number}. In the box at {part.at[0]}, {part.at[1]}, {part.size[0]} x {part.size[1]} pixels: {what}"
                          for number, (part, what) in enumerate(zip(wish.parts, wish.what[1:]), 1))
        task = POSES.format(wide=wide, high=high, count=len(wish.parts), what=wish.what[0], poses=named)
    elif wish.kind == "scene":
        (_, top), (_, tall) = wish.parts[0].at, wish.parts[0].size
        task = SCENE.format(wide=wide, high=high, top=top, bottom=top + tall, what=wish.what[0])
    else:
        task = GROUND.format(what="\n".join(f"{where}: {what}" for where, what in zip(QUARTERS, wish.what)))
    return "\n\n".join([style, task, rules if wish.kind in FILLED else f"{rules}\n{CLEAR}"])
