"""Writes the pictures, the models and the levels of `examples/lawn` from the renders."""

import functools
import pathlib

import numpy as np
from PIL import Image

import cards
import inks
import plan
import plots
import reduce
import route
import structures
import yard
from meshes import Mesh
from tracks import PLACES

# Models that the game itself draws, wherever the race is.
CARS = [f"{kind}_{color}" for kind in ("car", "far") for color in ("red", "black", "white", "yellow", "violet", "blue")]
ALWAYS = {*CARS, "wheel", "key", "parcel", "puddle", "tennis"}


def pictures(models: yard.Models, names, game: pathlib.Path) -> None:
    for name in names:
        about = models[name]
        light = np.load(models.renders / f"{name}.npy")
        light[..., :3] *= about["gain"]
        reduce.write(light, tuple(about["size"]), game / f"gfx/{name}.png", clear=about["clear"])


def _panel(game: pathlib.Path) -> None:
    """What darkens the picture behind the results; the game mixes it with it."""
    Image.new("P", (240, 128)).save(game / "gfx/panel.png")


class Composer:
    """What the tracks are put together from: the renders, and what is built of several."""

    def __init__(self, renders: pathlib.Path, game: pathlib.Path):
        self.models, self.game = yard.Models(renders), game
        self.built = {"start": structures.start(self.models), "office_start": structures.start(self.models, "ruler"), "street_start": structures.start(self.models, "no_entry"),
                      "airport_start": structures.start(self.models, "windsock"),
                      **{f"{name}_left": structures.mirrored(self.models, name) for name in ("sign", "note")},
                      **{name: structures.crossed(self.models, name) for name in ("tuft", "daisies", "sunflower")}}
        self.light = functools.cache(lambda name: _light(game / f"gfx/{name}.png"))

    def painted(self, name: str) -> list:
        """The faces of a thing, each with the name of its picture and what of that is on its corners."""
        if name in self.built:
            return self.built[name].painted
        return [(name, [corner[:3] for corner in face], [corner[3:] for corner in face]) for face in self.models[name]["faces"]]

    def mesh(self, name: str) -> None:
        """Writes a thing that is a mesh by itself."""
        mesh = self.built[name].mesh if name in self.built else _model(name, self.models[name])
        mesh.write(self.game / f"models/{name}.mesh")

    def compose(self, place: plan.Place, road: route.Road) -> tuple[list[bool], list]:
        """Writes the level of a track and its meshes. Tells which stops are in the shade, and its plots."""
        buildings = place.buildings(self.models)
        for name, (built, _) in buildings.items():
            built.mesh.write(self.game / f"models/{name}.mesh")
        puts, loose = place.puts(road), place.loose(road) + place.parcel_rows(road)
        for name in {put.what for put in puts + loose} - place.strewn:
            self.mesh(name)
        shadows = yard.Shadows(place, self._shaded(place, buildings, puts))
        sun, shade = ([int(color[at:at + 2], 16) / 255 for at in (1, 3, 5)] for color in (place.light, place.shade))
        flat = cards.Cards(place, self.painted, self.light, sun, shade)
        flat.picture.save(self.game / f"gfx/cards_{place.name}.png", optimize=True)
        folder = self.game / "models" / place.name
        for old in folder.glob("*.mesh"):
            old.unlink()
        parts = (yard.ground(place), yard.road_plots(place, road), shadows.plots(), plots.strewn("things", place, puts, self.painted),
                 plots.strewn("cards", place, puts, flat.faces))
        cut = {part.name: part.write(folder) for part in parts}
        boxes = [yard.around(put) for put in puts if put.solid] + [yard.box(*wall) for wall in place.walls]
        quarters = {f"solids_{name}": mesh for name, mesh in yard.solids(place, boxes).items()}
        for name, mesh in quarters.items():
            mesh.write(folder / f"{name}.mesh")
        yard.write_sky(self.game / "models", place, tuple(a + b for a, b in zip(sun, shade)))
        _level(self.game / f"levels/{place.name}.level", place, puts, loose, sorted(quarters), cut, buildings)
        return [shadows.dark(*at) for at in road.middle], cut["things"]

    def _shaded(self, place, buildings, puts) -> list:
        """The faces of all that throws a shadow, where they are."""
        faces = [face for built, _ in buildings.values() for face in built.faces]
        for put in puts:
            if put.shadow and put.what not in place.flora and not place.is_dark(put.x, put.z):
                at = (put.x, place.high(put), put.z)
                faces += [[[p + q for p, q in zip(plan.turned(corner, put.yaw), at)] for corner in corners]
                          for _, corners, _ in self.painted(put.what)]
        return faces


def write(renders: pathlib.Path, names, game: pathlib.Path) -> None:
    """Makes all that the tool makes for the game, from the renders called `names`."""
    composer = Composer(renders, game)
    pictures(composer.models, names, game)
    _panel(game)
    for name in ALWAYS:
        composer.mesh(name)
    _spot().write(game / "models/spot.mesh")
    roads = [route.Road(place.route) for place in PLACES]
    made = [composer.compose(place, road) for place, road in zip(PLACES, roads)]
    route.write(game / "src/route.rv", roads, [dark for shades, _ in made for dark in shades])
    plots.write_switches(game / "src/plots.rv", [things for _, things in made])


def _model(name: str, about: dict) -> Mesh:
    mesh = Mesh(f"One of the models: {name}.", about["smooth"])
    mesh.texture("skin", f"gfx/{name}.png")
    for face in about["faces"]:
        mesh.face([corner[:3] for corner in face], [corner[3:] for corner in face], "skin")
    return mesh


def _light(path: pathlib.Path) -> np.ndarray:
    """A picture of the game as light, with what is there of it."""
    pixels = np.asarray(Image.open(path).convert("RGBA")) / 255
    return np.dstack((inks.to_linear((pixels[..., :3] * 255).astype(np.uint8)), pixels[..., 3]))


def _spot() -> Mesh:
    """The shadow that a car takes with it, as large as one."""
    mesh = Mesh("The shadow of a car.")
    rows = [(0.55, 1.25), (0.95, 0.95), (0.95, -0.9), (0.55, -1.2)]
    for (near, far) in zip(rows[1:], rows):
        corners = [(-near[0], 0, near[1]), (-far[0], 0, far[1]), (far[0], 0, far[1]), (near[0], 0, near[1])]
        mesh.face(corners, colors="#000000", mix="half")
    return mesh


def _flat(kind: str, name: str, x: float, z: float) -> str:
    """The line for one of the plots. Only the ground carries cars."""
    behind = f" behind={yard.BEHIND[kind]}" if kind in yard.BEHIND else ""
    return f"put {name} {x:g} 0 {z:g}{behind}" + {"ground": "", "things": f" ghost name={name}", "cards": f" ghost name={name}"}.get(kind, " ghost")


def _level(path: pathlib.Path, place, puts, loose, quarters, cut, buildings) -> None:
    puts = [put for put in puts if put.what not in place.strewn]
    names = sorted({put.what for put in puts})
    own = [name for places in cut.values() for name, _, _ in places] + quarters
    sun = " ".join(f"{part:g}" for part in place.sun)
    lines = [f"# {place.title.capitalize()}, made by tools/lawn_art/make.py from tools/lawn_art/{place.name}.py.",
             f"light {sun} {place.light} {place.shade}", f"backdrop {place.backdrop}", "near 60", "",
             *(f"mesh {name} models/{place.name}/{name}.mesh" for name in own),
             *(f"mesh {name} models/{name}.mesh" for name in (*buildings, *names)), "",
             *(_flat(kind, *spot) for kind, spots in cut.items() for spot in spots),
             *(f"put {name} 0 0 0 hidden" for name in quarters),
             *(f"put {name} 0 0 0 behind={behind} ghost" for name, (_, behind) in buildings.items()), ""]
    for put in puts:
        yaw = round(put.yaw % 360 * 65536 / 360) % 65536
        words = [f"put {put.what} {put.x:.2f} {place.high(put):.2f} {put.z:.2f}", f"yaw={yaw}" if yaw else "",
                 f"behind={put.behind:g}" if put.behind else "", "" if put.floor else "ghost"]
        lines.append(" ".join(word for word in words if word))
    lines += ["", *(f"thing {put.what} {put.x:.2f} {place.high(put):.2f} {put.z:.2f}" for put in loose)]
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", "utf-8", newline="\n")
