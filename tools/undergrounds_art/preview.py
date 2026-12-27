"""Puts rooms and figures into small 3D projects, and takes their pictures with `rivet test`.

So every picture is drawn by Rivet3D itself, with 320x240 pixels, 15-bit colour and sorted
faces. The light is worked out here and written into the corners, as Rivet3D has one light and
lights whole faces. See `docs/undergrounds/engine.md`.
"""

import json
import math
import pathlib
import subprocess

import numpy as np
from PIL import Image

from inks import GLOWS, colours
from rooms import FLOOR, WALL, WIDE, Room
from solid import LARGE, Face, Lamp, Light, meshes, turned

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
WORK = ROOT / "target/undergrounds"
SHADE = "shadow"
# The most that Rivet3D sorts something behind where it is, in its units.
BEHIND = 15.0


def few_colours(picture: Image.Image, size: tuple) -> Image.Image:
    """A render as a texture of 15 colours."""
    small = picture.convert("RGB").resize(size, Image.LANCZOS)
    return small.quantize(15, method=Image.Quantize.MAXCOVERAGE, dither=Image.Dither.NONE).convert("RGB")


def size_of(name: str) -> tuple:
    """The size of a texture, by what it lies on."""
    return WIDE, FLOOR if name.endswith("floor") or name == "water" else WALL


def flame_frames() -> Image.Image:
    """Four frames of a flame."""
    sheet = Image.new("RGBA", (24 * 4, 32))
    inks = ((255, 252, 224), (255, 216, 88), (250, 130, 32), (190, 44, 30))
    for frame in range(4):
        for y in range(32):
            for x in range(24):
                up = (31 - y) / 31
                sway = math.sin(up * 5 + frame * math.pi / 2) * 2.6 * up
                wide = 9.5 * (1 - up) ** 0.75 * min(1.0, up * 5 + 0.45)
                off = abs(x - 11.5 - sway) / max(wide, 0.01)
                if off < 1:
                    heat = min(3, int((off ** 1.5 + up * 0.75) * 2.7))
                    sheet.putpixel((frame * 24 + x, y), inks[heat] + (255,))
    return sheet


def shadow() -> Image.Image:
    """A round shadow of every second pixel, as nothing is see-through yet."""
    picture = Image.new("RGBA", (32, 32))
    for y in range(32):
        for x in range(32):
            far = math.hypot(x - 15.5, y - 15.5) / 15.5
            if far < 0.62 and (x + y) % 2 == 0 or far < 0.98 and x % 2 == 0 and y % 2 == 0:
                picture.putpixel((x, y), (10, 8, 14, 255))
    return picture


class Studio:
    """The textures and figures that all pictures share."""

    def __init__(self, renders: pathlib.Path, figures: pathlib.Path, looks: dict):
        self.colours = colours(looks)
        self.figures = json.loads(figures.read_text())
        self.textures = {path.stem: few_colours(Image.open(path), size_of(path.stem)) for path in renders.glob("*.png")}
        self.textures |= {"flame": flame_frames(), SHADE: shadow()}

    def figure(self, name, at, yaw, size=1.0) -> list[Face]:
        """Somebody who stands at a place; 0 looks to the camera."""
        faces = []
        for look, corners, normals in self.figures[name]["faces"]:
            faces.append(Face([np.array(c) for c in corners], [np.array(n) for n in normals],
                              color=self.colours[look], glows=look in GLOWS))
        return turned(faces, yaw, at, size)

    def cast(self, at, wide=0.5) -> Face:
        """The shadow below somebody."""
        x, y, z = at
        corners = [(x - wide, y + 0.03, z + wide * 0.8), (x + wide, y + 0.03, z + wide * 0.8),
                   (x + wide, y + 0.03, z - wide * 0.8), (x - wide, y + 0.03, z - wide * 0.8)]
        return Face([np.array(c) for c in corners], [np.array((0, 1.0, 0))] * 4, texture=SHADE,
                    places=[(0, 0), (31, 0), (31, 31), (0, 31)], glows=True)


def project(name: str, studio: Studio, groups: list, flames: list, camera: dict, texts=(), extra="") -> pathlib.Path:
    """Writes a project that shows `groups`, each a (list of mesh texts, behind)."""
    folder = WORK / name
    for part in ("src", "gfx", "models"):
        (folder / part).mkdir(parents=True, exist_ok=True)
    for texture, picture in studio.textures.items():
        picture.save(folder / "gfx" / f"{texture}.png")
    declared, drawn = [], []
    for number, (files, behind) in enumerate(groups):
        for part, text in enumerate(files):
            mesh = f"M{number}_{part}"
            (folder / f"models/{mesh.lower()}.mesh").write_text(text)
            declared.append(f'let {mesh} = mesh("models/{mesh.lower()}.mesh");')
            drawn.append(f"    spawn(Pos {{ at: vec(0.0, 0.0, 0.0) }}, Model {{ mesh: {mesh}, behind: {min(BEHIND, behind * LARGE):.1f} }});")
    for i, (x, y, z) in enumerate(flames):
        drawn.append(f"    spawn(Pos {{ at: vec({x * LARGE:.2f}, {y * LARGE:.2f}, {z * LARGE:.2f}) }}, Board {{ texture: FLAME, size: {0.95 * LARGE}, frame: {i % 4} }});")
    x, y, z = (part * LARGE for part in camera["at"])
    lines = [f'    screen.text({tx}, {ty}, "{text}");' for tx, ty, text in texts]
    source = "\n".join([
        *declared, 'let FLAME = texture("gfx/flame.png", 24, 32);', "", "on start {",
        f"    space.lens({camera['lens']});", f"    camera.at = vec({x:.3f}, {y:.3f}, {z:.3f});",
        f"    camera.pitch = {round(camera['pitch'] / 360 * 65536)};", extra, *drawn, "}", "",
        "system words {", *lines, "}", ""])
    (folder / "src/main.rv").write_text(source)
    (folder / "rivet.toml").write_text(f'title = "{name}"\nkind = "3d"\nentities = 64\nrate = 30\n')
    return folder


def above(x, z, pitch=50.0, far=18.0, lens=440) -> dict:
    """The camera of the game: always from the south, at the same height."""
    angle = math.radians(pitch)
    return {"at": (x, math.sin(angle) * far, z - math.cos(angle) * far), "pitch": pitch, "lens": lens}


def shoot(folder: pathlib.Path, target="pc") -> Image.Image:
    """The picture of a project after some frames."""
    rivet = next(path for path in (ROOT / "target/release").glob("rivet*") if path.stem == "rivet" and path.suffix in ("", ".exe"))
    out = folder / f"{target}.png"
    subprocess.run([rivet, "test", folder, "--target", target, "--frames", "12", "--shot", f"10:{out}"], check=True)
    return Image.open(out).convert("RGB")


def cost(faces: list, camera: dict) -> dict:
    """What a PlayStation would take for a scene, by the table in `docs/ps1-hardware.md`: cycles of
    the processor, and words of the list for the drawing chip. Calculated, not measured. All meshes here but the shadows have more
    than 98 points, for which each face takes 40 cycles more, seen or not."""
    eye = np.array(camera["at"])
    cycles = words = seen = 0
    for one in faces:
        away = (eye - one.corners[0]) @ np.cross(one.corners[1] - one.corners[0], one.corners[2] - one.corners[0])
        count = len(one.corners)
        if away <= 0:
            cycles += 45
            continue
        seen += 1
        cycles += {(3, False): 165, (3, True): 175, (4, False): 185, (4, True): 205}[count, one.texture is not None]
        words += 1 + count * (3 if one.texture else 2)
    points = len({tuple(np.round(corner, 3)) for one in faces for corner in one.corners})
    return {"faces": len(faces), "seen": seen, "points": points, "cycles": cycles + points * 35 + len(faces) * 40, "words": words}


def room_picture(studio, name, plan, kit, light, folk, focus, texts=(), target="pc", more=(), pitch=50.0, far=18.0):
    """A room with everybody in it. `folk` has (figure, x, z, yaw, size); places are cells."""
    room = Room(plan, kit)
    lamps = [*room.lamps, *more]
    for who, x, z, *_ in folk:
        if who.startswith("mercenary") and who != "mercenary_carries":
            lamps.append(Lamp((x - 0.2, 1.3, z - 0.9), (1.7, 1.05, 0.5), 5.0))
    lit = Light(light.sky, light.ground, light.sun, light.way, tuple(lamps))
    figures, shadows = [], []
    for who, x, z, yaw, size in folk:
        height = 0.9 if who == "bat" else 0.0
        figures += studio.figure(who, (x, height, z), yaw, size * 1.12)
        shadows.append(studio.cast((x, 0, z), 0.52 * (size if who != "warden" else 2.1)))
    groups = [(meshes(room.floor, lit), 6.0), (meshes(shadows, lit), 3.0), (meshes(room.walls, lit), 0.0),
              (meshes(room.things, lit), 0.0), (meshes(figures, lit), 0.0)]
    folder = project(name, studio, [group for group in groups if group[0]], room.flames, above(*focus, pitch, far), texts)
    everything = [*room.floor, *shadows, *room.walls, *room.things, *figures]
    return shoot(folder, target), cost(everything, above(*focus, pitch, far))
