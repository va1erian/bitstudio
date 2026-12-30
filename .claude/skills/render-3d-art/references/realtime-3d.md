# Models for 3D projects

In a project with `kind = "3d"` the console draws the faces itself. The same solids of `tools/clay` are used, but coarser, and Blender writes meshes and
textures in place of sprites. The reference is `docs/language.md` ("Meshes", "Figures"), and `docs/guide/figures.md` for figures from Blender.

## Which way

| What | How | Example |
|---|---|---|
| Boxes, grounds, walls, simple props | a Python script that writes `.mesh` text, without Blender | `tools/draw_yard.py`, `tools/draw_keeper.py` |
| Things and buildings with fine detail | built fine and with few faces, and the first baked onto the second | `tools/lawn_art`, below |
| Walls and floors with fine detail | stones modelled and rendered from straight above, used as a texture | `tools/undergrounds_art/textures.py` |
| People, cars, whatever has parts that move | an armature in Blender, written by the add-on as a `.figure` | below |
| Titles, screens between levels | a whole render of 320x240 | `tools/undergrounds_art/posters.py` |

## Limits

- A mesh has at most 1024 points and 2048 faces, **but some hundred are a lot**: about 300 for a hero, 200 for a foe, 20 to 60 for a prop.
  A `lump` has 320 as it is, 80 with `detail=2` and 20 with `detail=1`. Take few `sides`, and `bevel=0`, as a bevel multiplies the faces of a box.
- Textures are 32x32 or 64x64 with at most 16 colours. **They do not repeat on a face**: cut the face where they should.
- A figure has at most 16 parts, 64 movements and 128 poses in a movement.
- **There is no depth buffer** on a PlayStation. Whole faces are drawn from far to near. So every part is closed, nothing goes through anything, eyes and stripes
  are faces *in* the skin and not things on top of it, and faces are about the same size.

## A figure from code

Build a part from `solids`, make one skin of them, hang it on a bone, key a pose, save, and export without a window. A figure without any
action is refused, so a thing that never moves needs one key too:

```python
import sys

import bpy

sys.path[:0] = ["tools/clay", "tools/undergrounds_art"]
import skin  # noqa: E402
from solids import box, material  # noqa: E402


def one_skin(name, solids):
    """The solids as one closed object, without what lies inside."""
    mesh, looks = skin.union(solids)
    skin.thin(mesh, skin.NEAR)
    data = bpy.data.meshes.new(name)
    mesh.to_mesh(data)
    for look in looks:
        data.materials.append(bpy.data.materials[look])
    for solid in solids:
        bpy.data.objects.remove(solid)
    made = bpy.data.objects.new(name, data)
    bpy.context.collection.objects.link(made)
    return made


bpy.ops.wm.read_factory_settings(use_empty=True)
red, dark = material("red", (0.72, 0.045, 0.05)), material("dark", (0.02, 0.02, 0.03))
# The upper box reaches a little into the lower one, or the two would not become one.
body = one_skin("body", [box(red, (12, 26, 6), (0, 0, 6), bevel=0),
                         box(dark, (9, 11, 6), (0, 2, 11), bevel=0, top=(0.8, 0.7))])
rig = bpy.data.objects.new("rig", bpy.data.armatures.new("rig"))
bpy.context.collection.objects.link(rig)
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")
bone = rig.data.edit_bones.new("body")
bone.head, bone.tail = (0, 0, 0), (0, 0, 0.5)
bpy.ops.object.mode_set(mode="OBJECT")
bpy.context.view_layer.update()
# It stays where it is, as with Ctrl P > Bone.
stands = body.matrix_world.copy()
body.parent, body.parent_type, body.parent_bone = rig, "BONE", "body"
body.matrix_world = stands
rig.animation_data_create().action = bpy.data.actions.new("stand")
rig.animation_data.action.use_fake_user = True
rig.pose.bones["body"].keyframe_insert("location", frame=1)
bpy.ops.wm.save_as_mainfile(filepath=sys.argv[sys.argv.index("--") + 1])
```

```bash
"${BLENDER:-blender}" --background --python car.py -- /tmp/car.blend
"${BLENDER:-blender}" --background /tmp/car.blend --python tools/blender/rivet_figure/__main__.py -- mygame/models/car.figure
rivet models mygame --most 3
```

- **Scale:** the exporter writes a unit of Blender as one of the game, and `solids` has 16 pixels in a unit. This car is 1.6 units long.
- **Forward is `-Y` in Blender** and becomes `z` in the game. People of `rig.py` look that way already. The cars of Clay Rally look along `x`, so turn them first.
- Each bone that deforms is a part, and each action a movement. Set 15 frames in a second: each frame is a pose, and nothing glides.
- Wheels that turn, doors and turrets are bones of their own, with the bone's head on the axis.

## One closed skin

Solids that only touch or are pushed into each other are drawn in the wrong order: the two boxes above as they are have 11% wrong, and as one skin 0.1%.
`one_skin` uses `tools/undergrounds_art/skin.py`, and `figures.py` beside it does so with Emberfall's people. Do it for each part by itself, and let a part end where the next one begins.

`rivet models` names open edges and faces that go through each other, and says how much is drawn in the wrong order from 16 sides. Aim for under 3%.

## Fine models on few faces

Lawn Rally builds each part twice (`tools/lawn_art/kit.py`): round and bevelled for the picture, and with few corners for the game. `bake.py` has Cycles
bake the first onto the second. Its 186 models take some minutes.

- **Only light from the sky is baked**, so that a thing is dark where it touches another. The sun is the game's, as things turn in it.
- 8 samples are enough at 4 times the size of the texture, as each pixel of the game is then the mean of 16.
- **Black spots** mean that the rays do not reach the fine model. `bake.py` takes a `cage_extrusion` of 0.3 of half the longest side, at most 0.6 units, and rays three times as long. That is for
  solid things. Where parts stand far off the few faces, as on a sheet of grass, set `model.deep` to at least that distance.
- `unwrap.py` packs the pieces on whole pixels by itself. Blender's packing leaves much of a small texture empty.
- What nobody can see is taken away before (`drop_hidden`), so that it takes no room on the texture.

```bash
pip install bpy==5.3.1 numpy pillow shapely          # Python 3.13
python tools/lawn_art/make.py                        # bakes and composes; needs no program Blender and no stand-in
python tools/lawn_art/make.py --compose              # after a change of where things stand, as in garden.py
```

## A whole place

- **Many small meshes cost a PlayStation more than their faces.** 245 flowers, pots and tyres were each a mesh. Now all that is on a plot of 24 by 24 units is one
  (`tools/lawn_art/plots.py`).
- **Cut what is large into plots too**, 48 units wide: ground, road, shadows. All points of a mesh are worked out for each picture, also of the part behind the camera.
- Switch off small things that are far away.
- **One colour for a face takes less room** in the list of faces than one for each corner. Use corners where the light has to change within the face.
- **What the list has no room for is left out without an error.** A PlayStation's ends at 1,638 textured faces of four corners (`docs/ps1-hardware.md`). Test it: look from many places in all directions, not only along the way that one drives, and
  assert that `machine.lacks().faces` is false, as `crates/rivet-project/tests/lawn.rs` does. **Run that with `Target::Pc3d`**: only the PC can tell, and on a console it is always false.
- **Walls that are only there to be touched** need the right winding: one that faces the other way lets everybody through. Drive into them from each side.

## Textures and light

- **A texel for a pixel.** Work out how large a face is on the screen where it is mostly seen, and render at that size. Larger textures shimmer.
- **Render textures with soft light and no direction.** Lamps, corners in the shade and the colour of a place come from the colours at the corners of the faces, for
  the ground as for the figures.
- A pattern that repeats is built three times beside and above itself, and the middle is taken.
- Reduce to 15 colours without dither (`few_colours` in `tools/undergrounds_art/preview.py`).
- Figures take calm colours without a texture. Detail belongs to the ground. The two fit together only if their colours come from one list.
