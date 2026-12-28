# How it looks and sounds

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · [Missions](missions.md) · **Presentation** · [Engine](engine.md) · [Production](production.md) · [Reviews](reviews.md)

**In one sentence:** Emberfall's clay figures, carved from few faces, on floors that are photographs of Emberfall's clay.

## Two kinds of picture that must look like one

| | Made | Why it fits |
|---|---|---|
| **Floors, walls, doors** | rendered in Blender from modelled stones, with soft light, and used as textures | they carry the fine detail: joints, moss, nails |
| **People, foes, things that move** | few faces, a colour for each corner, no texture | large calm areas, as Emberfall's figures have |
| **The desk, title, last pictures** | whole renders, 320x240 | nobody moves there, so everything can be fine |

They mix well only if three rules are kept. All three were *tried*, and each was wrong in the first pictures:

1. **A texel for a pixel.** The camera never comes closer, so a cell is about 24 pixels wide in the middle of the picture, 32 at its lower edge and 20 at the upper one (*calculated*), a floor of 2 by 2 cells 48x36, and a wall 48x40. The renders are made at just that size.
   With larger ones planks flickered and joints broke.
2. **The same light.** The renders have only soft light, without a direction. Lamps, shadow in corners and the colour of a region come from the corners of the faces, for
   floors as for figures.
3. **The same colours.** Figures take theirs from Emberfall's list (`LOOKS`), with the mercenary's four added.

## The figures

![The mercenary, people, beasts, large ones](people.png)

*Figures as Rivet3D draws them. The top left ones are the mercenary: standing, walking, striking, carrying. The one in green is Emberfall's Finn, who is not in this game: he stands
in for the people of Saltmere, who have no model yet.*

They are not new models. Emberfall's people are [built by code](../../tools/undergrounds_art/figures.py) out of balls, cones and boxes. The same code runs with coarser solids, and
the solids become **one closed skin**. So both games have the same Vail, and one who is made for Emberfall can come along.

These come straight from a program, with 390 to 1,300 faces. For the game, each is cleaned by hand:

| | Faces | |
|---|---|---|
| Hero, guests | about 300 | seen all the time |
| Foes | about 200 | up to four at once |
| Warden, golem | about 350 | alone |
| Things to carry or throw | 20 to 60 | |

**What every model has to pass** before it is taken, as the first pictures failed at it:

- **It is closed.** Every edge belongs to two faces. Open edges are holes, and are seen as dark specks.
- **Nothing goes through anything.** A fringe that is pushed into a forehead [flickers](engine.md#faces-in-the-right-order), and no order of drawing helps.
- **Eyes belong to the face.** In the pictures they still fight with the skin behind them, as each eye is a thin solid that hardly stands out of the head. In the final
  models an eye is cut *into* the skin: faces of the head in another colour, or a small texture on it. Nothing lies on top of anything.
- **The scarf is part of the coat.** The mercenary's scarf still cuts into chin and chest. It becomes a ring of faces between head and body, with its own row of points, and
  only its end hangs free, as a part of its own that is well away from the back.
- **It is sorted well** from 16 sides. [`sorting.py`](../../tools/undergrounds_art/sorting.py) counts wrong pixels and holes. The aim is under 3% wrong for each, and no hole. Today's figures have 1 to 11%.
- **Its parts** (head, body, arms, legs) are closed one by one, as they will move against each other. **None reaches into another:** a leg ends below the coat, [or it shows through](engine.md#faces-in-the-right-order).

## The camera

It looks from the south, 50 degrees down, 18 cells away. North walls are 2.4 cells high, and the one in the south is a low rim, so that nothing hides the player. It moves with the
player inside of a room and stops at its walls. Between rooms it slides over within half a second.

It leaves this place only four times: when a stair is walked down, when the job is found, at the Turn, where it shakes, and at the end. In the first of them it comes
[near enough to a wall](engine.md#where-each-feature-is-seen) for Rivet3D's cutting of faces to be seen, or rather not to be.

## Light

It is a game about lamps, so light is what the pictures are about.

| | |
|---|---|
| **The colour of a region** | from above, everywhere: warm violet, green, soot, blue |
| **Lamps** | orange, 5 to 7 cells wide, on floor, walls and people |
| **The lantern** | goes with the player, wider with more flames |
| **The Turn** | the region's colour falls to a third within two seconds, and only given lamps stay |
| **Below** | in the Old Workings light comes up from the pits |

In the previews all this is worked out by a script, once. In the game it [follows the lantern](engine.md#lamps).

## Movement

| Who | Movements |
|---|---|
| Mercenary | stand, walk, run, three strikes, stoked blow, lunge, guard, step, grab, hold, throw, lift, carry, put down, be hit, be thrown, fall, get up, give a flame, eat and drink, three for the tools: 25 |
| Foe | stand, move, announce and do each of one to three attacks, be hit, be held, fly, get up: 8 to 12 |
| Guests, people | stand, walk, talk, one of their own: 4 |

Parts turn, nothing is bent. Between two poses it does not glide but **snaps, holds, and goes on**, as clay figures do, at 15 poses a second. A blow stops both for 4 ticks. Whoever is
hit is squashed for 6, which is the `size` of a figure.

## Signs on the screen

- **Top left** health, and five flames below. **Bottom right** the tool. **Top right** the floor and what is wanted, for three seconds after each door.
- Over a foe that is held or hurt, a small bar. No numbers.
- **The map** is a drawing on paper, with faded ink for what is no longer true.
- **The receipt** is the reward, and is printed line by line, with a stamp at the end that shakes the desk.

## Sound

Emberfall's instruments and tunes, lower and with more room around them.

| | |
|---|---|
| Each region | one song in two layers. After the Turn only the lower one goes on, and a clock. Tracks with a `layer` [do that](../language.md#sounds-in-space) |
| **The Warden** | steps, iron on stone. Louder the nearer it is, and from its side. It is the most important sound in the game, and `space.play_from` [does that](../language.md#sounds-in-space) |
| Knocking | three times, then a pause. In contracts 1 to 6, from a wall that one cannot open |
| A given lamp | the only sound with Emberfall's main tune in it: its first three notes |
| The end | no music until the last lamp |

About eight songs and 40 sounds. They have to fit into [512 KiB](../ps1-hardware.md); they get shorter if they do not, and [take as much of the program's memory](production.md#memory).

## What polish means here

1. No pixel of a figure flickers when it turns around, and no hole shows. Seen by a test, and by eyes.
2. Every throw is a small event: it lands on something, and that something does something.
3. The Turn can be understood without a word, the first time.
4. No door leads into a wait. A room is there when the camera is.
5. The player always knows why it hurt.
6. Receipts are worth reading, also the thirtieth.
