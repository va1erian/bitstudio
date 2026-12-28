# Building it

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · [World](world.md) · **Production** · [Reviews](reviews.md)

How the finished game is made, what it leans on in Rivet, and which limits it touches. The
numbers come from `rivet size examples/emberfall`, which tells the present ones.

## What it shows of Rivet

A game that needs all of a language is a better argument than ten demos. Each row is a part of
Rivet, with the scene in which one *sees* it.

| Rivet | Where |
|---|---|
| Scripts that wait: `say(..)` returns when it was read | every scene; a fight is one long function |
| `script` values in components | who is spoken to, what is stepped on |
| Entities, queries, systems | ushers who look, the cart and its rails, foes that are seen |
| Things in maps, placed in the editor | chests, people, signs, foes, and all that lies on the rails: see [below](#what-stands-in-an-area) |
| Stages | 78 places, each with all of the video memory |
| Tiles over sprites | walking behind things; rays of light; the dark around the lantern |
| `gradient` | the day over Brightholm, the cold behind the engine, the sky that gets lighter with each flame |
| `scroll_lines` | the mine behind the cart, the haze of the lair |
| `fade` | between areas; cities without a flame are dimmer |
| Letters of their own width | 30,000 words |
| `save` | three slots |
| `pad2` | the second player |
| One source, three machines | all of it |

**Not used:** the canvas, as its tiles are set aside in every stage; and events, which the design
wanted for the notebook. A script that pays a debt says so, and that is enough.

## Limits

| | Of | |
|---|---|---|
| Tiles of a Mega Drive's video memory | 48 KB | full in the fullest stage |
| Sprite tiles of a Super Nintendo | 16 KB | full in the fullest stage. That is why some houses, streets and crews have stages of their own |
| Sound memory of a Super Nintendo | 64 KB | 95%. The recordings are shortened until they fit: this is step 4 of 10, and nothing may push it further |
| Components of its own | 27 | all used. Something new has to share one |
| Tiles of all paintings together | 65,535 | nearly all |
| Mega Drive ROM | 2 MiB | 1.7 MB. A cartridge that saves has no more, as save memory begins there |
| Super Nintendo ROM | 4 MiB | 1.8 MB |
| Entities at once | 64 | things that are far away are not there |

- **An area has about 860 tiles**, tops included, or a Super Nintendo has no room for its letters.
- **The three fighters are one sheet.** A guest, or an evening on which somebody is missing, has
  a sheet of its own in the same place.

### Saved games

What is kept has `@saved` before it, where it is declared: 285 bytes. `save.rv` has what the ranges
cannot say, such as that nobody has more health than their most. How
saving works on each machine is in the [save plan](../../../docs/save-plan.md).

- What is read back is not trusted: each number that counts something or finds a place in a list is
  brought into its range. The place is the number of a crystal, so nobody can be put into a wall.
- When what is kept changes, a new `Flag` too, older saves are no longer offered. After a release, what is
  new gets `since 2` and leaves them good; new flags are then an enum of their own.
- Trying a boss again needs no saved game, only a copy of health, magic, bag and pool
  (`src/bosses.rv`).

### What stands in an area

A map also says what is placed in it, and the map editor shows and moves it. The code has a function
for each kind, with `@place` before it (most are in `src/placed.rv`), and the map a line for each
thing:

```text
thing treasure 208 528 flag=Flag::ChestWoods item=Item::Dew
thing cold_light 448 208 group=Group::Tundra
```

| What | Life | |
|---|---|---|
| foes that are seen, and Collectors | `again` | beaten, they are gone, and back the next time one comes by |
| chests, signs, people | `near` | not there costs no entity |
| whom a script calls from far away, bosses, all that changes with a scene | `always` | a script must not wait for somebody who is not there |

A level forgets, so what is taken or beaten for good is a flag. A thing whose flag does not fit gives
`none`. All houses of a town share one map, so a thing in it names its house.

### Sound

Brightholm, Low Harbour, the Long Night, the tower and the Lender have songs of their own, which use
the instruments there were, as a new one costs more than a song. Hearthrow has no music, only a
broom.

## Files

No file reaches 500 lines. `src/main.rv` says what each is for; the story is in `src/story_*.rv`,
a few for each chapter. Pictures and maps are made by `tools/emberfall_art`, as the
[README](../README.md#pictures) tells.

## Tests

They play the game itself. What needs only its rules and its scripts is in [`tests`](../tests), in Rivet:
`rivet test examples/emberfall` takes a second. A test there begins right before what it is about: a
debt, a scene, the ride, a step onto the ice.

The others are in `crates/rivet-project/tests/emberfall`: they walk through whole chapters, look at
pictures, listen, compare the consoles, or switch the machine off and on.

- **From the dice to the last picture** (`run.rs`), once with each city first. The bot plays as a
  sensible player would: it opens chests, talks to people, buys and equips, breaks announced blows,
  tries a boss again, and trains after losing. It is never handed levels, gold or flags. The test
  fails if a level is more than one short of the one planned before a boss. To measure, ask for
  more runs and read the table:
  `EMBERFALL_RUNS=12 cargo test --release -p rivet-project --test emberfall can_be_played -- --nocapture`
- **By chapters** that begin in the middle, with a bot that knows the way (`story.rs`,
  `brightholm.rs`, `oster.rs`, `low.rs`, `hearthrow.rs`, `night.rs`, `passing.rs`).
- **Balance** (`balance.rs`): hundreds of fights for each boss and each way to play, with the rules
  of the game and without its pictures.
- **Whoever does not follow the way:** every cell from which one could not get back (`reach.rs`), buttons at
  random (`monkey.rs`), and a journey that goes on from every crystal (`continues.rs`).
- **Saves:** every value at its limits, damaged ones, and old versions (`saves.rs`, `journeys.rs`).
- **Both consoles** show the same pictures (`pictures.rs`), in time (`smooth.rs`).
- **Words** (`words.rs`): a name without a speaker, a message of more than three windows, a word that
  nobody says; and `lent_and_given.txt` has every sentence with one of these two, and who says
  it, as the story hangs on it.
