# Building it

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · [Missions](missions.md) · [Presentation](presentation.md) · [Engine](engine.md) · **Production** · [Reviews](reviews.md)

*Measured* numbers come from running something, *calculated* ones from tables and a script, all others are estimated. *Tried* means that it was built and run.

## What there is to make

| | How many | |
|---|---|---|
| Patterns | 84: 18 for each region, 12 for all | each with a second state for after the Turn, and marks |
| Tile textures | about 60 | 10 are there |
| People and foes | 22 figures of 5 to 8 parts: the mercenary, 12 foes, 9 others | 14 are there as rough models, in one piece |
| Movements | about 180: [25 for the mercenary, about 120 for foes, 36 for others](presentation.md#movement) | none. The largest single heap of work. Foes of one build can share some |
| Things to carry, throw, break | 40 | |
| Finds for the shelf | 40 | pictures, 32x32 |
| Whole pictures | 9: title, desk, four entries, end, last receipt, the stair with a hundred lamps | two are there |
| Songs, sounds | 8, 40 | |
| Words | about 9,000, half of Emberfall | twelve contracts, sixty free ones, receipts |

## Room on a PlayStation

| | Limit | *Estimated* | |
|---|---|---|---|
| Video memory for textures | [704 KiB](../ps1-hardware.md) | one region 90 KiB, boards 40, the desk 80 with 256 colours | much is spare |
| Meshes | 1,024 (`rivet-mir/src/space.rs`), with each frame of a board | 30 patterns of two meshes and one for after the Turn 90, figures of one region 10 of 7 parts 70, things 40, frames 30: **230** | fits, also for four regions together, with about 920 |
| Memory | 1,983 KiB of [2 MiB](../ps1-hardware.md) are for the game | [970 KiB for one region](#memory), about 220 for figures, and up to 512 for recordings | one region fits, two are **tight**, four do not |
| The list of faces | 16,384 words | 60 to 81% with figures cleaned by hand | [the narrowest place](engine.md#how-many-fit-into-a-room) |

### Memory

| One region | KiB, *estimated* |
|---|---|
| 30 rooms | 600 |
| Pictures, which stay in memory as well as in video memory: region, boards, desk | 210 |
| The list of faces, for two pictures | 128 |
| Stack | 32 |
| **Together** | **970** |
| Poses of 9 figures in seven parts, 90 movements of 8 poses, none of them alike | 120, *measured* |
| Meshes of 10 figures with 300 faces | 100, *calculated* |
| Recordings, which [are part of the program too](../rivet3d-plan.md#what-emberfall-undergrounds-asks-for) | up to 512 |
| Things, code, words | **not known**. There are about 280 left for them if the recordings are full, so they get a budget of their own |

A face with a texture and four colours is a record of 48 bytes, *calculated* from `rivet-ps1/src/mesh.rs`. A pattern has 250 to 400 faces with its walls and pits, so about 20 KiB, and 30 of
them 600 KiB. Four regions at once would be more than all there is. **So either a region is a stage from the disc** (milestone 7), or a room is kept as a grid of
letters, 220 bytes, and drawn from a few tile meshes. The second is slower, as each mesh costs 750 cycles before its first face. Until milestone 7 the game
has two regions.

### Lamps in a room

Four shine at once, and [a fifth is left out](engine.md#what-figures-still-lack), which only the game view tells. The lantern is one, so **a room has three at most that shine by themselves**, braziers and given lamps together:

- The game sorts them, and lights the lantern first and then the nearest. No pattern may have more than three places for them that are seen at once.
- While the camera slides there are two rooms. Those of the room that is entered go first.
- The end, with all lamps that were ever left, is painted into colours and boards.
- They shine through walls. The lantern reaches into the next room, which is seen only while the camera slides.

## To be tried first

Each takes days, not weeks, and an answer that is no changes the plan.

| | Question | If not |
|---|---|---|
| 1 | **Is throwing fun** with two boxes, a pit and a wall? | the whole game is another one. So it comes first |
| 2 | Is the Turn understood without words, on a floor of grey rooms? | mark the new doors, or one way out for all |
| 3 | What does the drawing chip need for the room of the Old Workings, in PSoXide? **The largest question about the engine that is open** | smaller rooms: 15 by 11 cells |
| 4 | **Answered:** what do four lamps cost on the corners of a room? [36,000 cycles more, 3% of a picture](../rivet3d-plan.md#what-emberfall-undergrounds-asks-for) | in turns, or `tint` alone |
| 5 | Does one figure in seven parts look as good as in one piece, with 300 faces, under 3% wrong pixels, and **eyes and scarf that do not flicker**? **Half answered:** 1.2% wrong, [if joints do not reach into each other](engine.md#faces-in-the-right-order). Eyes and scarf are open | textures on faces, or fewer parts |
| 6 | Is a mirrored room taken for a new one? **It can be tried today**, as `space.add` mirrors. Two rooms in grey, and somebody who does not know | [30 more patterns at least](missions.md#tried), or a shorter story |
| 7 | How many flames make somebody hesitate at a cold lamp? | four to be had become three or five, or lamps get dearer |
| 8 | Can one see from the south which of four doors is open, shut, locked or a shutter? No picture shows it yet: all have one door, in the north. **It can be tried today**, with `space.switch` | marks on the floor before each door |

## The order of work

| | What | Waits for | Done when |
|---|---|---|---|
| **1. Grey room** | one room, the mercenary and a bandit as boxes. Strike, guard, grab, throw, pit, wall | nothing | three people want another round, unasked |
| **2. The three** | foes that announce, stoked blows, the lantern, sidestep. The numbers | nothing. All [its buttons](gameplay.md#hands) have names | somebody loses, and can say why |
| **3. Grey mission** | the generator in Rivet, eight rooms of each role in letters, the Turn, a Warden, the map | nothing | a test walks 10,000 missions; a person needs 15 to 25 minutes for one |
| **4. The Cellars** | trials 6 and 8 first; then 18 patterns in the level editor, tiles, contracts 1 and 2, the desk | nothing: milestones 4b and 4c are done | it looks like the picture, at 30 a second in PSoXide |
| **5. Light** | the lantern, lamps, dark after the Turn | nothing: milestone 4d is done | the Turn is seen without its bell |
| **6. Bodies** | the figures cleaned, in parts, with their movements | nothing: [figures come from Blender](../guide/figures.md) | the models' test is green; eyes and scarf are still while a figure turns around; a fight reads without signs |
| **7. Three more regions** | contracts 3 to 11 in the order of the story, so that each region is played before the next is drawn. The Drowned Stair can begin without waiting | milestone 7 for the third region | every contract brings what [the table](missions.md#what-is-new-and-when) says |
| **8. Sound, saves** | songs, the steps of the Warden, memory card, receipts | nothing: milestone 6 is done | one hears where it is, with closed eyes |
| **9. The end** | contract 12, free contracts, the mission of the day | | the story in one go, by somebody who has not seen it |

**A slice of it is there:** [the first contract](../../examples/undergrounds), with steps 1 to 6 and 8 in small, for one region. It has 14 patterns and not 18, and
four figures. It is ahead of the "done when" of this table: **one person has played it**, from start to finish. The rules, the light and the Warden worked. The look and the movements were
too bare, too little was seen, and putting people into holes felt odd. [Camera, figures, movements and rooms](presentation.md#the-camera) were made anew for that. Whether throwing is better now (trial 1) is the next question, and
trials 2, 6, 7 and 8 are as open as before.

**The first three steps are the game.** If step 1 fails, the slice is to be thrown away, with its art.

This folder could move to `examples/undergrounds/design/` now, beside those of the other games. Many pages link to it here.

## If time is short, leave out

In this order: the mission of the day, half of the small print, guests except for Marn and Halvard, Chalk and Bellows, food in four parts (health alone stays), the Drowned Stair. With the Drowned Stair go contracts
3, 4 and 9: then the pump of contract 5 is where one sees that somebody lights the stoves, and the key hangs around the neck of the goat. **Not** to be left out: throwing, the
Turn, lamps that stay, the last word.

## Tests

| | |
|---|---|
| **Missions** | ten thousand from numbers in a row: a way in, a way out, no room cut off, also for who fell down a pit; a hearth on each floor, enough lamps, nothing in a doorway; the same number twice gives the same |
| **Models** | each is closed, and under 3% of its pixels are wrong from 16 sides. `rivet models --most 3` [checks it](../guide/checking.md#models) |
| **The fullest room** (there for what is built, but for a guest) | a script puts four foes, a guest, a Warden and all lamps into it, and slides the camera to the next one. No late picture, and nothing left out of the list |
| **Both machines** | one mission, played from a script of buttons, ends in the same number on PC and PlayStation |
| **Fighting** | a table of who beats whom, run with every pair; and one who does nothing but sidestep loses |
| **The story** | all twelve contracts from a script, saved and loaded between them |

## Making the pictures

```bash
cargo build --release -p rivet-cli
python tools/undergrounds_art/make.py --emberfall <a checkout with the whole of Emberfall>
```

| File in `tools/undergrounds_art` | Does |
|---|---|
| `figures.py`, `hero.py`, `skin.py` | Emberfall's people with few faces, the new ones, and one closed skin for each |
| `textures.py`, `posters.py` | tiles and whole pictures, from Blender |
| `solid.py`, `rooms.py`, `scenes.py` | faces and light; rooms from plans of letters; the four rooms |
| `preview.py`, `sheets.py`, `make.py` | small Rivet3D projects, their pictures from `rivet test`, and the sheets |
| `sorting.py` | how much of each figure is drawn wrong |
| `missions.py` | the study of the generator |

It takes Blender 5, pillow, numpy and about a minute.
