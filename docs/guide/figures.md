# Figures from Blender

A [figure](../language.md#figures) is a model in parts that moves. Its file is text, and a short movement is quickly typed. For many of them, pose the
figure in [Blender](https://www.blender.org) instead and export it: the add-on `rivet_figure` writes the `.figure` file and the meshes of all parts.

## Setting it up

You need Blender 5. The add-on is `tools/blender/rivet_figure.zip` in the folder where BitStudio is. From [the source](../../tools/blender/rivet_figure/__init__.py),
make it with `python -m zipfile -c rivet_figure.zip tools/blender/rivet_figure`.

1. In Blender, open **Edit > Preferences > Add-ons**. In the menu at the top right, choose **Install from Disk** and pick the file.
2. Set the **Frame Rate** to 15, in the Output properties. **Each frame is a pose**, and 15 in a second look like the games of the time.

## The bones

- **Each bone is a part**, at most 16. Its head is the joint that the part turns about, and it is on the bone that is its parent.
  `Arm.L` is called `arm_l` in a program.
- A bone that only helps, such as the goal of an arm that reaches for something, is no part. Turn off **Deform** in its Bone properties. Constraints and
  inverse kinematics work: what is written is how the bones stand in the end. Let goals be bones too: an object that moves by itself does so in every movement.
- A bone without a mesh is a place, for what a hand holds.
- The figure looks along `-Y`, at you in the front view (Numpad 1), and then walks along `z` in the game with a yaw of 0. The origin of
  the armature is its place, so put that on the floor. A unit in Blender is one in the game.

## The meshes

**Nothing is bent.** Every part is a closed piece of its own, like a limb of a wooden doll. There are two ways to say what is on which bone:

- An object for each part: select it, then the armature in Pose Mode with its bone active, and press **Ctrl P > Bone**.
- One object with an **Armature** modifier. Each face goes to the bone with the most weight on it. The add-on warns if the corners of a face disagree, as it would
  tear there.

Other modifiers are applied, so half a figure with a **Mirror** is enough. What is hidden is left out.

- **Let a part end where the next one begins.** If one reaches into the other, faces flicker there on a PlayStation, which has no depth buffer. And close both ends, as a joint opens when
  it turns.
- [`rivet models`](checking.md#models) finds edges that are open and faces that go through each other, and tells how much of the figure is drawn in the
  wrong order.
- Some 300 faces are enough for somebody. How they get their colours is [in the reference](../language.md#meshes): from the Base Color of a Principled BSDF, from a
  picture that goes straight into it, or painted, if a Color Attribute goes into it. Nodes in between, such as those that mix or scale, are not written, and you are told so. Pictures have to be files in the folder of the project, and not packed into Blender's.

## The movements

**Each action is a movement** with its name: `Fall Down` is `fall_down`. Make them in the Action editor.

- A movement plays **once** and stays at its end. For one that goes round, such as a walk, turn on **Manual Frame Range** and **Cyclic Animation** in the sidebar (N) of the
  Action editor. The last frame of the range is the first again and is not written, so that nobody halts there.
- Movements that snap and hold, as clay figures do, have keys with **constant** interpolation (T in the Timeline). A pose that is held is written once. With any other interpolation each frame
  is a new one.
- **Give each action a Fake User**, the shield beside its name. Blender forgets actions that nothing uses when it saves.
- A bone of size 0 is a part that is left out from there on, such as an arm that comes off. Other sizes cannot be written. To squash a whole figure, the game
  changes its `size`.
- Move the bones, not the armature itself: what an action does with that is not written. An action whose slot is named after another armature of the file is left out, and you are told so.
- A figure begins with `stand`, or with another movement that you name in the export.

## Writing it

Select the armature, and choose **File > Export > Rivet Figure**. Save it into the folder of your project, say as `models/hero.figure`. The meshes go into
`models/hero`, a file for each part. In the game:

```text
let HERO = figure("models/hero.figure");
```

Do not change the written files by hand, as the next export writes them again. If you want lines of your own, put them into another figure that takes the movements with
`moves models/hero.figure`. A figure of bones without any mesh is good for that too: a whole village can walk by it, if its bones have the same names.

Blender shows warnings at the bottom of its window, and all of them in its Info editor.

## Seeing it move

In BitStudio, a double click on the `.figure` file shows the figure, as the PC draws it. **Detach** its tab, and leave the window open beside Blender: a second after each export
it shows the new one, in the same movement and from the same side.

- The list at the left has all movements, with those of other files. Click one to play it.
- **Drag** to turn the figure, and turn the **wheel** to go nearer. **Look at it** (F) shows all of the movement. The squares of the floor are one unit wide.
- The **space bar** halts, and the left and right **arrow keys** go from pose to pose. The slider goes to any place, and **Speed** shows slowly what is over too soon.
- **Names of the parts** shows where each part turns, and what it is on. A figure that is only bones shows nothing else.
- If something is wrong with the figure or with a mesh, the status bar says what, and the last one that could be read stays.

The light comes from where you look, so that no side is dark. In a game it is that of the level. **File > Open as text** shows the lines of the file.

## Writing many at once

The add-on works without a window too:

```bash
blender --background hero.blend --python tools/blender/rivet_figure/__main__.py -- mygame/models/hero.figure
```

`--first idle` at the end names the movement that it begins with.
