"""Writes `.mesh` files."""

import pathlib

import numpy as np

# The game counts in these parts of a unit: `UNIT` in `crates/rivet-mir/src/space.rs`.
PARTS = 256


class Mesh:
    """Faces, whose corners go clockwise from where they are seen."""

    def __init__(self, about: str, smooth: int = 0):
        self.about, self.smooth = about, smooth
        self.textures: dict[str, str] = {}
        self.points: dict[tuple, str] = {}
        self.faces: list[str] = []

    def texture(self, name: str, file: str) -> None:
        """A picture of the project, `file` with what may follow it in a mesh."""
        self.textures[name] = file

    def face(self, corners, places=None, texture: str | None = None, colors="#ffffff", mix: str | None = None) -> None:
        """`corners` are `(x, y, z)`, `places` pixels, and `colors` one for all or one for each."""
        corners = [tuple(round(part * PARTS) / PARTS + 0.0 for part in corner) for corner in corners]
        if not _has_area(corners):
            return
        names = [self.points.setdefault(corner, f"p{len(self.points)}")
                 for corner in corners]
        words = []
        for i, name in enumerate(names):
            parts = [f"{round(places[i][0])},{round(places[i][1])}"] if places else []
            parts += [colors[i]] if not isinstance(colors, str) else []
            words.append(":".join([name, *parts]))
        words += [colors] if isinstance(colors, str) and colors != "#ffffff" else []
        words += [f"texture={texture}"] if texture else []
        words += [f"mix={mix}"] if mix else []
        self.faces.append("face " + " ".join(words))

    def write(self, path: pathlib.Path) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        lines = [f"# {self.about} Made by tools/lawn_art/make.py."]
        lines += [f"smooth {self.smooth}"] if self.smooth else []
        lines += [f"texture {name} {file}" for name, file in self.textures.items()]
        lines += [f"point {name} " + " ".join(f"{part:.8g}" for part in at) for at, name in self.points.items()]
        path.write_text("\n".join(lines + self.faces) + "\n", "utf-8", newline="\n")


def _has_area(corners: list) -> bool:
    """Whether every corner is one: rounding can leave thin faces with none."""
    points = [np.array(corner) for corner in corners]
    count = len(points)
    bends = [np.cross(points[i] - points[i - 1], points[(i + 1) % count] - points[i]) for i in range(count)]
    return all(np.linalg.norm(bend) > 2e-4 for bend in bends)
