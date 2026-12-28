# The gameplay

[Overview](README.md) · **Gameplay** · [Tracks](tracks.md) · [Presentation](presentation.md) · [Production](production.md) · [Reviews](reviews.md)

*(there)* marks what the game does today. *Searched* marks what comes from a throwaway search for the fastest
lap: it tries all buttons every 8 frames and keeps the best few hundred states. It repeats to about 3%, drives better
than people do, and knows nothing of rivals, items and jumps.

**Built in [step 1](production.md#the-order-of-work):** the buttons but for the item, the drift, the spurt, jumps, and the ground. All numbers are in
`handling.rv`. Where they changed when somebody drove, it says so. *Modelled* marks what comes from
[`novice.py`](../README.md#how-fast-is-it), a driver with slow hands who sees a little of the road. It is no person either.

## Buttons

| Button | | |
|---|---|---|
| **B, the middle one** | drive | A today |
| left, right | steer; in the air, spin | steering is there |
| **A with a direction, at speed** | **drift**, for as long as A is held | new |
| A alone | brake, then go back | B today |
| C | use the item | new |
| Start | pause | today it leaves the race at once |

The thumb rests on B and rolls to A for a drift or to C for an item, and never has to reach across a button. A Super Nintendo
has more of them, so there the item is on a shoulder as well.

## Why today's game is flat

*Calculated* from `cars.rv` and `drivers.rv`: at top speed the car turns in a circle of 27 pixels. The tightest corner of the track
has 64. So the car always turns more than twice as well as it must. *Searched:* the best lap takes 34.9 seconds, and is
the same with the brake taken out of the game.

Two numbers change that:

| | Today | New |
|---|---|---|
| Top speed, pixels a frame | 2.0 | 2.6, and 3.1 in a spurt |
| Circle at top speed | 27 px | about 156 px. At half the speed it is 21 |

Now the corner is tighter than the car, and there are three ways around it: slow down, run wide, or drift.

## The drift

**What it is.** The car has two angles: where it *goes*, and where its nose *points*. In a drift the tyres let go. The tail
swings out like a pendulum, too far and back, and the car slides on as it went. Only then the tyres begin to pull it to
where it points. So a player steers the tail, and the car follows late:

| *Measured* on open ground, A and a direction for 6 frames and then only A | The nose is off by | The car has turned by |
|---|---|---|
| after 12 frames | 63 degrees | 15 |
| after 24 frames | 49 | 40 |
| while it lasts | 51 | 4 more in each step |

| | |
|---|---|
| Begins | A and a direction, at more than 1.6 pixels a frame. The direction is fixed until the drift ends. One begins it before the corner, as the car runs wide at first |
| Steering | into the corner the tail hangs out by 73 degrees, with nothing pressed by 51, against it by 17. *Calculated,* those are circles of 42, 66 and 207 pixels |
| Speed | 96, 92 or 85% of the top speed, and least with the tail furthest out. So a drift that is not needed costs |
| Ends | when A is let go, when the car is hit, or below 1.6. The tail swings back, and until then the car still turns a bit |
| Pays | by how far **the road** has turned under it. After three quarters of a quarter circle sparks turn yellow: half a spurt. After most of a half circle orange: a whole one |

**The road pays, not the clock.** The first draft paid after 0.6 seconds of drifting. Then a player weaves from side to side
down a straight, 83% of it sideways, and is faster for it, *searched* with a choice every 4 frames. Paid by how far the car itself has turned, it is no better: 70%. So a
drift is worth what the table of the road says about the stops that it has passed, in its own direction: 48 of 256 for
yellow, 107 for orange. A straight has no turn in it, so there is nothing to earn. The search found no
drift there at all, not with the choice every 4 frames, and not on ice. A corner that goes the other way takes the pay back, so a left and a right are two
drifts and not one.

**Holding A is enough for a round corner.** The first draft had circles of 28, 39 and 78 pixels. The search liked them, but a corner has 64,
so one had to steer against each drift from beginning to end. *Modelled:* a third of the time on the grass, no whole spurt, and 40 seconds for a lap that
takes 33 without any drift. Now the car follows the corner by itself, one steers to correct it, and the same driver takes 27.

**The slide came later.** Until step 3 a drift turned the car at once, by one of three amounts, and the nose was only drawn at an
angle. Who played it called that "closer to a turn more button", and "a bit stiff". With the slide the best lap is as fast as before
within 1%. *Modelled:* the driver with slow hands got onto the grass for up to a fifth of the time, until they looked at where the nose
points and began a drift a stop earlier. Then they are as fast as before within 3%, and never on the grass.

**Does it work?** *Searched* on all eight [tracks](tracks.md#the-eight-tracks): a lap with drifts is **6 to 12% faster** than one without.
On First Furrow, with the numbers as built, it is 21.0 seconds in place of 23.4, or 10%, and 40% of it sideways. The other seven were searched with the
circles of the first draft. It is what a good player has over somebody who does not
drift, and far more than what separates the rivals.

**The brake hardly matters** in round corners like today's, which is why it shares a button. It does matter in the [sharp
one](tracks.md#what-a-track-is-made-of) that two tracks have: around a half circle of 32 pixels one is 17% slower without it.

## The spurt

There is one reward in the game, and it always looks, sounds and works the same: 0.5 more speed for 120 frames, or 40 for
a half one. That is 60 pixels gained, or 20: more than two cars' lengths, enough for a pass. It does not add up. A new one begins anew,
but a half one does not shorten a whole one. The first draft had 80 for a whole one. *Searched:* then two short drifts through a half circle were worth as much as a long one.

| From | How | |
|---|---|---|
| a drift | see above | half, whole |
| a landing | after a jump with a whole turn in the air | half |
| the start | B pressed while the 1 is shown. Earlier, and the wheels spin for half a second | whole |
| a slipstream | three quarters of a second close behind another car. It shows as white lines, and the spurt comes when one pulls out | half |
| a pad on the road | there for everybody, beside the ideal line | half |
| Fire, an item | | whole |

## Jumps

**A mound** on the road throws up whatever drives over it at more than 1.6 pixels a frame.

| | *Calculated* |
|---|---|
| In the air | 44 frames, 29 pixels high at the top |
| How far | 114 pixels at top speed, 136 in a spurt, 70 at 1.6 |
| A road that crosses, with its edges | 64 pixels |
| Take-off before the middle of that road | 40 pixels, inside [the same piece](tracks.md#what-a-track-is-made-of) |

So a car gets over a crossing from 1.8 pixels a frame on, with its middle beyond the edge, and by 42 pixels at top speed.

- **In the air** one does not steer or drive, and touches nothing: no car, no grass, no puddle. So a jump is
  also a way over trouble.
- **The turn is a decision.** A direction pressed anew in the air spins the car for as long as it is held, once around in 24
  frames. Whoever lands within 33 degrees of straight, which leaves a tenth of a second to let go in, after a whole turn, gets half a spurt. Whoever lands crooked loses a third of
  the speed. So one must wait, let go in time, and look at the car. It needs no picture, as the car has 16 headings already.
- **Too slow is no fall.** Who does not get over a crossing lands on it, among the others.
- **Landing on a car** flattens it. Its driver sees a shadow come, and it is the best thing one can do with a Spring.
- **Where:** over a road that crosses, over water, onto a ledge that saves half a corner. A mound looks the same from
  both sides, so it works the other way round as well. What comes down on one does not go up again.

*Tried* in a copy of the game: all six cars with a drift angle and a jump, of 32 frames then. One sees at once that a car is in the air, because its shadow
stays on the road. The cost is in [production](production.md#time-on-a-super-nintendo).

![Cars in the air above their shadows, from the trial](jump.png)

## The ground

`surface` tells what a car drives on, from the number of the tile. Today it knows road, grass and solid things. What a surface does is a row of numbers, so
a new one costs no time:

| | Speed | Steering | Where |
|---|---|---|---|
| Road, solid | *(there)* | *(there)* | everywhere |
| Verge, 12 pixels beside the road | down to 1.8, and a drift goes on | as on the road | everywhere |
| Grass behind it | down to 1.2, in a spurt as well. Today it is 0.8 | *(there)* | everywhere |
| Mud | down to 1.6, less in a spurt | as on the road | Meadow |
| Gravel, in place of the verge | falls slower than on grass | as on the road | Quarry |
| Water | 2.3 in the first lap, 1.9 in the second, 1.5 in the third. It washes off what sticks to a car | as on the road | Shore |
| Ice | as on the road | answers half as fast, and a drift costs no speed | Frost |
| Pad | half a spurt | | some tracks |
| Mound | a jump | | some tracks |

**A wheel on the grass is not a crash.** With today's grass a drift that ends a little too far out is over at once, and so is the speed. A beginner
learns from that not to drift. *Searched:* the kinder grass does not make cutting a corner worth it. The best lap stays the same within the 3%.
But a spurt has to end there. In step 1 it was stronger than the grass at first, and the search spent each one on a short cut.

## Items

A lump with a question mark lies on the road, three side by side, at three places of a lap. Who drives over one gets an item. It is back
after four seconds. **One item at a time, and one button.**

| Item | What it does | What one can do about it |
|---|---|---|
| **Lump** | a ball of clay that rolls ahead along the road, in the lane in which it was thrown, and flattens the first car it meets | change the lane, jump, glaze |
| **Slip** | a puddle of oily clay behind the car. Who drives in slides on without steering for a second | look ahead, jump. It dries after 12 seconds |
| **Spring** | a jump, at any moment | |
| **Glaze** | a shine for five seconds. The next thing slides off | wait until it is gone |
| **Fire** | a spurt, at any moment | get into the slipstream |
| **Roller** | four seconds as a rolling pin: a little faster, and everyone it touches is flat | get out of the way. One sees its sign at the lower edge before it comes, and hears it |

**What one gets depends on the place,** so that items close a race up and nothing else has to:

| Place | Slip | Glaze | Spring | Lump | Fire | Roller |
|---|---|---|---|---|---|---|
| 1 | 4 of 8 | 2 | 2 | | | |
| 2 and 3 | 2 | 1 | 2 | 3 | | |
| 4 and 5 | | | 2 | 3 | 3 | |
| 6 | | | 1 | 2 | 3 | 2 |

**One Lump and one Roller at a time** are on the way in the whole race, and four Slips lie. That is a [limit of time](production.md#what-an-idea-may-cost), and it also
keeps the road readable. Whoever has another Lump holds it until the first is gone.

**Being hit.** Flat for 50 frames: the car is a disc, rolls on at half its speed, pops up again, and cannot be
hit for two seconds. That costs about a second. Nothing takes away an item, a place or control for longer.

**The leader is never hit from nowhere.** A Lump comes from behind along the road, and its shadow and its sound come first. There is no item that
looks for the first car.

**Hay across a short cut** gives way only to a car in a spurt, to Fire or to a Roller. Then it bursts, and the way is open for whoever follows, until the next lap. That is
Barn Dance's own idea, and a use for a spurt that is not speed.

## The rivals

Today all five do the same thing at five speeds, and each looks at any given other car only **once in 144 frames**: `overtake` compares one
pair every fourth frame, and there are 36. That is why they drive in a heap.

**All of this section is built,** but for items. [What came out differently](#as-built) is at its end.

**They know who is in front.** A list of the cars in the order of the race is kept up to date, by one exchange a frame. Then each rival only has to look at the
one ahead and the one behind, and gets its turn every 12 frames.

**They are quick by a table.** `tools/rally_art` writes for each stop of the road how fast one can be there. A rival's speed
is that, times its own number. They steer as they do today, and lean into a drift where the table is low. So
they do not obey the player's rules, but nobody sees them break one.

### Five people

| | Car | Drives | Weak | One sees |
|---|---|---|---|---|
| **Bruno** | black, heavy | leaves his line to push whoever is beside him, and pushes twice as hard | brakes late, and runs wide in every half circle. The inside is free | steam above the car when he has chosen somebody |
| **Clara** | white | the ideal line, on every lap, and never touches anybody. Uses items only to defend herself | one always knows where she will be. A Slip on her line gets her each time | nothing. That is how one knows her |
| **Diego** | yellow | drifts everywhere, takes every mound and turns in the air. The fastest corners of all | one in six turns goes wrong. He never defends | sparks, long before anybody else has any |
| **Emma** | violet | average, and with a plan: keeps her item for a corner, a crossing, or a car that is about to pass | slowest on a straight. Without an item she is harmless | a note above the car as long as she holds something |
| **Frank** | blue | always starts last, whatever the grid says, sits in slipstreams, and gets faster with every lap | has to be left behind early | on the last lap drops of sweat, above the car that he is after |

And **Ada**, red, is the player, unless they choose somebody else. Then she drives in place of whoever is missing, with the habit of that person: when
the player takes Bruno, somebody still pushes. So there are always five habits on the road.

**As numbers.** A temper is a row of a table, so a sixth or a seventh person is a line of code:

| | Straight | Corners | Lane | Looks for contact | Uses an item | Start |
|---|---|---|---|---|---|---|
| Ada | 97% | 97% | of the one she replaces | the same | the same | good |
| Bruno | 98% | 93% | beside a car | **yes** | at once | good |
| Clara | 97% | 98% | inside | no | when followed | good |
| Diego | 96% | 101%, or a mistake | outside, then in | no | at once | best |
| Emma | 94% | 97% | where the others are | no | **at a bad place for others** | fair |
| Frank | 94, 97, 100% by lap | 96% | behind a car | no | on the last lap | slow |

100% is the speed of the table, which is that of a good player who drifts. Fired adds 3 to all, and Soft takes 6 away: then they are about as
fast as a good player who does *not* drift. These are first guesses, for [step 2](production.md#the-order-of-work) to correct.

**A grudge.** Every rival remembers who hit them last, for ten seconds, and shows it by their sign above the car. Bruno goes after them. Emma keeps her item for them. Clara and Frank keep
away, Diego laughs. It is one byte for each car, and does more for the impression that somebody sits in there than
anything else on this page.

### Fair

- **Nobody gets faster because the player is ahead.** The table is the limit, on every lap, and a test reads it.
- **Who is more than two seconds ahead of the player waits** a little, up to 5%, but not on the last lap. In the very first race it
  is up to 12%, so that it has other cars in it.
- **Rivals get items by the same table,** and use them on each other as well. The player is only one of five for them.
- **The first of the grid is not always the same.** In a cup the grid is the order of the race before, turned around, with Frank
  behind it.

### As built

- **The numbers.** 111, 122, 117, 118, 117 and 107 of 128 on straights, and 111, 125, 120, 121, 121 and 110 in corners, in the order of the
  table above. That is 84 to 98%, and about Soft: the first who played it called it quite challenging, and a rival at 97% leaves
  whoever still learns to drift behind at once. Firm and Fired come [with the options](production.md#the-order-of-work).
- **Days.** Everybody is up to 2.3% better or worse in each race. Without that the same one wins each time.
- **Bruno is not slow in corners,** as he already loses there by running wide. Diego loses by his mistakes, one in eight corners and not one in six.
- **Clara** has to do more than drive her line, or she is in somebody's way all the time. She lets go of the gas behind a car that is close, and
  makes room for one beside her.
- **Emma** has no item yet. Until [step 3](production.md#the-order-of-work) she blocks: she drives where the car behind her wants to go.
- **Frank** gains 3% with each lap, and a spurt after a good second behind somebody.
- **Whoever is hit bears the one behind a grudge,** and in any case Bruno, if he was one of the two. The five have different answers: Bruno goes after them, Frank does not
  sit behind them. Emma's needs an item, and Clara keeps away from everybody anyway.
- **Who is far ahead waits** by an eighth, and not 5%, in every race so far. The difference between the first race and the others needs saved games.
- **They lie in corners** as in a drift, without the rules of one.
- **Ada** drives by herself in the demonstration only, with no habit. That she takes the place of whoever the player chooses comes with the choice.

## The player's car

Whoever one chooses, the numbers of the car change a little, and the habits only matter when a rival sits in it.

| | Top speed | Turning | Weight |
|---|---|---|---|
| Ada | normal | normal | normal |
| Bruno, Frank | +1% | -10% | heavy: pushed by half as much |
| Clara, Emma | normal | +10% | light |
| Diego | -2% | +10%, and sparks come at 40 and 92 of 256 | normal |

*Searched:* Diego's sparks alone make First Furrow 2% faster, which is what his top speed takes away. None of them can earn anything on a straight.

## Cups

9, 6, 4, 3, 2 and 1 points. After each race the table, for as long as one likes, then the next track. One race
in each cup may be driven again, whatever one's place was. At the end stand the first three on the podium, whoever they are.

**Dares.** On the card of each track one of the six dares the player to do something, in one line. Who does it gets that driver's thumb pressed
into the card, for good. It is one counter in a race and one bit in a saved game, and a reason to come back to a track that is won.

| Track | | |
|---|---|---|
| First Furrow | Diego | THREE ORANGE IN ONE LAP |
| Barn Dance | Emma | WIN WITH NOTHING THROWN |
| Long Drop | Diego | TURN ON EVERY LEAP OF A LAP |
| Crossfire | Bruno | TOUCH NOBODY. HA |
| Low Tide | Ada | NO PAD, AND STILL THIRD |
| Driftwood | Diego | FIVE ORANGE IN ONE LAP |
| Thin Ice | Clara | NEVER LEAVE THE ROAD |
| Cold Snap | Frank | BE BEHIND ME AT THE BELL. WIN |

## Against the clock

Alone on the track, with three Fires and no other items. **A pale car** drives one's best lap. It is Clara's white one, or Ada's red when the
player drives Clara, and shows **where** the player was, about four times a second, with a line between: two bytes each time. The first draft kept the buttons and drove the
lap again from them. But the cars begin a lap at speed, on a track whose water rises, so far more than the buttons would have to
be the same. Places need nothing of that, are still right when the handling changes, and [fit into a saved game](production.md#saved-games).

The water on Low Tide stays as in the first lap here.

## Duel

Two players, one picture, and no split screen. The camera stays with whoever is ahead. **Who falls out of the picture loses the
round,** both start again side by side from where the other one is, and five rounds win.
Bruno and Emma drive along, in front, and are in the way.

It suits the machine: a second screen would need two more playfields, and here there is nothing more to draw than in a
race with four cars. It also suits the game, because a drift that goes wrong is decided at once.

## Comfort

- **Back on the road** after a second without getting any further, at the last stop passed *(there, in another form)*.
- **Drifting can be a switch** in the options: press once to begin, again to end.
- **B can be held by the game.** Then two thumbs do for all of it.
- **Nothing depends on colour alone.** Every rival has a number on the grid, a letter in the table and a way of driving,
  and sparks grow as well as change.
- **What blinks** does so less than three times a second.
