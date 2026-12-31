# How it plays

[Overview](README.md) · [Story](story.md) · **Gameplay** · [Missions](missions.md) · [Presentation](presentation.md) · [Engine](engine.md) · [Production](production.md) · [Reviews](reviews.md)

All numbers are first guesses, for [step 2](production.md#the-order-of-work) to change. Times are in ticks, of which there are 60 a second on every machine.

## Hands

**The slice is played with other buttons than this plan:** whoever played it wanted to look a foe in the eyes, as in the adventures in 3D of the time. So L watches, one
button does what is at hand, and strike, guard and the stoked blow have one each. [Its table](../../examples/undergrounds/README.md) is the one that
counts for what is built. Where the tools and the flask go is open again.

| Button | Alone | With a direction |
|---|---|---|
| **A** | strike. Three in a row, the third pushes | a lunge |
| **A direction, twice** | | run. A Warden hears it |
| **B** | guard, as long as it is held | a sidestep. A guard cannot walk |
| **X** | grab; lift or eat what lies there; talk; open; take a flame from a brazier. **Held** at a lamp: give it one | then: throw that way |
| **Y** | the tool in hand | aim it |
| **L** | hold it, and A is a stoked blow, for one flame; B drinks the flask; Y throws it | |
| **R** | the other tool | |
| **Select** | the map. The game waits | |

One faces whoever one watches. So a direction is towards, away or around them, and nobody has to aim. Without watching, one faces where one goes.
In a program A, B and X are `pad.a`, `pad.b` and `pad.c`, and the others `pad.y`, `pad.l`, `pad.r` and `pad.select`. Step 1 needs none of those four.

## The three

**Strike beats grab. Grab beats guard. Guard beats strike.**

| | against a strike | against a grab | against a guard |
|---|---|---|---|
| **Strike** | both are pushed back | the grab is broken, and it hurts | stopped. Whoever struck stands open for 20 ticks longer |
| **Grab** | broken | both let go | **held**. Now one can throw |
| **Guard** | stopped, and the next blow is worth two | held | they look at each other |

| | Ticks before it hits | after | Hurts |
|---|---|---|---|
| Strike 1, 2, 3 | 8, 8, 12 | 10, 10, 22 | 4, 4, 8 of 60 |
| Stoked blow | 26 | 24 | 20, breaks a guard, lights what burns |
| Grab | 12 | 20 | 0 |
| Throw | 10 | 16 | 6, and what it is thrown into |
| Sidestep | 2 | 14 | cannot be hit for 6. So stepping without end is no answer |

A foe shows what it will do 24 ticks before, with its whole body: an arm back is a strike, two open arms a grab, both arms in front a guard.
Not with a colour: some do not see it, and the lamp may be out.

**What a throw ends in** is the heart of it:

| Into | |
|---|---|
| a wall | 8 more, and it sits for a second |
| another foe | 8 to each. The best throw there is |
| a pit | gone from here. What it carried is a floor below, near the stairs; on the lowest floor it stays at the edge |
| water | cannot fight, climbs out after 4 seconds, wet: no fire will hurt it, frost twice |
| a brazier | burns, runs about, lights others. The lamp goes out |
| ice | slides on until something stops it |
| the hands of a guest | Marn throws it back |

The player can be thrown as well, by bandits, golems and the goat. A pit then costs 10 and leads a floor down, or back to the door on the lowest.
Whoever jumps on purpose saves time, and pays with the loot, the lamps and the knowledge of a floor that lies on the way back. That is allowed.

**A pit must not be the answer to everything.** At most half of the patterns for a fight have one, and those with a golem have none that helps.

**Nothing that is needed is ever lost.** A key, a part of a machine or the thing that was signed for comes back to the edge of a pit or of water, wherever it was thrown in.

## The lantern

It holds up to **five flames**, and begins with three. Flames pay for everything that matters:

| Use | Costs | |
|---|---|---|
| **Stoke** a blow | 1 | lent. It is gone |
| **Light** something for the moment, with a stoked blow: a web, a fuse, ice in a door, also a cold lamp | 1 | lent. A lamp lit like that is out after the Turn |
| **Give** it to a cold lamp | 1 | given. It burns for good |
| Nothing | 0 | the more flames, the wider one sees, and the farther away one is seen |

**What a given lamp does.** On the way in, it lights the room, and heals up to 20 once. After the Turn all lamps go out that nobody has given. In the light
of a given one no Warden comes, as where it is warm a Warden has nothing to do. Whoever falls gets up again at the last given lamp of the
floor, once for each. And it [counts for the end](story.md#the-end).

**Where flames come from:** braziers that burn already hold one to take, which then is missing there. Some foes carry one. A store sells one, dearly. On
the way in there are about four to be had on two floors, and six cold lamps, three on each: two in the hearth and one on the way. With the three that one brings that
makes seven. Whoever lights all six has one blow left for the whole mission. So nobody can do everything, and everybody can do enough. With seven to be had, as it was
planned first, one could do both, and the question below was none. [Trial 7](production.md#to-be-tried-first) has to find the number.

**The question** is the same in every room: do I need it now, or on the way back?

## Tools

Two fit into the pack. One learns to know them in the story, and may choose from then on.

| Tool | In a fight | In a room | On the way out |
|---|---|---|---|
| **Hook** | pulls a foe close, held | pulls levers; pulls oneself over a gap with a post | over the way that has fallen in |
| **Bell** | all turn to it | wakes what sleeps, calls the goat | sends a Warden the wrong way |
| **Keg** | a bang after 2 seconds, for all | opens cracked walls | opens a shutter that was not to open |
| **Bellows** | pushes; blows a fire at somebody | turns wheels, spreads a flame to the next lamp, clears haze | carries a flame over water |
| **Plank** | knocks over whoever it lands on | a bridge, two cells | a bridge that Wardens do not dare to walk on |
| **Chalk** | a line that small ones do not cross | marks doors on the map | shows which doors will be open after the Turn |

A tool works as often as one likes, with a pause. There are no rounds to count, except for kegs, of which one has three.

## Both hands

A clock, a chest, a sleeping fisherman, the goat: some things have to be carried, and then there are no hands for anything else. One is slower, cannot
fight, and can only step aside, put it down, or throw it. Putting it down takes half a second, lifting it a whole one. Foes know that, and some would like to have it.

So the way out is not a fight but a series of small decisions: put it down here and clear the room, or go through with it?

## Food

What one eats goes to a part of the body, until the end of the mission. Upstairs everybody is hungry again.

| | Food | Each bite, up to three |
|---|---|---|
| **Arms** | sausage, cheese | blows hurt a sixth more; heavier things can be thrown |
| **Legs** | onions, plums | a tenth faster; one cell farther with a sidestep |
| **Belly** | bread, soup | 15 more health, and 15 back at once |
| **Head** | fish, nuts | sees one room more on the map; knows one flask |

There are about six bites in a mission. One sees the change on the figure: thicker arms, longer steps. Raw things can be cooked at a given lamp, and count
twice then.

## Flasks

Six colours, shuffled anew for each mission. One carries one at a time, and can drink it, or throw it. So there are no bad ones, only bad ideas.

| In it is | Drunk | Thrown |
|---|---|---|
| **Warmth** | all health | foes get well, and slimes grow |
| **Ember** | two flames | fire on four cells |
| **Haste** | twice as fast, for 15 seconds | the same for them |
| **Frost** | one stands still for 3 seconds | **they** do; water becomes a bridge |
| **Noise** | everybody knows where one is | everybody looks *there* |
| **Sleep** | the screen goes dark for 5 seconds | the whole room, for 15 |

## Foes

Most come from Emberfall and look like there. The nipper and the slider are new. A room has two to four of them, and one kind at most is new to the player.

| Foe | Region | Does | Asks for |
|---|---|---|---|
| **Slime** | Cellars | grows if it is struck, and splits | a throw into another one, or fire |
| **Bat** | everywhere | steals flames | light. It keeps away from three flames |
| **Bandit** | Cellars | knows strike, grab and guard as the player does. Runs off with loot | reading. He is the teacher |
| **Spider** | Drowned Stair | webs in doors, comes from above; its shadow comes first | a flame, or patience |
| **Nipper** | Drowned Stair | hides among loot, bites who reaches for it | looking twice |
| **Wolf** | Old Workings | two of them, one in front, one behind | the back to a wall |
| **Golem** | Old Workings | cannot be thrown, throws boulders | a boulder, thrown back |
| **Slider** | Ice Halls | makes the floor smooth, and slides | letting it miss |
| **Sweeper** | Ice Halls | sweeps lamps out, and hurts nobody. Given ones it cannot | being quick, or kind |
| **Shade** | Ice Halls | is there only where no light is | a lamp |
| **The goat** | where she likes | throws whoever turns the back to her | food |
| **Warden** | everywhere, after the Turn | walks slowly along the way out, shuts doors, and pushes one out of the room | not a fight. See below |

**The Warden** cannot be hurt. It hears running, sees flames, and comes through walls by its own doors, with steps that one hears two rooms before. It takes whoever it
catches by the collar and puts them down at the last given lamp of the floor, or at its stairs if there is none, without what they carried. That lies where it was, and it takes about a minute to
get it back. So it costs time and nerves and no health. It can be sent off with a bell, held up by a plank, thrown nothing at, and stopped by any given lamp.

## Losing

At no health one wakes at the last given lamp of the floor, with half the health and no flames, once for each lamp. Without one, the mission is over: a stair, daylight, Vail with a
form. Half of the loot is kept. The contract stays open, and the next try gets other halls. After two lost tries at a contract of the story Vail sends a guest along, and
says nothing about it.

## For everybody

Text at two speeds. Holding can be switched to pressing for the guard. A choice of calm Wardens, half as fast. No reaction is asked for within less than 24 ticks. No
sign is by colour or sound alone.
