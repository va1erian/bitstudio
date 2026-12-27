# What the reviews changed

[Overview](README.md) · [Gameplay](gameplay.md) · [Tracks](tracks.md) · [Presentation](presentation.md) · [Production](production.md) · **Reviews**

Two reviewers read the first draft without knowing of each other: one checked it against the code, the limits and the
sums, and ran changed copies of the game; one read it as a player and as a designer. Both were language models, so
this is no substitute for people who play. This page keeps the reasons, so that nobody has to find them again.

## Found by both

| Finding | Now |
|---|---|
| **The drift paid for the wrong thing.** After 0.6 seconds it still paid on a straight, when the search may change its mind every 4 frames and not every 8 *(run)*. And a whole spurt was only 20 pixels, less than a car is long | it pays by [how far the road has turned](gameplay.md#the-drift), so a straight has nothing to give, and it can pay twice as much: 40 pixels. A lap gains 6 to 12% and not 3 to 5 |
| **A leap did not get over its crossing.** The mound stood on the piece before it, 64 to 85 pixels from the middle, and the jump was 83 long | [one piece](tracks.md#what-a-track-is-made-of) with the crossing and both mounds, and a jump of 114 |
| B while standing went backwards *and* put the car back on the road | it goes backwards. The road comes by itself, after a second without getting any further |

## Found in the code and the sums

| Finding | Now |
|---|---|
| Things on the road need `Depth`, and eight of them take 17 to 22% of a frame *(run)*: all that step 0 was to win | what lies is [a tile](production.md#sprites), what moves is limited to three |
| Faster loops in Rivet cannot bring the scenery to 3.5 pixels a frame. The bare cost of the tiles is already all there is | the run of tiles in the engine is the plan, and not the way out |
| The lead of the camera comes on top of a spurt, 4.1 and not 3.5 | together never more than 3.5 |
| The list of sprites left out puddle, Roller, crumbs, cones, what moves, and the pale car | all of them are [in it](production.md#sprites). Some are tiles now, some share a picture, and a mood went |
| The things of a level do not go on at the edge of the world *(read)* | tables of the game's own |
| On a Mega Drive every effect ends the one before *(read)* | [ranks](presentation.md#sound), and a sign for every warning |
| A pale lap made of buttons needs the speed, the heading, the items, the water and more | it is made of places |
| Upwards one sees further than the draft said. The tight direction is sideways, on a Super Nintendo | [both, with their sums](presentation.md#the-camera), and the test is about sideways |
| Numbers were frozen before jumps, ice and items had been in them | grey versions in step 1, frozen after step 3 |
| Rivals feel the ground only every fourth frame, and could miss a mound | mounds and pads of two tiles or more |
| Driftwood, Diego's track, gained least of all from drifts | with the new pay it gains 9%, in the middle of the eight |
| Whoever takes a short cut may be put back, and `car()` always looks east | the tool checks the one, the route decides the other |

## Found by the player

| Finding | Now |
|---|---|
| The two crossings of Crossfire were 7 to 19 seconds apart, so nobody ever met there | drawn anew: back at the crossing after three seconds. A cart at the other one |
| **The item was out of reach:** from A over B to C | drive is in the middle, with the drift on one side and the item on the other |
| Grass at 0.8 punishes exactly those who try to drift | a verge on which a drift goes on, and grass at 1.2 |
| Nobody tells a beginner that there is a drift | the co-driver shows the button until it has paid once. The first race is soft |
| All corners were alike, and Thin Ice was nearly a rectangle | a sharp bend on two tracks. Thin Ice drawn anew, with 12 bends and not 8 |
| The turn in the air had one right answer: press at once | one holds it, and lets go in time |
| The co-driver spoke eighteen times a lap | [groups](presentation.md#the-co-driver), two seconds ahead, for as long as it takes |
| Frank could start first, his sweat was above the wrong car, and whoever took Bruno took the only bully out of the game | he starts last; it is above the one he is after; Ada takes over the habit |
| A white car on snow, a blue one at dusk, a yellow one on sand | dark edges, and all 24 pairs in one picture first |
| No engine at all sounds broken | a putt in four steps, for the player alone |
| The pads of Low Tide were simply always good | they lie in the water: good, doubtful, a trap |
| Trying a race again only for whoever is last makes it worth being last | once in a cup, from any place |
| Emma's joke on the podium does not work when she is on it | the Slip is there only when she is not |
| Ideas: landing on a car, hay across a short cut, dares | all three are in |

**Not to be lost,** the player said: one reward for everything, clay that is flat, rolls and pops up, and a grudge with a sign that shows
it. These stay whatever else has to go.

## Not taken

| Advice | Why not |
|---|---|
| Pay a drift by how far the car has turned | *searched:* one weaves again, over about 70% of a straight |
| Pay it by the time, but not while steering against the corner | it works as well, *searched*. But a player cannot see why the sparks have stopped |
| A wide bend over four pieces | about 150 tiles, more than a track has for all that is new. The sharp one is 80 and changes more |
| Send the picture of a car when it changes, now | a change to both runtimes that is not needed yet. It is the way out when 505 of 512 tiles are not enough |

## Still open

- Whether any of it is fun. A search can say that a drift pays, and not that anybody wants to do it. Five people on
  First Furrow come before everything that is drawn.
- Whether a run of tiles is fast enough on a Super Nintendo. It has not been tried.
- Whether lumps as tiles look right, with a car driving over them. That has not been tried either.
- Whether one voice is enough for the sounds of a race on a Mega Drive.
- How any of it runs on real hardware. All numbers come from emulators.
