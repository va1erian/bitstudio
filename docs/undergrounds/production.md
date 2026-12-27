# Building it

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · [Missions](missions.md) · [Presentation](presentation.md) · [Engine](engine.md) · **Production** · [Reviews](reviews.md)

*Measured* numbers come from running something, *calculated* ones from tables and a script, all others are estimated. *Tried* means that it was built and run.

## What there is to make

| | How many | |
|---|---|---|
| Patterns | 84: 18 for each region, 12 for all | each with a second state for after the Turn, and marks |
| Tile textures | about 60 | 10 are there |
| People and foes | 22 figures of 5 to 8 parts | 13 are there as rough models, in one piece |
| Movements | about 130 | none. The largest single heap of work |
| Things to carry, throw, break | 40 | |
| Finds for the shelf | 40 | pictures, 32x32 |
| Whole pictures | 8: title, desk, four entries, end, last receipt | two are there |
| Songs, sounds | 8, 40 | |
| Words | about 9,000, half of Emberfall | twelve contracts, sixty free ones, receipts |

## Room on a PlayStation

| | Limit | *Estimated* | |
|---|---|---|---|
| Video memory for textures | 704 KiB | one region 90 KiB, boards 40, the desk 80 with 256 colours | much is spare |
| Meshes | 256, with each frame of a board | patterns of one region 30, figures of one region 10 of 7 parts, things 40, frames 30: **170** | fits only if a region is loaded alone |
| Memory | 2 MiB | see below | **tight** without stages |
| The list of faces | 16,384 words | 50 to 60% with figures cleaned by hand | [the narrowest place](engine.md#what-the-pictures-have-found) |

A face with a texture and four colours is a record of 48 bytes, *calculated* from `rivet-ps1/src/mesh.rs`. A pattern has 250 to 400 faces with its walls and pits, so about 20 KiB, and 30 of
them 600 KiB. Four regions at once would be more than all there is. **So either a region is a stage from the disc** (milestone 7), or a room is kept as a grid of
letters, 220 bytes, and drawn from a few tile meshes. The second is slower, as each mesh costs 750 cycles before its first face. Until milestone 7 the game
has two regions.

## To be tried first

Each takes days, not weeks, and an answer that is no changes the plan.

| | Question | If not |
|---|---|---|
| 1 | **Is throwing fun** with two boxes, a pit and a wall? | the whole game is another one. So it comes first |
| 2 | Is the Turn understood without words, on a floor of grey rooms? | mark the new doors, or one way out for all |
| 3 | What does the drawing chip need for the room of the Old Workings, in PSoXide? | smaller rooms: 15 by 11 cells |
| 4 | What do four lamps on 500 corners cost? | in turns, or `tint` alone |
| 5 | Does one figure in seven parts look as good as in one piece, with 300 faces, under 3% wrong pixels, and **eyes and scarf that do not flicker**? | textures on faces, or fewer parts |
| 6 | Is a mirrored room taken for a new one? | 40 more patterns, or a shorter story |

## The order of work

| | What | Waits for | Done when |
|---|---|---|---|
| **1. Grey room** | one room, the mercenary and a bandit as boxes. Strike, guard, grab, throw, pit, wall | nothing | three people want another round, unasked |
| **2. The three** | foes that announce, stoked blows, the lantern, sidestep. The numbers | nothing | somebody loses, and can say why |
| **3. Grey mission** | the generator in Rivet, eight rooms of each role in letters, the Turn, a Warden, the map | nothing | a test walks 10,000 missions; a person needs 15 to 25 minutes for one |
| **4. The Cellars** | 18 patterns in the level editor, tiles, contracts 1 and 2, the desk | milestones 4b, 4c | it looks like the picture, at 30 a second in PSoXide |
| **5. Light** | the lantern, lamps, dark after the Turn | milestone 4d | the Turn is seen without its bell |
| **6. Bodies** | the figures cleaned, in parts, with their movements | milestone 8 | the models' test is green; eyes and scarf are still while a figure turns around; a fight reads without signs |
| **7. Three more regions** | in the order of the story, two contracts for each first | | every contract brings what [the table](missions.md#what-is-new-and-when) says |
| **8. Sound, saves** | songs, the steps of the Warden, memory card, receipts | milestone 6 | one hears where it is, with closed eyes |
| **9. The end** | contract 12, free contracts, the mission of the day, stages | milestone 7 | the story in one go, by somebody who has not seen it |

**The first three steps are the game.** They need none of the art, and are to be thrown away if step 1 fails.

After step 4 the folder moves to `examples/undergrounds/design/`, beside those of the other games. It is not there now, as a test builds every folder in `examples/`, and one
without a game would fail it.

## If time is short, leave out

In this order: the mission of the day, half of the small print, guests except for Marn, Chalk and Bellows, food in four parts (health alone stays), the Drowned Stair. **Not** to be left out: throwing, the
Turn, lamps that stay, the last word.

## Tests

| | |
|---|---|
| **Missions** | ten thousand from numbers in a row: a way in, a way out, enough lamps, nothing in a doorway |
| **Models** | each is closed, and under 3% of its pixels are wrong from 16 sides. [`sorting.py`](../../tools/undergrounds_art/sorting.py) becomes this |
| **The fullest room** | a script puts four foes and all lamps into it. No late picture, and nothing left out of the list |
| **Both machines** | one mission, played from a script of buttons, ends in the same number on PC and PlayStation |
| **Fighting** | a table of who beats whom, run with every pair |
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
