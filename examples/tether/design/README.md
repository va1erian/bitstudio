# Tether: the design of the whole game

Status: a proposal. The one level that exists becomes the last of world 1; the rest is not
built. **All of the story is told here, the end included.**

| Page | |
|---|---|
| this one | the game in short, its shape and its pace |
| [story.md](story.md) | the scenario: the secret, the people, seven worlds |
| [gameplay.md](gameplay.md) | the rules, each new idea and when it comes, the bosses, what polish means |
| [world.md](world.md) | the 20 levels, and how a level is built |
| [production.md](production.md) | what it costs, what must be built first, in which order |
| [reviews.md](reviews.md) | what two reviews found, and what became of it |

## In short

- **The game.** An arcade platformer on a Mega Drive, a Super Nintendo and a PC, from one source.
  One robot, one hook, seven worlds, 20 levels. **One hour for somebody who has mastered it,**
  so that it can be played in one sitting, from the title to the end.
- **The story.** A robot breaks the machine that ends the world, and the world is saved. Then the
  moon comes loose. The machine was a brake, and the only thing that kept the moon from being
  wound in. The robot sets out to tie the moon down again, and with every success it hangs
  a little lower. What is wound in cannot be let out again, except from the other end.
- **The idea behind all of it: letting go.** Hold on, let go, and later tie: the three buttons are
  the three sides of the story, and the plot turns on which one is right. A swing teaches it from
  the first minute: whoever lets go at the right moment keeps the speed. So does a moon.
- **The pace.** A new idea every three to four minutes, each taught in a safe place, used, mixed
  with another, and put away before it is dull. Before the middle of the game the cable learns to be tied.
- **What must come first.** Time on the Super Nintendo. Today's level leaves about 8% of a
  frame there, and in its worst frame almost nothing *(measured)*. No new idea fits before that is
  [mended](production.md#time-on-a-super-nintendo). Second, a
  [smaller way to store levels](production.md#room-for-an-hour): as they are now, 32 sections fit, and
  an hour needs about 60.

## Pillars

What does not serve one of these is left out.

1. **The cable is the hero.** Every idea changes what the cable does, or what it can be done to.
   There is no second weapon and no shop.
2. **Speed is earned.** Whoever only wants to arrive can hang, look and think. Whoever has mastered
   it hardly touches the ground. Both go through the same rooms.
3. **Shown, not said.** The robot does not speak. A new idea is a room in which nothing else can be
   done, and not a message. All words of the game fit into 1500.
4. **An idea has four rooms:** safe, dangerous, mixed, turned around. Then it rests until it comes
   back as a part of something else.
5. **A fall costs a moment.** No lives, a beacon for about every ten seconds of a good run, and
   back within a second.

## The shape

Minutes are those of a **mastered** run: nobody falls, nobody searches, and nobody uses a trick that
the level was not made for.

| | World | Begins at | Levels | Playing | Boss | Story | Minutes |
|---|---|---|---|---|---|---|---|
| **I** Hold | 1. Dusk City | 0:00 | 3 | 5 | 0.5 | 1 | 6.5 |
| | 2. Low Water | 6:30 | 3 | 7 | 1.5 | 0.5 | 9 |
| | 3. The Deep Line | 15:30 | 3 | 7 | 1.5 | 0.5 | 9 |
| **II** Tie | 4. The Windworks | 24:30 | 3 | 7.5 | 1.5 | 0.5 | 9.5 |
| | 5. Halyard's Tower | 34:00 | 3 | 7 | 1.5 | 1 | 9.5 |
| **III** Let go | 6. Loose City | 43:30 | 2 | 5 | 1 | 1 | 7 |
| | 7. The Line | 50:30 | 3 | 6.5 | 1.5 | 1.5 | 9.5 |
| | | | **20** | **45** | **9** | **6** | **60** |

It is a line, without a choice of worlds, as every level uses what the ones before have taught.

### What "one hour" means, and how it is kept

Each level has a **par**: the time of a person who knows it well, recorded and not guessed. The
length of the game is the sum of all pars, bosses and scenes. After each world that sum is compared
with the table, and the worlds that follow are cut or filled.

All minutes here are targets. One thing is *measured*: a list of buttons without a wasted
step takes 26 seconds for today's level. The plan counts 33 for a section of that size in world 1, and about 45 later, because
the new ideas make one come back and go around, and because people are not lists of
buttons. That is the weakest number of the plan, and the first to be
[checked with a clock](production.md#to-be-tried-first). The first time through takes perhaps two to two and a half hours; that is a guess until
people have played it.

## The first six minutes, and the last

**First.** The title as it is today, and then the roofs of the city, quiet, with a small moon over
them. Nobody explains anything. There is a gap that is too wide, and a beam above it. Five minutes
later the robot stands before the machine with the red eye, in the level that exists now. The hook
goes in. THE MACHINE IS SILENT. THE WORLD IS SAVED. Cells, seconds. Names begin to roll over the
skyline. In the middle of the third the moon jerks, like something on a string.

**Last.** No foe, no clock, and no words. The moon fills the sky, and the last cable of the world is
in the robot's hand. The player presses left and right, as on every cable for an hour, and the moon
begins to swing. Then there is one thing to do. It is the first thing that the game has taught, and
nobody says what it is: let go.

## Decisions

These choices would be costly to change later.

| Choice | Decided | Not taken |
|---|---|---|
| Length | an hour, mastered. An arcade game should fit into an evening, and be played again | two hours: 34 levels and a world of ice. That world is the first thing to add if there is ever a reason |
| The level of today | stays, as the last of world 1, and its ending as a false one | a new beginning that forgets it |
| New powers | one: tying, in level 4-1. Before and after it the robot can do what it always could | something to unlock in each world |
| How it feels | the numbers of `robot.rv` and `cable.rv` are frozen after [step 3](production.md#the-order-of-work), as every level is measured with them | tuning until the end |
| Failing | no lives, and nothing that is taken away | three lives and a *continue* |
| The end | one lets go oneself, and only one friend is there | everybody gathers and gives something. That is how [Emberfall](../../emberfall/design/README.md) ends |
| Bosses | none has health. Each is something one does with the cable | a number of hits |
| The shape of a section | wide or tall, never both | free scrolling in all directions |
