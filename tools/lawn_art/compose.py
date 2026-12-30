"""Writes the pictures, the models and the level of `examples/lawn` from the renders."""

import functools
import pathlib

import numpy as np
from PIL import Image

import cards
import inks
import placing
import plan
import plots
import reduce
import route
import structures
import yard
from meshes import Mesh

# What is drawn over the scene or on boards, and not on a mesh.
FLAT = {"places", "count", "logo", "chart", "dots", "finish", "last_lap", "wrong_way", "puff", "spark", "items"}
# What only the pieces of buildings are made of.
PIECES = {"wall", "wall_window", "wall_door", "shingles", "barn_wall", "barn_inside", "barn_gate", "tin", "rafters",
          "fence", "banner", "broom", "sky", "grass", "soil", "flags", "gravel", "floor", "track", "chalk", "checks",
          "tuft", "daisies", "sunflower"}
LIGHT, SHADE, BACKDROP = "#f0dcb4", "#8c94ac", "#5a96d2"


def pictures(models: yard.Models, names, game: pathlib.Path) -> None:
    for name in names:
        about = models[name]
        light = np.load(models.renders / f"{name}.npy")
        light[..., :3] *= about["gain"]
        reduce.write(light, tuple(about["size"]), game / f"gfx/{name}.png", clear=about["clear"])


def _panel(game: pathlib.Path) -> None:
    """What darkens the garden behind the results; the game mixes it with the picture."""
    Image.new("P", (240, 128)).save(game / "gfx/panel.png")


def write(renders: pathlib.Path, names, game: pathlib.Path) -> None:
    """Makes all that the tool makes for the game, from the renders called `names`."""
    models, road = yard.Models(renders), placing.Road()
    pictures(models, names, game)
    _panel(game)
    built = {"house": structures.house(models), "barn": structures.barn(models), "fence": structures.fence(models),
             "start": structures.start(models), "sign_left": structures.mirrored(models, "sign"),
             **{name: structures.crossed(models, name) for name in ("tuft", "daisies", "sunflower")}}
    for name in built.keys() - plots.STREWN:
        built[name].mesh.write(game / f"models/{name}.mesh")
    for name in set(names) - FLAT - PIECES - plots.STREWN:
        _model(name, models[name]).write(game / f"models/{name}.mesh")
    _spot().write(game / "models/spot.mesh")
    puts = placing.kerbs(road) + placing.barriers(road) + placing.garden(road)
    shadows = yard.Shadows(_shaded(models, built, puts))
    painted = lambda name: (built[name].painted if name in built else
                            [(name, [corner[:3] for corner in face], [corner[3:] for corner in face]) for face in models[name]["faces"]])
    for old in (game / "models").glob("*_[0-9]*_[0-9]*.mesh"):
        old.unlink()
    sun, shade = ([int(color[at:at + 2], 16) / 255 for at in (1, 3, 5)] for color in (LIGHT, SHADE))
    flat = cards.Cards(painted, functools.cache(lambda name: _light(game / f"gfx/{name}.png")), sun, shade)
    flat.picture.save(game / "gfx/cards.png", optimize=True)
    parts = (yard.ground(), yard.road_plots(road), shadows.plots(), plots.strewn("things", puts, painted),
             plots.strewn("cards", puts, flat.faces))
    cut = {part.name: part.write(game / "models") for part in parts}
    quarters = {f"solids_{name}": mesh for name, mesh in yard.solids(_boxes(puts)).items()}
    for name, mesh in quarters.items():
        mesh.write(game / f"models/{name}.mesh")
    yard.write_sky(game / "models", tuple(a + b for a, b in zip(sun, shade)))
    route.write(game / "src/route.rv", [shadows.dark(*at) for at in road.middle])
    plots.write_switches(game / "src/plots.rv", cut["things"])
    _level(game / "levels/garden.level", puts, placing.loose(road), sorted(quarters), cut)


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


def _shaded(models, built, puts) -> list:
    """The faces of all that throws a shadow, where they are."""
    faces = [*built["house"].faces, *built["barn"].faces, *built["fence"].faces]
    for put in puts:
        if put.shadow and put.what not in plots.FLORA and not plan.inside(plan.BARN, put.x, put.z):
            own = built[put.what].faces if put.what in built else models[put.what]["faces"]
            faces += [[[p + q for p, q in zip(plan.turned(corner[:3], put.yaw), (put.x, put.high, put.z))]
                       for corner in face] for face in own]
    return faces


def _boxes(puts) -> list:
    """What stops cars: things, the walls of the buildings, and the fence from inside."""
    x0, z0, x1, z1 = plan.BARN
    thick = 0.6
    walls = [plan.HOUSE, (x0, z1 - thick, x1, z1), (x1 - thick, z0, x1, z1),
             (x0, z0, x0 + 18, z0 + thick), (x0 + 30, z0, x1, z0 + thick),
             (x0, z0, x0 + thick, z1 - 22), (x0, z1 - 10, x0 + thick, z1),
             (-90, -74, 90, -71.5), (-90, 71.5, 90, 74), (-90, -74, -87.5, 74), (87.5, -74, 90, 74)]
    return [yard.around(put) for put in puts if put.solid] + [yard.box(*wall) for wall in walls]


def _flat(kind: str, name: str, x: float, z: float) -> str:
    """The line for one of the plots. Only the ground carries cars."""
    behind = f" behind={yard.BEHIND[kind]}" if kind in yard.BEHIND else ""
    return f"put {name} {x:g} 0 {z:g}{behind}" + {"ground": "", "things": f" ghost name={name}", "cards": f" ghost name={name}"}.get(kind, " ghost")


def _level(path: pathlib.Path, puts, loose, quarters, cut) -> None:
    puts = [put for put in puts if put.what not in plots.STREWN]
    names = sorted({put.what for put in puts})
    cut_names = [name for places in cut.values() for name, _, _ in places]
    sun = " ".join(f"{part:g}" for part in plan.SUN)
    lines = ["# The garden, made by tools/lawn_art/make.py from tools/lawn_art/placing.py.",
             f"light {sun} {LIGHT} {SHADE}", f"backdrop {BACKDROP}", "near 60", "",
             *(f"mesh {name} models/{name}.mesh" for name in (*cut_names, *quarters, "house", "barn", "fence", *names)), "",
             *(_flat(kind, *place) for kind, places in cut.items() for place in places),
             *(f"put {name} 0 0 0 hidden" for name in quarters),
             "put house 0 0 0 behind=1 ghost", "put barn 0 0 0 behind=1 ghost", "put fence 0 0 0 behind=2 ghost", ""]
    for put in puts:
        yaw = round(put.yaw % 360 * 65536 / 360) % 65536
        words = [f"put {put.what} {put.x:.2f} {put.high:.2f} {put.z:.2f}", f"yaw={yaw}" if yaw else "",
                 f"behind={put.behind:g}" if put.behind else "", "" if put.what == "ramp" else "ghost"]
        lines.append(" ".join(word for word in words if word))
    lines += ["", *(f"thing {put.what} {put.x:.2f} {put.high:.2f} {put.z:.2f}" for put in loose)]
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", "utf-8", newline="\n")
