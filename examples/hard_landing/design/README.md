# The design of Hard Landing

## What it wants to be

Half an hour that one wants to repeat: few things, each with an idea of its own, that become many by
being put together. Everything is loud, and nothing is unfair.

- **The hero never waits for the machine.** A leap counts six frames after an edge and before the
  ground, whoever lets go early leaps lower, and a toe is enough to stand.
- **One reads a danger before it hurts.** Whoever shoots stands still first, bosses sound an alarm or
  move into place, and every shot of the others is a bright ball on a dark ground.
- **There is room between the shots.** People are small beside what they fight, and can be hit only where
  they are seen: whoever lies on the ground is below what is meant for whoever stands.
- **The first stage teaches.** Its water carries the hero, and nothing falls from its sky.
- **Things are made of parts.** Ten guns are two cores and a table, places are strips and pieces,
  and `@place` functions with numbers make the ambushes.

## Bosses

Each has one trick that its place is built around, gets wild at half its strength, and
is beaten with the first gun in one or two minutes.

| | How it is beaten |
|---|---|
| Gunship | hit it while it aims, stand between the shots of its runs; after them soldiers come |
| Crab | shoot its two guns, then its heart, which is open only while it burns; lie down below its shots |
| Strider | from between its feet |
| Worm | its head, wherever it comes out next |
| Twins | the beam is only there while both live, and the last one is angry |
| Warden | leap over the fire of its landings |
| Brute | let it run into the wall |
| Mother | she takes twice as much while she glows |
| Spine | after it has struck the ground |
| The last one | first its hands, then its mouth |

## The budget of a frame

The aim is 60 frames in a second. These are the frames that came late while the machine played
1000 frames of a place without a break and with the trigger held, which is more than a player does.
They were counted in the emulator cores of `rivet-emu`.

| | Mega Drive | Super Nintendo |
|---|---|---|
| Most bosses | about 1 in 100 | 1 to 3 in 100, but the crab 13 and the spine 18 |
| Most ways | 1 to 7 in 100 | 1 to 13 in 100 |
| The worst: the train and the nest, and on the Super Nintendo the hive and the twins | 17 to 18 in 100 | 21 to 28 in 100 |

A late frame is one of 33 milliseconds, never more in a row than two. What keeps them few:

- **Pools with an end.** 22 pieces of fire and smoke on the Super Nintendo, 28 on the Mega Drive and 48 on the PC;
  12, 14 and 20 shots.
- **Turns.** Half of the shots look for whom they hit in each frame, and half of the particles move,
  twice as far.
- **Sums instead of products.** The bones of the spine are a curve of second differences.
- **Single pieces that are alike and in a row** are the fastest sprites, so the bars are drawn that way.

## Numbers

The machine needs about 29 minutes from the coast to the end with the first gun, if nothing hurts it
(`tests/ways.rv`). Both ROMs are 1 MB.
