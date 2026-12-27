# Emberfall: the design of the whole game

Status: a proposal. Chapters 1 to 3 are in the game; the rest is being built.
**All of the story is told here, the end included.**

| Page | |
|---|---|
| this one | the game in short, its shape and its pace |
| [story.md](story.md) | the scenario: the secret, the people, nine chapters |
| [gameplay.md](gameplay.md) | the rules, and each new idea by chapter |
| [world.md](world.md) | the lands at one scale, and the map of the world |
| [reviews.md](reviews.md) | what two reviews found, and what became of it |
| [production.md](production.md) | what it shows of Rivet, what it costs, what must be built first, in which order |

## In short

- **The game.** A role-playing game of about five hours on a Mega Drive, a Super
  Nintendo and a PC, from one source. Three diced heroes, seven cities, one fire.
- **The story.** Somebody collects the fires of the world, and says that they were only
  lent. The party sets out to stop a theft, and finds out that the thief is right about
  the debt, and wrong about what it was. What is lent goes out, and what is given stays.
- **The idea behind all of it: lending.** The plot is a loan. The three heroes pay,
  borrow and give. In a fight one can borrow strength, and the foes collect. The quest
  log is a book of debts, and once somebody else reads it. The last fight is won by giving away.
- **The pace.** A new way to play about every quarter of an hour, each small, most of them used
  again.
- **The world.** Everything one walks in has [one scale](world.md), and one area leads into the
  next. The miniature lands of today go. The world as a whole is a painted map, for looking at.
- **What must come first.** Saved games are [on their way](production.md#saved-games), and things
  placed in the map editor [are there](production.md#what-stands-in-an-area). Six numbers of the
  compiler are in the way: texts, maps, their different blocks, painted tiles, stages, and the
  notes of songs. The most urgent is the 32 KiB of texts, as the story needs 2.5 times
  that.

## Pillars

What does not serve one of these is left out.

1. **A cold world, with a voice for each place.** Emberfall is dry, Saltmere grieves, Brightholm
   is brittle, Oster is loud, Low Harbour is a comedy, Hearthrow is almost silent. The third act is
   [solemn](story.md#a-voice-for-each-place), and earns its few smiles. Nobody explains a joke.
2. **Everyone has a reason.** There is no evil in this story, only a debt, and people who
   deal badly with it. Every boss can be understood afterwards.
3. **The dice are the heroes.** The numbers thrown in the first minute matter to the last:
   in fights, at locked doors, and in arguments. The best treasure is a die.
4. **Never the same quarter of an hour twice.** An idea is taught in a safe place, used, mixed
   with another one, and put away before it is dull.
5. **Nothing is lost for long.** Crystals are close, a boss can be tried again at once, and the
   one game of reflexes can be passed over.

## The shape

| | Chapter | Where | Minutes | Level at the end | |
|---|---|---|---|---|---|
| **I** | 1. The Cold Brazier | Emberfall, the Gate Road, the mountains, the castle | 40 | 3 | exists |
| | 2. The Wyrm | the bridge, the East Road, the cave | 30 | 5 | exists |
| **II** | 3. A Harbour of a Hundred Lamps | the Landing, the Frostmark, Saltmere | 30 | 6 | in part |
| | 4. Daylight, by the Hour | Brightholm | 35 | 7 | new |
| | 5. The Engine that Ran on Cold | Oster and its mine | 35 | 8 | new |
| | 6. Sold to the Gentleman | Low Harbour | 30 | 9 | new |
| | 7. The City That Asked | Hearthrow, the tower of ice | 40 | 10 | new |
| **III** | 8. The Long Night | home, in the dark | 30 | 11 | new, in areas that exist |
| | 9. All Our Fires | everywhere, then the tower | 40 | 12 | new |

That is 310 minutes. The minutes are targets and not measurements: chapters 1 to 3 have to be
played by people with a watch before the others are cut to size. About 80 of the
minutes are reading: 16,000 words at 200 a minute. Side stories come on top, about an hour.

Chapters 4 and 5 can be played in either order. Everything else is a line, as a story with
a secret needs one.

```text
 1 ── 2 ── 3 ──┬── 4 ──┬── 6 ── 7 ══ the fires go out ══ 8 ── 9
               └── 5 ──┘
  a theft        whose fire is it?     the thief was right      giving it away
```

## The first ten minutes, and the last

**First.** Title, dice, the city with its cold brazier: all as today. New is a polite gentleman
with a white glove, who stands in the way before the first step: "Excuse me. Have you got a
light?" Nobody has. He lifts his hat, and is gone. He is the thief's collector. In the middle of
the game somebody asks the same, and it costs everything.

**Last.** Every window in Emberfall is lit. The player walks through the city, and through a
few places with old friends in them. At the gate stands the gentleman, with a pipe.
"Excuse me," he says. "Have you got a light?" The game asks: Yes, or No. Whatever one
chooses, Bran gives him one. His own does not get any smaller.

## Decisions

These choices would be costly to change later. They are settled.

| Choice | Decided | Not taken |
|---|---|---|
| The third hero | Finn has to join before the king's boat sails, as his family is part of the plot | he stays optional, and his story becomes a side story |
| Random fights | they stay in the old lands; beyond the sea foes are seen before they are met | random everywhere |
| The scale of the lands | one for all areas, and a map of the world that nobody walks on | a miniature land between the cities, with giants in it |
| Games of reflexes | one, the mine cart, and it can be passed over | none |
| The rule of fire | what is lent goes out, what is given stays | the rule of the book in the castle, and a twist that everyone has guessed |
| Eira | is not beaten down: one strikes the book in her hand | a last boss with health |
| The tone | a voice for each place, and a solemn third act | the dry jokes of the first chapters for five hours |
