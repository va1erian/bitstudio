"""Flat pictures of what stands on a track, for where it is far away: four upright sheets through
the middle of a thing, of which one sees two. Each shows the thing from its own side."""

import math

import numpy as np
from PIL import Image

import reduce
from plan import turned

# Small ones that are two sheets already.
WEEDS = {"tuft", "daisies"}
# How large a unit is on them, which is what 40 units of distance leave of it, and the longest side of one.
SCALE, LONGEST = 6.5, 44
# How much finer they are drawn before they are reduced.
FINER = 4
COLORS = 31


def _sun_on(sun: tuple, up: float) -> float:
    """What falls of the sun on a face that looks up so much, whichever way it is turned, on average."""
    x, y, z = np.array(sun) / np.linalg.norm(sun)
    around = np.cos(np.linspace(0, math.tau, 32, endpoint=False)) * math.hypot(x, z) * math.sqrt(max(0, 1 - up * up))
    return float(np.maximum(0, around - up * y).mean())


class Cards:
    """The pictures, which `faces` puts on sheets. `faces_of` gives the faces of a model by its
    name, `textures` a picture by its own, and `light` and `shade` are those of the level."""

    def __init__(self, place, faces_of, textures, light, shade):
        self.place = place
        self.faces_of, self.textures = faces_of, textures
        self.light, self.shade = np.array(light), np.array(shade)
        self.spots: dict[tuple[str, int], tuple] = {}
        views = {(name, yaw): self._view(name, yaw) for name, sides in place.sides.items() for yaw in dict.fromkeys(sides)}
        self.picture = self._packed(views)

    def _view(self, name: str, yaw: int):
        """What one sees of a model that looks along `yaw`, and the box around it."""
        faces = [(texture, np.array([turned(corner, -yaw) for corner in corners]), np.array(places, float))
                 for texture, corners, places in self.faces_of(name)]
        points = np.vstack([corners for _, corners, _ in faces])
        low, high = points.min(0)[:2], points.max(0)[:2]
        # What is in the ground is not seen.
        low[1] = max(low[1], 0.0)
        wide, tall = (max(3, min(LONGEST, math.ceil(side * SCALE))) for side in high - low)
        canvas, depths = np.zeros((tall * FINER, wide * FINER, 4)), np.full((tall * FINER, wide * FINER), np.inf)
        scale = np.array([wide, tall]) * FINER / (high - low)
        for texture, corners, places in faces:
            flat = np.column_stack(((corners[:, 0] - low[0]) * scale[0], (high[1] - corners[:, 1]) * scale[1]))
            bright = self._brightness(corners)
            for three in ([0, 1, 2], [0, 2, 3])[:len(corners) - 2]:
                _triangle(canvas, depths, flat[three], corners[three, 2], places[three], self.textures(texture), bright)
        return canvas, (low, high), (wide, tall)

    def _brightness(self, corners) -> np.ndarray:
        """How much more light the face gets than the sheet, which stands upright."""
        normal = np.cross(corners[1] - corners[0], corners[2] - corners[0])
        up = normal[1] / (np.linalg.norm(normal) or 1)
        return (self.shade + self.light * _sun_on(self.place.sun, up)) / (self.shade + self.light * _sun_on(self.place.sun, 0))

    def _packed(self, views) -> Image.Image:
        """All of them in one picture, in rows from the tallest on."""
        whole = np.zeros((self.place.atlas[1] * FINER, self.place.atlas[0] * FINER, 4))
        x = y = row = 0
        for key, (canvas, box, (wide, tall)) in sorted(views.items(), key=lambda view: (-view[1][2][1], view[0])):
            if x + wide > self.place.atlas[0]:
                x, y, row = 0, y + row, 0
            row = max(row, tall)
            if y + tall > self.place.atlas[1]:
                raise SystemExit("the flat pictures do not fit")
            whole[y * FINER:(y + tall) * FINER, x * FINER:(x + wide) * FINER] = canvas
            self.spots[key] = (x, y, wide, tall, box)
            x += wide
        return reduce.reduced(whole, self.place.atlas, colors=COLORS)

    def faces(self, name: str):
        """The faces of a thing that is far away."""
        if name not in self.place.sides:
            faces = list(self.faces_of(name))
            # Of two sheets that cross, one is enough.
            yield from faces[::2] if name in WEEDS else faces
            return
        for yaw, side in zip((0, 90, 180, 270), self.place.sides[name]):
            x, y, wide, tall, ((left, low), (right, high)) = self.spots[name, side]
            if side != yaw:
                left, right = -right, -left
            corners = [(left, high, 0), (right, high, 0), (right, low, 0), (left, low, 0)]
            places = [(x, y), (x + wide, y), (x + wide, y + tall), (x, y + tall)]
            if side != yaw:
                # The same picture from behind.
                places = [places[at] for at in (1, 0, 3, 2)]
            yield f"cards_{self.place.name}", [turned(corner, yaw) for corner in corners], places


def _triangle(canvas, depths, flat, deep, places, texture, bright) -> None:
    """Draws one where nothing nearer is. Those that look away are not drawn."""
    (ax, ay), (bx, by), (cx, cy) = flat
    area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
    if area < 1e-6:
        return
    x0, y0 = np.maximum(np.floor(flat.min(0)), 0).astype(int)
    x1, y1 = np.minimum(np.ceil(flat.max(0)), (canvas.shape[1], canvas.shape[0])).astype(int)
    x, y = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
    b = ((x - ax) * (cy - ay) - (y - ay) * (cx - ax)) / area
    c = ((bx - ax) * (y - ay) - (by - ay) * (x - ax)) / area
    parts = np.stack((1 - b - c, b, c), -1)
    at = parts @ places
    high, wide = texture.shape[:2]
    seen = texture[np.clip(at[..., 1].astype(int), 0, high - 1), np.clip(at[..., 0].astype(int), 0, wide - 1)]
    depth = parts @ deep
    here = (parts >= -1e-9).all(-1) & (depth < depths[y0:y1, x0:x1]) & (seen[..., 3] > 0.5)
    canvas[y0:y1, x0:x1][here] = np.dstack((seen[..., :3] * bright, seen[..., 3]))[here]
    depths[y0:y1, x0:x1][here] = depth[here]
