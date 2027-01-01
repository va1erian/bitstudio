# How it looks and sounds

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · [Missions](missions.md) · **Presentation** · [Engine](engine.md) · [Production](production.md) · [Reviews](reviews.md)

**In one sentence:** Emberfall's clay figures, carved from few faces and seen from close behind, on floors that are photographs of Emberfall's clay.

## Two kinds of picture that must look like one

| | Made | Why it fits |
|---|---|---|
| **Floors, walls, doors** | rendered in Blender from modelled stones, with soft light, and used as textures | they carry the fine detail: joints, moss, nails |
| **People, foes, things that move** | few faces, a colour for each corner, no texture | large calm areas, as Emberfall's figures have. Only the front of a head is a small painted picture |
| **What stands and hangs in a room** | the same, and not smooth | a console draws it in half the time of a textured one, and it looks round enough |
| **The desk, title, last pictures** | whole renders, 320x240 | nobody moves there, so everything can be fine |

They mix well only if three rules are kept. All three were *tried* with the first camera, and each was wrong in the first pictures:

1. **A texel for a pixel.** The camera never comes closer, so a cell is about 24 pixels wide in the middle of the picture, 32 at its lower edge and 20 at the upper one (*calculated*), a floor of 2 by 2 cells 48x36, and a wall 48x40. The renders are made at just that size.
   With larger ones planks flickered and joints broke. *With the camera behind one's back* a texel is several pixels large at one's feet and less than one at the far wall.
   They are kept at this size: larger ones flicker in the distance.
2. **The same light.** The renders have only soft light, without a direction. Lamps, shadow in corners and the colour of a region come from the corners of the faces, for
   floors as for figures.
3. **The same colours.** Figures take theirs from Emberfall's list (`LOOKS`), with the mercenary's four added.

## The figures

![The mercenary, people, beasts, large ones](people.png)

*Figures as Rivet3D draws them. The top left ones are the mercenary: standing, walking, striking, carrying. The one in green is Emberfall's Finn, who is not in this game: he stands
in for the people of Saltmere, who have no model yet.*

*This is how the design began. [The figures of the game](#the-figures-of-the-game) came after the first one had been played.*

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

### The figures of the game

The first ones were small, had arms and legs of one piece and jumped from pose to pose, and whoever played it called them extremely basic. These have limbs:

| | Parts | Faces | |
|---|---|---|---|
| Mercenary | 16: hips, chest, head, arms with elbows, legs with knees and feet, coat tail, scarf, lantern | 647 | |
| Bandit | 15 | 497, and 282 from 17 units on | |
| Warden | 13 | 620 | a stove as large as a door |
| Slime | 4 | 154, and 97 far away | what it has eaten is seen in it |

[`tools/undergrounds_game`](../../tools/undergrounds_game) builds them with Python alone. **They do not pass the two last rules above:** 6% of a person's pixels are in the wrong order over all
of their poses, as elbows and knees have to reach into each other, and where one part always covers the end of another, that end is open. In
the pictures that were looked at, neither was seen as a hole.

## The camera

It is behind the mercenary, 17 units away and 9.6 high, which is not much more than two people, and shows 65 degrees from left to right.

- **It follows by itself.** Whoever walks to a side turns it slowly. **L** brings it behind one's back.
- **It looks at whoever is watched,** past a shoulder, so that both are seen.
- **It stays in the room.** With a wall behind it, it comes closer, and in a door it goes down below the frame, which is left out while the camera is in it.
- **It leaves this place** when the Warden comes in for the first time, and at the Turn, when it shows the door that opens.

*The first one looked from the south, 50 degrees down, as in Emberfall.* It showed a whole room, and of people hardly more than their hats.

## Rooms

A room has a theme, so that one knows a larder from a prison: 14 of them, with shelves, bunks, cages, racks, banners, chandeliers, wine, rubble. Pillars, beams and
doorways are modelled. All of it stands or hangs where nobody walks, so none of it is in the way in a fight, and what can be lifted looks different from what cannot.
A thing far away [is drawn with fewer faces](../language.md#levels), and the furniture of a room goes as soon as one stands in the door out of it.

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

Parts turn, nothing is bent. Between two poses, and from one movement into the next, each part **glides** (`glide` of a [`Figure`](../language.md#figures)). A blow stops both for 4 ticks. Whoever is
hit is squashed for 6, which is the `size` of a figure. *First it was to snap from pose to pose, as clay figures do. From close by that looked like a list of pictures and not like a body.*

What makes them move, in the slice, which has 37 for the mercenary:

- **Feet stay where they stand.** A foot on the floor goes back exactly as fast as its owner goes ahead, and knees and elbows are worked out from where feet and hands are.
- **The hips go first,** then the chest, the arm and the hand. A blow winds up, lands and goes on for a moment.
- **Scarf and coat come after.**
- **Whoever is held kicks,** and is carried overhead with both arms, so a throw is a heave of the whole body and not a push.

## Signs on the screen

- **Top left** health, and five flames below. **Bottom right** the tool. **Top right** the floor and what is wanted, for three seconds after each door.
- Over a foe that is watched or hurt, a small bar. No numbers. Over the watched one an arrow as well.
- **Below** what each button would do now, as long as it would do something.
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
