# What was found, and what is open

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · [Missions](missions.md) · [Presentation](presentation.md) · [Engine](engine.md) · [Production](production.md) · **Reviews**

What is here comes from three sides: the author of the plan, a language model, while making the pictures and the study; the owner of the project, who looked at the pictures; and
[two reviewers](#found-by-two-reviewers), language models too, who did not know of each other. **Nobody has played anything yet,** and no person has reviewed the rules.

## Found by two reviewers

In December 2026, at commit `85a9fef`. One read for rules, sums and limits of the engine (**R**), one for play, pace and story (**P**). What they had counted was counted again by another
script, and what they quoted was looked up, before anything was changed.

**The generator and its rules**

| Finding | By | Now |
|---|---|---|
| Who falls down a pit before the lock of floor 1 is open can come back to it without its key: about 15% of missions | R, P | the Turn opens every lock |
| "Bring" turns the halls while the last lock may be shut: 18% of missions, in 2% with the key out of reach | P | the same rule |
| "Two ways fall shut" was one in 73% of floors, as the study could choose the same twice. With two, half of the floors had a room cut off | R, P | always two, and never a room cut off. The study checks it |
| 9% of missions had no hearth, 9% no store, though this page said that a bag had solved it. A key replaced them | R, P | a hearth on each floor; the bag is shuffled until the key lies in a riddle |
| Every mission had a guest, a third had two | P | one or none |
| The same number did not give the same mission, as piles went on from the one before | R | [the number says where in the pile is dealt](missions.md#how-a-mission-is-made) |
| 84 patterns were counted as if each fitted any room | R | counted by role. They are enough if a mirrored room is new, [and far too few if not](missions.md#tried) |
| "Chart" had no last room, which the Turn and the Warden need | R, P | its fifth mark is there |

**Fighting and flames**

| Finding | By | Now |
|---|---|---|
| A sidestep takes 10 ticks and protects for 10 | R, P | 6 of 16, and a test |
| A guarded third strike recovered sooner than one into the air | R | 20 ticks *longer* |
| All six lamps could be lit with four flames left over. The question of the game was none | P | four flames to be had, not seven, and [a trial](production.md#to-be-tried-first) |
| Losing on purpose gave lamps | R, P | the best try of a contract counts |
| A pit is the answer to every fight | P | at most half of the fights have one |
| Nothing said what happens to a key in a pit, or when a Warden catches somebody and no lamp is given | R, P | [said](gameplay.md#the-three) |
| No button for running, flasks, or for giving a flame | R | [said](gameplay.md#hands) |
| The first foe punished the only move that one had learned | P | the slime comes after the throw |

**The story**

| Finding | By | Now |
|---|---|---|
| Hearthrow stood still for one hundred years, not three, and the Pale Hand is no older than that | P | corrected, also for Vail |
| The key of contract 9 was never used, nobody said why the door stays shut in contract 10, and Marn stood on the wrong side of it in contract 11 | P | [a lock, a drawer, a wall](story.md#the-twelve-contracts) |
| Tilda was behind the door and in front of it | P | a crack that only she fits through |
| The halls turned "when something is carried out", also in jobs where nothing is | P | when the deepest room has been opened |
| Four cities with a sea between them, and one stair | P | the halls run on under it |
| Glint and Rimer are other beasts in Emberfall | P | nipper and slider |

**The engine and the budgets**

| Finding | By | Now |
|---|---|---|
| The processor's time left out 40 cycles for each face of a large mesh, a row of the very table that it cites | R | 35 to 57%, not 27 to 44% |
| `space.fog` counts from the camera, so it cannot end where the lantern does, and is dear | R | [light on corners](engine.md#fog) |
| Two rooms with everybody in them do not fit into the list while the camera slides. The end, with its crowd, was not counted | R | [a budget](engine.md#how-many-fit-into-a-room): no foes while it slides, boards at the end |
| Quarter turns were asked for, and no room can use them | R | taken back. Rivet3D has them by now |
| The Warden's steps need sounds with a side and a loudness, and the Turn a song in layers. Neither was asked for | R | wishes [19 and 20](engine.md#what-is-missing), done in milestone 6 |
| `light`, fog and the mesh editor had a place in the table and none in the game | R | the stair at the start; [and a list of what is not tested](engine.md#what-the-game-does-not-test) |
| Three regions were to be built two steps before the stages that they need. Contracts 6, 9 and 11 were in no step | R, P | [step 7](production.md#the-order-of-work) waits for milestone 7, and has them |
| Memory had no sum, meshes were counted as one for each room, movements were 180 and not 130 | R | [counted](production.md#room-on-a-playstation) |
| The mission of the day needs a date, and Rivet has none | R | the player types it in |
| "If a fight takes 35 seconds, the story is an hour shorter" | R | a quarter of an hour |

**Not taken**

| Proposal | By | Why |
|---|---|---|
| No jumping into pits to skip a floor | P | it has a price, and is now [allowed on purpose](gameplay.md#the-three) |
| Rooms cut into quarters, so that two fit while the camera slides | R | leaving out the foes is simpler, and nobody should fight in a doorway anyway |
| One waking for free in each mission, as lamps help the strong | P | open, not refused: step 2 will show whether the weak lose too early |
| Kept small print opens finds instead of paying | P | open: money has no use after the last tool. It can wait until there is money |

**What the pictures do not show.** Only the map could be drawn again, as the others need Blender. Still to be made: a room with doors on four sides in all their states; a Turn in which a door changes; light from the pits of the
Old Workings; ice in place of water, and haze, in the Ice Halls. In the mock-up of a fight, contract 1 already has the hook and the bat of contract 2.

## Found after milestone 8

In December 2026 a language model compared the design with Rivet3D at commit `57775ca`, with figures that move. It built two of the rooms with seven figures.

| Finding | Now |
|---|---|
| The budgets for the list of faces hold: 77% where 81% were calculated | [measured](engine.md#how-many-fit-into-a-room) |
| Parts that reach into each other are drawn wrong: 5.1%, and 1.2% if they do not | [a rule for joints](engine.md#faces-in-the-right-order) |
| 180 movements, and nothing to make them with | wish [21](engine.md#what-is-missing), **done** |
| Whoever waits for the end of a movement that a foe lacks waits for ever | [mended: it is over at once](engine.md#what-figures-still-lack) |
| Four lamps at once were never counted | [a budget](production.md#lamps-in-a-room) |
| Four buttons and two wishes for sound had no milestone | the sounds are done, the buttons come next |
| Recordings are part of the program too, up to 512 KiB of its memory | [counted](production.md#memory). It is tight now |
| The engine is far ahead of the game | [step 1 comes next](production.md#the-order-of-work) |

## Found while looking at the pictures

| Finding | By | Now |
|---|---|---|
| **Faces of the figures flicker through each other**, at fringes, hats, hoods and markings | the owner | closed skins, and cells of 4 units. [Why, and what it brought](engine.md#faces-in-the-right-order) |
| **Small holes in the models** after the first repair | the owner | faces were cut one by one. Now it is a union, with shared corners. A check counts holes |
| **Eyes still fight with the skin, and the mercenary's scarf clips** | the owner | **open**, and not to be mended in the previews. The final models must: [how](presentation.md#the-figures). It is part of step 6, and looked at in trial 5 |
| The measurement said that all was well while holes were there | the author | it compared the cut figure with itself. It compares with the whole solids now |
| Planks and joints flicker | the author | [a texel for a pixel](presentation.md#two-kinds-of-picture-that-must-look-like-one) |
| Figures were missing pieces, side by side | the author | the list of faces was full. It is in [the budgets](production.md#room-on-a-playstation), and a wish to the engine |

## Found by the study

| Finding | Now |
|---|---|
| Too few patterns repeat early | 84, each mirrored, [counted by role](missions.md#tried) |
| Often the shortest way out was the way in | the Turn looks for the pair of ways that makes the most new doors, and throws a floor away that has none |
| With a chance of its own for each room, some missions had no hearth, and some three stores | a bag, and since the review one that really does it |

## Taken from other games

| From | What | How it differs |
|---|---|---|
| Tobal No. 1 and 2, their quest mode | a fighting game's hands in a dungeon | only the idea, from the wish for this game. No detail of theirs could be confirmed, so none is claimed |
| The Legend of Zelda: Phantom Hourglass | something that cannot be beaten, and places where it cannot come | the player makes those places, and pays for them |
| Roguelites | bags, piles, unknown flasks | nothing that makes the hero stronger is kept |

## Not taken

| | Why |
|---|---|
| Parts of the body that grow for ever | the first hours would be dull, and the last easy |
| A limit of time for each mission | it punishes looking. The small print has it, for those who like it |
| A Warden that hurts | then it is a foe, and one tries to beat it |
| Rooms much larger than the screen | the list of faces, and the overview in a fight |
| A shop between missions with better weapons | the same reason as the first |
| The hero as somebody from Emberfall | all of them have had their story |

## Still open

1. **Does the fighting carry four hours?** Everything stands on it, and nobody has played it, though [one contract can be played](../../examples/undergrounds) now. [Step 1](production.md#the-order-of-work).
2. **Mirrored rooms.** If eyes do not take them for new, contracts 6, 9 and 11 show hardly anything that is. [Trial 6](production.md#to-be-tried-first).
3. **All times** are guesses. If a fight takes 35 seconds and not 55, the story is a quarter of an hour shorter (*calculated*), and if every room takes a third less, more than an hour.
4. **What the drawing chip needs** for the fullest room. [Trial 3](production.md#to-be-tried-first), in PSoXide or on a console.
5. **Is Vail allowed?** And is anybody below? Both are [for Emberfall to decide](story.md#to-be-agreed-with-emberfall).
6. **What figures lack**: [a way to make poses](engine.md#what-is-missing) above all.
7. **The figures** are still a program's, with 1 to 11% of wrong pixels and up to 1,300 faces. That a person can bring them to 300 faces and 3% is an estimate.
8. **The memory for code, things and words.** That for figures and poses [is counted](production.md#memory).
