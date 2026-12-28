# Clay Rally: the design of the whole game

Status: [steps 0 to 3](production.md#the-order-of-work) are built: the car, the drift, the spurt, jumps and grounds, five
rivals in cars of their own, and items, on First Furrow, on Long Drop and on a grey track. The rest is a proposal. "Today" on these pages is the game before that.

| Page | |
|---|---|
| this one | the game in short, its shape and its pace |
| [gameplay.md](gameplay.md) | driving, drifting, jumping, items, the five rivals, the modes |
| [tracks.md](tracks.md) | the eight tracks, drawn and timed, and the four places they are in |
| [presentation.md](presentation.md) | clay, camera, signs, sound, the screens between races, what polish means |
| [production.md](production.md) | what it costs, what must be built first, in which order |
| [reviews.md](reviews.md) | what two reviews found, and what became of it |

## In short

- **The game.** An arcade racer on a Mega Drive, a Super Nintendo and a PC, from one source. Six clay
  cars, eight tracks in four places, three cups. A race takes about a minute and a half, and a cup about eight minutes.
- **What is wrong today.** The fastest way around the track is to hold A and steer. *Measured:* a search for the best lap
  never brakes once. So there is nothing to learn, and nothing to get wrong. The rivals differ in
  one number, their speed, and two of them share each colour.
- **The idea behind all of it: a slide pays.** The car gets faster than it can turn. Whoever throws it sideways in time gets
  around, and leaves the corner with a **spurt**. Everything else that is good, a clean landing, a
  start, a slipstream, pays in the same coin. *Searched:* that makes a lap 6 to 12% faster, on every one of the eight tracks, and 10% on First Furrow as it was built.
- **The rivals are people.** Bruno pushes, Clara is perfect, Diego shows off, Emma waits with something nasty, and Frank
  is slow until it matters. One sees from the way a car drives whose it is.
- **There is no story.** What there is instead is clay: everything can be squashed, and everything pops back.
- **What must come first.** Room and time. Today's race fills 98 to 100% of all three video memories. Room can be had:
  [six cars in six colours](production.md#sprites) take less of it than three do today. The time is there since
  [the engine draws parts of maps](production.md#the-scenery-is-fast-enough): the camera can go at 3.5 pixels a frame.

## Pillars

What does not serve one of these is left out.

1. **Every corner is a question.** When to throw the car in, and how long to hold it. If the answer is always the same, the
   corner is wrong.
2. **One coin.** There is one reward, the spurt, and one punishment, lost speed. No second meter, no money, no parts to buy.
3. **Nobody is robbed.** Every hit can be seen coming, none costs more than a second, and no rival drives faster than
   its table says.
4. **It is made of clay, and one sees it.** Cars are flattened, not blown up. Nothing in it could also be in a game about metal.
5. **Sixty pictures a second,** on all three machines, on every track, with six cars in one heap. What costs a late frame goes.

## The shape

| | | |
|---|---|---|
| **Cup** | four races, points, a podium | the heart of the game |
| **One race** | any track that is open, with the rivals, and [a dare](gameplay.md#cups) | for five minutes |
| **Against the clock** | alone, against one's own best lap, driven by a pale car | for the hundredth evening |
| **Duel** | two players on one screen. Who falls out of the picture loses the round | for a friend on the sofa |

| Cup | Races | Minutes | Opens |
|---|---|---|---|
| **Egg Cup** | the first track of each place | about 8 | at once |
| **Tea Cup** | the second track of each place | about 8 | third or better in the Egg Cup |
| **The Jug** | four of them, the other way round | about 8 | third or better in the Tea Cup |

Each has three hardnesses, **Soft**, **Firm** and **Fired**, which change the rivals and nothing else. So somebody who
is good sees everything in half an hour, and somebody who wants gold three times has nine evenings.

The minutes are [calculated](tracks.md#the-eight-tracks) from laps that a search has driven, and not from people.

## The first race, and the last lap

**First.** Title, driver, go, on Soft, with rivals who wait for whoever is far behind. There is no page that explains anything. The first corner of First Furrow is a half circle, and
steering alone is not enough for it at full speed: the car runs wide, onto the grass, which slows it and does not stop it. The sign of the co-driver
has an **A** beside it. On the inside Diego comes past, sideways, sparks at his wheels, and shoots off. That is the whole
tutorial, and the A is gone after the first drift that pays.

**Last.** A bell, the song a step faster, and Frank, who was fifth. Every track has its best corner within the last
quarter of the lap, so that a race can still turn there.

## Decisions

These choices would be costly to change later.

| Choice | Decided | Not taken |
|---|---|---|
| How a drift works | two angles: where the car goes, and where its nose points | tyres with forces. It needs long multiplications for each car, and feels the same from above |
| What a drift pays | by how far the road has turned under it | by the time, or by how far the car has turned. *Searched:* with both, one weaves down every straight |
| The brake | the same button as the drift: A with a direction slides, A alone brakes | a button of its own. *Searched:* only corners narrower than today's need a brake |
| Rewards | one spurt, whole or half, which does not add up | a meter that is filled and spent |
| The number of cars | six, as today | eight. The sprites of one line of a Super Nintendo are used up by six |
| Items | six, one at a time, all of them seen before they hit | something that finds the leader by itself |
| Rivals | they follow a table of the road, with habits | rivals that drive by the player's rules, which no console has time for |
| Catching up | who is far ahead waits a little. Nobody is made faster | today's 0.12 for those who are behind |
| Tracks | eight, in pieces of 128 pixels, each with a sheet of its own | twelve. There is [room for them](production.md#room-for-eight-tracks), and eight are as many as can be made well |
| The pale car | places, four times a second | the buttons of the lap, which need the whole state of the race beside them |
| Two players | one picture for both | a split screen, which needs four playfields |
| Handling | the numbers are frozen after [step 3](production.md#the-order-of-work), when every ground, jump and item has been in them once | freezing them after the first drift, or never |
