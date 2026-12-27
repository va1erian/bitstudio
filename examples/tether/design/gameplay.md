# The gameplay

[Overview](README.md) · [Story](story.md) · **Gameplay** · [World](world.md) · [Production](production.md) · [Reviews](reviews.md)

## Three buttons

| Button | | From |
|---|---|---|
| left, right | run; on the cable, swing | *(there)* |
| B | throw the hook, and **hold** on for as long as it is held | *(there)* |
| A | jump; on the cable, let go with a leap | *(there)* |
| up, down | reel in and out | *(there)* |
| C | **tie** this end of the cable where the robot stands | level 4-1 |

All that is there stays as it is. **Letting go is letting go of B**, and A is the same with a leap. The title says
"A JUMP, LET GO" today and will say "A JUMP", so that the words are left for the end.

### What the robot can do

*Simulated*, with throwaway code, by the rules of `robot.rv` and `cable.rv`, without walls. A swing here is one that
works even if B is pressed 4 frames and let go 4 frames too early or too late, so it is what a good
player can rely on, and not a record. Cells are 8 pixels.

| | Jump, high | Jump, far | One swing, far |
|---|---|---|---|
| Normal | 48 px, 6 cells | 101 px, 12 cells | 404 px, 50 cells |
| Half the gravity: water, thin air | 98 px, 12 cells | 204 px, 25 cells | 585 px, 73 cells |
| A third | 155 px, 19 cells | 322 px, 40 cells | 1045 px, 130 cells |
| Half the cable, level 5-2 | as normal | as normal | 193 px, 24 cells |

Three rules for levels follow:

- **A gap for one swing is 14 to 30 cells wide.** Below that one jumps, and a wider one does not fit on
  the screen of a Super Nintendo, which shows 32. With a second hook in sight any width is possible.
- **Half is the lowest gravity in the open.** With a third of it one leap goes over four screens of a Super
  Nintendo, and the player lands blind. Less than half belongs in closed rooms and tall shafts.
- **Speed comes from swinging, not from being pulled.** The winch moves the robot, but gives him no speed unless he
  swings. What carries him, a trolley or a kite, has to give him its own when he lets go. That is new.

## Tying

The one new power. While the hook holds and his feet touch the ground, **C ties his end there**, without
stopping his run. The winch lifts him when the hook takes hold, so holding C lets the cable out until his feet are down,
and ties it then. Now there is a line between two points, and his hands are free.

| A tied line is | |
|---|---|
| a bowstring | who falls on it is thrown off at a right angle to it, at the robot's highest speed: twice as high as a jump, or 24 cells far *(calculated)*. **So one aims by where one ties.** A hook behind him throws him forwards |
| a snare | what walks into it falls |
| an anchor | what the hook is in stays there: a kite, a weight, a roof that wants to fly |

- **B throws again** while a line is tied, and the old line comes undone when the new hook *holds*. So one can go
  from a tied kite to the next. C once more unties it as well. What is still held of B from before the knot does nothing.
- **Never more than one line holds,** which makes it a decision, and keeps it affordable. Only a cable
  without a bend can be tied.
- **It is no bridge.** The first draft had one, and slides. But the cable is 18 cells long, a jump goes over
  12, and the hook never flies down: there was nothing to bridge, and every slide led back.

It is the plot as a rule. It is the best tool in the game, and Halyard is right to be proud of it.
In world 6 the player ties down what wants to go up, and runs out of line. In the last scene there is
nothing to tie.

## A new idea every few minutes

Each is **taught** where nothing can go wrong, and **used**. Most come back. Minutes are those of a
mastered run.

| At | Level | Idea | Comes back |
|---|---|---|---|
| 0:00 | 1-1 | the swing: a gap, a beam, and no words | always |
| 1:40 | 1-2 | the winch makes a swing faster; drones | always |
| 3:20 | 1-3 | corners to bend around; glass, on which nothing holds; the machine *(all there)* | 3-3, 6-2 |
| 6:30 | 2-1 | **pulling**: levers, crates and gates | everywhere |
| 8:50 | 2-2 | **trolleys**: a hook that travels | 5-1, 7-1 |
| 11:10 | 2-3 | **the tide**, and half the weight under water | 6-1, 7-1 |
| 15:30 | 3-1 | **lamps**: it is light for as long as one holds on | the Mole |
| 17:50 | 3-2 | **the snare**: a tight cable trips what walks into it; rotten beams | the Mole, 4-1, 6-1 |
| 20:10 | 3-3 | **winding**: a wheel that a swing turns, and around a post and off again like a sling | Splice, 5-3 |
| 24:30 | 4-1 | **tying**, and the bowstring | from here on |
| 27:00 | 4-2 | **wind**, and **kites** that carry one up | 4-3, 7-1 |
| 29:30 | 4-3 | the storm: everything so far, against the wind | |
| 32:00 | | **a race** | |
| 34:00 | 5-1 | **counterweights**, which one can tie down | 5-3 |
| 36:20 | 5-2 | **the short cable** | |
| 38:40 | 5-3 | the climb: from here on no level explains anything | |
| 42:00 | | **the tower tips over**, with everybody in it | |
| 43:30 | 6-1 | **loose things**, and **the pull** of the moon | 7-1 |
| 46:00 | 6-2 | world 1 from right to left | |
| 48:30 | | **a swing that moves something huge** | the last swing |
| 50:30 | 7-1 | **thin air** | 7-3 |
| 53:10 | 7-2 | **a second hand** that holds or lets go | 7-3 |
| 55:20 | 7-3 | the moon: the second hand, in thin air | |

### World 2

- **Pulling.** The hook goes into a lever, a crate or a gate, and the winch pulls it along its rail.
  It moves on one axis and stops at two ends, so it costs one number. A crate becomes a step, and then
  a cover against drones, and then something to drop on one.
- **Trolleys** run on a beam and take along whatever hangs from them. The first is slow. The third
  goes past a wall, so one has to shorten the cable in time. *What moves hangs in the open:* a cable
  on something that moves does not bend, and lets go if a corner comes between.
- **The tide** rises and falls on a clock the player starts: hooking a buoy brings the sea in for 12 seconds. Under water everything has half the
  weight, so jumps are twice as high and swings slow. So water is not the danger. It is a lift that
  one calls, and what lies on the ground at low water is the prize.

### World 3

- **Lamps.** The picture is dimmed to a third, so that one sees that there is something, and not what. When the hook holds
  on to a lamp, the light goes on; when it lets go, it fades within two seconds. So one sees the way only while one
  hangs there, and then has to remember it. It costs one `screen.fade`, and dims the robot
  too, so how dark it can be is tried in a room first.
- **The snare.** What walks trips over a tight cable. One drops down on the far side of a post, the
  miners' runaway drill comes, and the cable between post and hand does the rest. *Rotten beams* hold
  for one second and then break. They ask for a rhythm, and not for courage.
- **Winding.** The best thing that the cable can do has a level of its own. Around a post and off again, one comes
  out faster than one went in. Around two posts, and one leaves in a direction in which nobody can jump. That is
  what `cable.rv` has always done. New is **the wheel:** whoever swings on it turns it, and its chain runs to a gate in sight and pulls it up.
  It was a drum at first, on which one had to wind oneself up and come off again, and
  [nobody could tell what moved the gate](production.md#what-a-person-said).

### World 4

- **Wind** pushes to one side, and flags show it half a second ahead. With it, swings go further
  than any gap before; against it one stays low and pulls oneself from hook to hook.
- **Kites** rise when somebody hangs from them, and sink when nobody does. Tied to the ground one stays
  up, and from it one reaches the next.

### World 5

- **Counterweights.** Two platforms on one rope. The robot is as heavy as a crate, so standing on one lifts
  the other, and pulling at one from above lifts the one he stands on. A tied line keeps one where it is. Three rooms with it, no more.
- **The short cable.** The tower's winders take half of it: 74 pixels in place of 148. Every habit is wrong by
  half. At the end of the level one gets it back, in front of the widest gap of the game.
- **The tower tips over.** After Splice there are thirty seconds without a new rule and without a pause: the way down,
  out of a building that leans. What pulls is the number of the wind, a little more with every room, and the furniture comes along.

### World 6

- **Loose things.** Roofs lie where they always lay. What is stepped on or hooked comes loose and rises,
  slowly. So a way can be used once, unless one ties it down in time.
- **The pull.** Behind each beacon it begins anew: dust and litter rise, and
  two seconds later everything weighs half for a while. Whoever jumps then reaches roofs that seemed to be
  scenery in world 1.
- **From right to left.** 6-2 leads through world 1 from its last yard to its first roof, dry, dark
  and with the pull. The machine is not in its yard any more: it came off, drifted over the whole city, and has got caught
  on the roof on which the game began. One knows the rooms, and learns how much one has learnt.

### World 7

- **Thin air.** The weight falls from beacon to beacon, from normal to a third, in one long shaft with walls.
- **The second hand.** Splice, who has just been saved, holds the other end. **B closes the hand of whoever swings, and
  as soon as it has hold of something the other one opens.** A opens it without that, and throws both. So the two swing each other from rock to
  rock: one hangs, one holds, and then the other way round. It was B for one and C for the other at first, which is
  [too much for one thumb](production.md#what-a-person-said). Tying is over: Splice carries the only knot there is, around its own middle.
- **The moon** is both of these together, and quiet. The last room asks for five throws and catches in a
  row, and has no beacon in it. It is the only one.

### The last swing

**What one sees.** The moon fills the upper half of the screen, with an iron ring at its lowest point.
Far below is the world, round and dark. In between the Main Line ends, torn off its ring, and Splice stands on
that end and holds it. So there is a gap between the moon and the world, one cable wide. Bob throws his hook into the ring and hangs in
the gap. He is all that ties the moon down.

**What one does.** Left and right, as on any cable. He swings, and the moon above him swings the other way,
a little more each time, and creaks. The machine has [taught](#bosses) that this can move something huge, **and without that lesson
nobody knows what to do here**: [it was tried](production.md#what-a-person-said). Once it goes as far as it can, the ring glows whenever the moment is right, as it did there. **Then one lets go**, by B
or by A. As always, whoever lets go flies on. This time something else does too.

- **At speed, near the lowest point,** the moon goes on, over the edge of the picture. Bob falls the other way.
- **Too early, too late or too slow,** and he lands beside Splice, and the moon lurches, the further the better the
  swing was, and comes back into its place. So one sees that it is the letting go that moves it. One throws again. Nothing
  is lost and nothing is said.
- **Whoever does not let go at all** can swing for as long as they like. It is a good place.

One still picture of this scene is drawn before anything else, and shown to people who know nothing of the
game. If they cannot say what holds what, the scene is not understood, and is changed.

## Bosses

None has health and none is hit. Each asks for the idea of its world, three times, in three ways.
Whoever falls begins at the same third again.

| Boss | |
|---|---|
| **The Machine**, 1 | the way there is the fight. One throw ends it *(there)* |
| **The Dredger**, 2 | it digs away the ground on which one stands. Its three plates are pulled off with the winch. The highest can only be reached when the sea is in, so one has to let the water rise around both |
| **The Mole**, 3 | a drill that follows the light. Hold a lamp, and it comes; let go, and it runs on in the dark. Then a tight cable at the right height. Three pillars, and the roof does the rest |
| **The race**, 4 | Splice takes the lower way, and never stops. The upper one is quicker, and needs a bowstring at the right place four times. Its route is a recording, so it does not cheat, and one can lose. There is a rematch at once; after two Hitch says that nobody is counting, and the story goes on either way |
| **Splice**, 5 | it has the hook in its clamp. First it pulls: *slacken* the cable, and it stumbles. Then it leans back: let go, and it flies. At last it stands still and holds: swing around the block that hangs between, twice, and **tie** the end. It is wound up in what it cannot let go of |
| **Waking the Machine**, 6 | the first fight without an opponent. One hangs from it and swings, in time with the pull of the moon, until it swings too, and its weight falls into the brake. It is the same movement as in the first minute, with a house on the other end |
| **The whip**, 7, before 7-2 | the harbour's Line has torn, and Splice hangs on its end. One reads its swing, meets it on the way, and ties *its* end to the Main Line. It is no fight, and is meant to feel like one until the last second |

## An arcade game

- **Par.** At the end of a level: time, cells, and the par. Under par there is a mark on the map.
- **The run.** From the title, all levels in a row with one clock, scenes left out if one
  likes. It is what the hour is made for.
- **The fast way never waits.** What has a clock is started by the player, by a buoy or a beacon, and starts anew after a fall.
- **Cells** light the windows of the city on the map, about 25 in a level. They are placed where the
  fast line goes, not where one has to search. All cells of a world open its **Loose End**: a section one knows, with
  one rule changed, such as no jump, half a cable, or no ground. Seven of them. They are not in the hour, and need no new
  level.
- **Two routes** in every section: the lower one can be walked and thought through, and the upper one is only
  for those who do not land.

## What polish means

Polish is not an adjective in this plan but a list. A level is finished when it has all of it.

| | |
|---|---|
| **The cable** | hums when it is tight, higher with more speed; creaks before a rotten beam goes; one feels the hook hold: sparks, a small kick of the camera, and a sound that is lower the longer the cable is |
| **The robot** | leans into a run, stretches in the leap, squashes on landing, looks at what he can hook. Idle for ten seconds, he winds the cable around a finger |
| **The camera** | looks further ahead the faster one is, and never moves while a jump is being aimed |
| **A fall** | dark and back in under 45 frames, at the last beacon, facing the right way |
| **The music** | one song for each world, and it does not start again after a fall |
| **The background** | something happens in every world: a tram, a ferry in the mud, a mill, a window in which somebody waters a plant. In world 6 all of them are there again, floating |
| **No late frame** | on any of the three machines, in any room. A [test](production.md#tests) plays every level and says so |
| **First tries** | five people play each level without being told anything, and nobody asks what to do |

The first four are [in the game](../README.md#how-it-feels), in today's level and in all rooms. The others belong to the
levels, and come with them.

## Comfort

- **Saving** happens by itself after each level, in one of three slots.
- **B can be a switch** instead of being held: press to hold, press again to let go. An hour of holding a
  button hurts some hands. In the last swing it is the second press that lets go.
- **The crane.** After eight falls at one place Hitch offers to lift the robot over it. "I am bored
  anyway." It costs the par mark, and nothing else.
- **Drones that only look** can be chosen in the options: they push, and do not daze.
- **Nothing depends on a colour alone,** and what blinks does so less than three times a second.
