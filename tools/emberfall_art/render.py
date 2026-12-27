"""Renders the models of Emberfall. Blender runs this: see `make.py`.

Arguments after `--`: the folder for the renders, then the names of those to make.
"""

import functools
import math
import pathlib
import sys

import bpy
from mathutils import Matrix, Vector

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "clay")]

import ballscape  # noqa: E402
import beasts  # noqa: E402
import chill  # noqa: E402
import crags  # noqa: E402
import critters  # noqa: E402
import depths  # noqa: E402
import dress_hand  # noqa: E402
import dress_peaks  # noqa: E402
import flotsam  # noqa: E402
import frost  # noqa: E402
import frostscape  # noqa: E402
import giants  # noqa: E402
import gleaming  # noqa: E402
import grotto  # noqa: E402
import ground  # noqa: E402
import hatted  # noqa: E402
import hulls  # noqa: E402
import icescape  # noqa: E402
import icework  # noqa: E402
import keep  # noqa: E402
import lastscape  # noqa: E402
import land  # noqa: E402
import lightscape  # noqa: E402
import logo  # noqa: E402
import machines  # noqa: E402
import mirrors  # noqa: E402
import night  # noqa: E402
import nightscape  # noqa: E402
import panes  # noqa: E402
import pitscape  # noqa: E402
import pavement  # noqa: E402
import pitwork  # noqa: E402
import plaza  # noqa: E402
import ride  # noqa: E402
import rime  # noqa: E402
import room  # noqa: E402
import saloon  # noqa: E402
import ship  # noqa: E402
import smelter  # noqa: E402
import space  # noqa: E402
import streets  # noqa: E402
import studio  # noqa: E402
import swatch  # noqa: E402
import terrace  # noqa: E402
import treasure  # noqa: E402
import vistas  # noqa: E402
import wayside  # noqa: E402
import yard  # noqa: E402
from costumes import dress  # noqa: E402
# After `costumes`, whose parts it uses.
import dress_tower  # noqa: E402
import dress_last  # noqa: E402
from solids import UNIT  # noqa: E402
from space import (CAMP, CAMPER_AT, FIGHT, FIGHTER, FIGHTER_AT, GUEST, HORIZON, LENT, LOGO, LOGO_HIGH,  # noqa: E402
                   LOGO_TOP, MONSTERS, PEOPLE_SQUASH, PROPS, RIDE, SAMPLES, SCENE, SCENE_SQUASH,
                   SHADOW_SUN, SIDEWAYS, SQUASH, SUN, SURFACES, THINGS, WALK, WALKER, WALKER_AT)

MODELS = {**yard.THINGS, **room.THINGS, **land.THINGS, **grotto.THINGS, **keep.THINGS, **crags.THINGS, **frost.THINGS,
          **streets.THINGS, **plaza.THINGS, **panes.THINGS, **terrace.THINGS, **mirrors.THINGS, **wayside.THINGS,
          **hulls.THINGS, **flotsam.THINGS, **saloon.THINGS,
          **smelter.THINGS, **pitwork.THINGS,
          **rime.THINGS, **ship.THINGS, **icework.THINGS}
FILLED = {**room.SURFACES, **land.SURFACES, **grotto.SURFACES, **keep.SURFACES, **frost.SURFACES,
          "village_ground": functools.partial(ground.land, "village"),
          "green_ground": functools.partial(ground.land, "green"),
          "road_ground": functools.partial(ground.land, "road"),
          "mountains_ground": functools.partial(ground.land, "mountains"), **crags.SURFACES, **terrace.SURFACES,
          **wayside.SURFACES, **hulls.SURFACES, **saloon.SURFACES, **smelter.SURFACES, **pitwork.SURFACES, **rime.SURFACES,
          **icework.SURFACES, **plaza.SURFACES,
          "mine_rim": functools.partial(ground.rock, "mine")}
SIZES = {**SURFACES, pavement.SHEET: pavement.size(), **{name: swatch.size(area) for name, area in swatch.SHEETS.items()}}
VISTAS = {**vistas.SCENES, **depths.SCENES, **night.SCENES, **frostscape.SCENES, **lightscape.SCENES, **pitscape.SCENES, **ballscape.SCENES,
          **icescape.SCENES, **lastscape.SCENES,
          **nightscape.SCENES}
BODIES = {**beasts.BODIES, **giants.BODIES, **dress_peaks.BODIES, **dress_hand.BODIES, **chill.BODIES,
          **critters.BODIES, **gleaming.BODIES, **machines.BODIES, **ride.BODIES, **hatted.BODIES, **dress_tower.BODIES, **dress_last.BODIES}
SMALL = {**treasure.PROPS, **machines.PROPS}


def shoot(scene, size, at, path, squash=SQUASH, clear=True):
    """Renders with a camera of Emberfall: see `studio.shoot`."""
    studio.shoot(scene, size, at, path, squash, SAMPLES, clear)


def pivot():
    """An empty that all models hang on."""
    made = bpy.data.objects.new("pivot", None)
    bpy.context.collection.objects.link(made)
    for part in bpy.context.scene.collection.objects:
        if part.parent is None and part.type in ("MESH", "EMPTY") and part is not made:
            part.parent = made
    return made


# How far somebody who lies on their back is turned towards us, and where the feet are.
ROLL, FEET = 42, (-15, 0, 5)


def lay_down():
    """Turns the figure onto its back, with the head to the right."""
    lying = Matrix(((0, 0, 1), (-1, 0, 0), (0, -1, 0))).to_4x4()
    place = Matrix.Translation(Vector(FEET) / UNIT)
    pivot().matrix_world = place @ Matrix.Rotation(math.radians(ROLL), 4, "X") @ lying


def new_scene():
    """An empty scene with the light of Emberfall. A pixel of the game has the mean of
    many of a render, so each of those may be rough."""
    scene = studio.new_scene(SUN)
    scene.cycles.samples = 8
    return scene


def light_and_looks(scene, size, at, out, name, squash):
    """Renders a scene in white clay for its light, and once more as the numbers of
    the materials."""
    clay = studio.material("clay", (0.8, 0.8, 0.8), 0.5)
    layer = scene.view_layers[0]
    layer.material_override = clay
    plane = studio.floor((0.45, 0.45, 0.40))
    # Or the lit sides would all be white, and have no highlights.
    scene.view_settings.exposure = -0.7
    shoot(scene, size, at, out / f"{name}.png", squash)
    layer.material_override = None
    bpy.data.objects.remove(plane)
    scene.cycles.samples = 1
    scene.cycles.filter_width = 0.01
    scene.view_settings.view_transform, scene.view_settings.exposure = "Raw", 0
    shoot(scene, size, at, out / f"{name}-looks.png", squash)


def person(name, out):
    """One picture of somebody."""
    who, what = name.split("-")
    scene = new_scene()
    if what in WALK:
        turn, pose = WALK[what]
        dress(who, pose)
        size, at = WALKER, WALKER_AT
    elif what in FIGHT:
        dress(who, what, armed=True, eyes=what != "fallen")
        turn, size, at = SIDEWAYS, FIGHTER, FIGHTER_AT
    else:
        seat = LENT if who == GUEST else who
        turn = next(turn for sitter, turn, _ in CAMP if sitter == seat)
        dress(who, "sit", eyes=what != "nod", nods=what == "nod")
        size, at = WALKER, CAMPER_AT
    if what == "fallen":
        lay_down()
    else:
        pivot().rotation_euler.z = -math.radians(turn)
    light_and_looks(scene, size, at, out, name, PEOPLE_SQUASH)


def monster(name, out):
    """Somebody whom one fights."""
    size, at, turn = {**MONSTERS, **RIDE}[name]
    scene = new_scene()
    BODIES[name]()
    pivot().rotation_euler.z = -math.radians(turn)
    light_and_looks(scene, size, at, out, name, PEOPLE_SQUASH)


def prop(name, out):
    """Something small that is a sprite."""
    size, at = PROPS[name]
    scene = new_scene()
    SMALL[name]()
    light_and_looks(scene, size, at, out, name, SQUASH)


def thing(name, out):
    """Renders a thing, and the shadow that it throws on a white ground."""
    size, at = THINGS[name]
    scene = new_scene()
    MODELS[name]()
    parts = [part for part in scene.collection.objects if part.type == "MESH"]
    plane = studio.floor((0.12, 0.25, 0.05))
    shoot(scene, size, at, out / f"{name}.png")
    plane.data.materials[0] = studio.material("white", (0.5, 0.5, 0.5), 1.0)
    plane.visible_camera = True
    studio.aim(SHADOW_SUN)
    for part in parts:
        part.visible_camera = False
    shoot(scene, size, at, out / f"{name}-shadow.png", clear=False)


def surface(name, out):
    """Renders something that fills its picture."""
    size = SIZES[name]
    scene = new_scene()
    # Gaps show something dark, and not the sky.
    studio.floor((0.02, 0.01, 0.012)).visible_camera = True
    bpy.context.object.location.z = -2
    FILLED[name]()
    shoot(scene, size, (size[0] // 2, size[1] // 2), out / f"{name}.png", clear=False)
    if name in swatch.SHEETS:
        swatch.note(name, out)
    if name == pavement.SHEET:
        pavement.note(out)


def title_name(name, out):
    """Renders the name of the game, or the words at its end."""
    scene = new_scene()
    logo.logo(*space.WORDS[name])
    light_and_looks(scene, LOGO, (LOGO[0] // 2, LOGO_TOP + LOGO_HIGH), out, name, 0.0)


def scene_of(name, out):
    """Renders a whole scene."""
    scene = new_scene()
    VISTAS[name]()
    shoot(scene, SCENE, (0, HORIZON), out / f"{name}.png", SCENE_SQUASH, clear=False)


def maker(name):
    """The function that renders what is called so."""
    for known, make in ((THINGS, thing), (FILLED, surface), ({**MONSTERS, **RIDE}, monster), (PROPS, prop),
                        (VISTAS, scene_of), (space.WORDS, title_name)):
        if name in known:
            return make
    return person


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    out = pathlib.Path(arguments[0])
    for name in arguments[1:]:
        maker(name)(name, out)


if __name__ == "__main__":
    main()
