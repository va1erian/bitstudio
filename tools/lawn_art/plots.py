"""Cuts the garden into plots. What is out of sight takes a console no time, and what is small
takes it less when many of it are one mesh."""

import math

import plan
from meshes import Mesh
from plan import turned

# How long the sides of a plot are, for the ground and for what is on it.
WIDE, SMALL = 48, 24
# What only stands there, and is one mesh with all of it that is on the same plot.
ROWS = {"hedge", "tyres", "bale", "bush", "pot", "sunflower", "sign", "sign_left", "wagon", "table", "laundry",
        "kennel", "pool"}
# That which nobody misses from afar, so that it is not drawn there. It throws no shadow either.
FLORA = {"tuft", "daisies", "cabbage", "pumpkin", "border", "blocks", "mushrooms", "gnome", "bin", "watering_can", "ball"}
STREWN = ROWS | FLORA


def plot(x: float, z: float, side: int) -> tuple[int, int]:
    """The plot of a place, counted from the southwest."""
    return math.floor((x + plan.EAST) / side), math.floor((z + plan.NORTH) / side)


def middle(at: tuple[int, int], side: int) -> tuple[float, float]:
    return at[0] * side + side / 2 - plan.EAST, at[1] * side + side / 2 - plan.NORTH


class Plots:
    """Meshes of one kind, one for each plot that has any of it."""

    def __init__(self, name: str, about: str, side: int):
        self.name, self.about, self.side = name, about, side
        self.meshes: dict[tuple[int, int], Mesh] = {}

    def face(self, at, corners, places=None, texture=None, **rest) -> None:
        """A face of what stands at `at`, an `x` and a `z`; its corners are places in the garden."""
        where = plot(*at, self.side)
        mesh = self.meshes.setdefault(where, Mesh(self.about))
        x0, z0 = middle(where, self.side)
        if texture:
            mesh.texture(texture, f"gfx/{texture}.png")
        mesh.face([(x - x0, y, z - z0) for x, y, z in corners], places, texture, **rest)

    def write(self, folder) -> list[tuple[str, float, float]]:
        """Writes them, and tells their names and where they belong."""
        found = []
        for where, mesh in sorted(self.meshes.items()):
            name = f"{self.name}_{where[0]}_{where[1]}"
            mesh.write(folder / f"{name}.mesh")
            found.append((name, *middle(where, self.side)))
        return found


def strewn(kind: str, puts, faces_of) -> Plots:
    """What there is of `STREWN`. `faces_of` gives the faces of a model by its name."""
    found = Plots(kind, "What stands on a plot of the garden.", SMALL)
    for put in puts:
        if put.what in STREWN:
            for name, corners, places in faces_of(put.what):
                moved = [turned(corner, put.yaw) for corner in corners]
                found.face((put.x, put.z), [(put.x + x, put.high + y, put.z + z) for x, y, z in moved], places, name)
    return found


def write_switches(path, things) -> None:
    """Writes the part of the game that shows a plot with what stands there or with flat pictures
    of it: the names of the plots, and where they are."""
    lines = ["// The plots of the garden, to change what is far away. Made by tools/lawn_art/make.py.", "",
             f"let PLOTS: u16 = {len(things)};",
             f"let PLOT_X: [fix; PLOTS] = [{', '.join(f'{x:.1f}' for _, x, _ in things)}];",
             f"let PLOT_Z: [fix; PLOTS] = [{', '.join(f'{z:.1f}' for _, _, z in things)}];", "",
             "// Shows what stands on a plot, or flat pictures of it.",
             "fn show_plot(room: u8, plot: u16, is_near: bool, is_far: bool) {",
             *_switched([name for name, _, _ in things], "is_near"),
             *_switched([name.replace("things", "cards") for name, _, _ in things], "is_far"), "}"]
    path.write_text("\n".join(lines) + "\n", "utf-8", newline="\n")


def _switched(names: list[str], when: str) -> list[str]:
    """The names have to be in the program, one by one."""
    return ["    match plot {", *(f'        {i} => space.switch(room, "{name}", {when}),' for i, name in enumerate(names)),
            "        _ => {}", "    }"]
