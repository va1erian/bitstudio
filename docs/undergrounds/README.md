# Emberfall Undergrounds: the design of the whole game

Status: a proposal, of which [the first contract can be played](../../examples/undergrounds). Everything else on these pages is not built. The pictures
come from Rivet3D, unless they say otherwise, and from before that game.

![Somebody with a lantern in front of a stair into the cold](way_down.png)

*The picture for the title, a render from Blender.*

| Page | |
|---|---|
| this one | the game in short, its shape and its pace |
| [story.md](story.md) | who digs, who knocks, the twelve contracts and the end |
| [gameplay.md](gameplay.md) | fighting, the lantern, tools, food, flasks, foes |
| [missions.md](missions.md) | the eight jobs, the four regions, the rooms, and how a mission is put together |
| [presentation.md](presentation.md) | how it looks and sounds, and what polish means |
| [engine.md](engine.md) | **what Rivet3D needs for it**, and where each of its features is seen |
| [production.md](production.md) | what it costs, what to try first, in which order it is built |
| [reviews.md](reviews.md) | what has been found so far, and what is open |

## In short

- **The game.** A roguelite in space, on a PlayStation and a PC, from one source. A mercenary goes down into ancient halls,
  does a job, and has to get out again. One mission takes about 20 minutes, and the story about four hours.
- **The idea behind all of it: the way out is half the game.** Once the job is done, the halls **turn**. Ways fall shut, others open,
  lamps go dark, and something large begins to walk. One goes back through rooms that one knows, by doors that one does not.
- **Fighting is for hands.** Strike beats grab, grab beats guard, guard beats strike. Whoever is grabbed can be thrown: into a pit, into
  water, into a friend. So every room is also a weapon.
- **The lantern has five flames**, and they pay for everything: a harder blow, a way through the dark, or a lamp that stays lit. A lamp that
  stays lit is a safe place on the way out, and it counts for the end of the story.
- **It is Emberfall's first spring.** The same people, seen from the other side of a cellar door, and the same rule: what is lent goes
  out, what is given stays.
- **It is also a test.** [Every feature of Rivet3D](engine.md#where-each-feature-is-seen) has a place in it where a mistake would be seen. The
  first pictures alone have already found [six things](engine.md#what-the-pictures-have-found).

![Four rooms, one of each region](rooms.png)

*One room of each region, drawn by Rivet3D with 320x240 pixels. The light was worked out before and lies in the corners. Rivet3D
[can do that itself](engine.md#lamps) by now.*

## Pillars

What does not serve one of these is left out.

1. **The way out is half the game.** Every room has to be worth a second visit, in the other direction and in a hurry.
2. **The room is the weapon.** No fight that would be the same on an empty floor.
3. **One coin.** Flames pay for strength, for sight and for safety. No second meter.
4. **Always a new sentence.** Each mission of the story brings one thing that has not been there. After that the mix does the work.
5. **Nobody is robbed.** What hurts is seen before. What was given stays. A lost mission costs that mission and nothing else.
6. **Thirty pictures a second,** on a PlayStation, in the fullest room. What costs a late picture goes.

## The shape

| Part of a mission | Minutes | |
|---|---|---|
| **The office** | 1 to 2 | the next contract of the story and a free one, and a third for money. One signs, and packs up to two tools |
| **In** | 9 to 10 | two floors of eight rooms: fights, crossings, riddles, stores, a guest |
| **The job** | 3 | find, catch, mend, or whatever was signed |
| **Out** | 3 to 5 | the halls have turned |
| **The reckoning** | 1 | a receipt, for everything |
| **Together** | **18 to 20** | [calculated](missions.md#tried) from guesses of what a room takes, not from players |

| Part of the game | Hours | |
|---|---|---|
| **The story** | about 4 | twelve contracts, the last with three floors |
| **Free contracts** | as long as one likes | any job in any region, with [small print](missions.md#small-print) |
| **The mission of the day** | 20 minutes | the same for everybody who types in the same date, as a console does not know it. One try |

What stays between missions is **variety and not power**: tools to choose from, coats, regions, small print, people in the office. The
mercenary of the last contract is as strong as that of the first, and the player is better.

## The first minutes, and the last

**First.** A cellar in Emberfall, and somebody knocks from below the floor. A slab, a stair. The first door is stuck, and
A opens it, as A is what one strikes with. In the second room a bandit holds up both arms. Striking does nothing, and beside him is a pit. The third has a cold
lamp and a dark door. The first slime comes after that, for those who can throw. After four minutes one has struck, thrown and given, and no page has explained anything. The clock is on a
table. One lifts it, both hands are full, and behind one's back the way falls shut.

**Last.** Down there, a door that opens only from the outside. All lamps that were ever left burning are seen at once, one behind
the other, up the whole stair. Somebody very small asks a question, and [the answer has two letters](story.md#the-end).

## Decisions

These choices would be costly to change later.

| Choice | Decided | Not taken |
|---|---|---|
| Camera | behind the mercenary, over a shoulder at whoever is watched | the fixed one from above, which was planned and built first: [too little was seen of the figures and the rooms](presentation.md#the-camera) |
| Size of things | **a cell is 4 units**, and a person about 8 | a cell of one unit. Faces are sorted in steps of a quarter of a unit, which is [too coarse for faces of that size](engine.md#faces-in-the-right-order) |
| Models | one closed skin for each part | solids pushed into each other. They flicker, and no order of drawing helps |
| Rooms | drawn by hand, put together by rules | rooms made by rules. They are all fair and all the same |
| A floor | rooms on a grid of 4 by 3, one seen at a time | one large space. The list of faces holds one room and its people, not two |
| The way out | the same rooms, other doors | a second set of rooms, or a door home |
| What stays | variety | strength that is bought. It makes the first hours dull and the last ones easy |
| Death | the mission is over, the contract is open again. Of its tries the one with the most lamps counts | all is lost, or nothing is |
| The hero | has no name and says nothing. Others talk enough | Bran. He has done his part, and is needed in the last picture |
| Chance | drawn from bags and piles, from a number that can be written down | dice for each room. Three stores in a row are chance too |
| Players | one | two. It doubles people, and the list is full with one |
