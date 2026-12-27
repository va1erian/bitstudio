# Building it

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · [World](world.md) · **Production** · [Reviews](reviews.md)

Numbers marked *measured* come from `rivet size examples/emberfall` and from counting the files at
commit `f67c1c6`; what is said of things in maps, from `main` at `7be4c2e`. All others are
estimates.

## What it shows of Rivet

A game that needs all of a language is a better argument than ten demos. Each row is a part of
Rivet, with the scene in which one *sees* it.

| Rivet | Where | Today |
|---|---|---|
| Scripts that wait: `say(..)` returns when it was read | every scene; the whole of Give is one function | yes |
| `script` values in components | who is spoken to, what is stepped on, what a boss does next | yes |
| Entities, queries, systems | seen foes, guards who look, the beam, falling ice | yes |
| Events | `flame_given`, `debt_paid`: the notebook, the music and the streets hear of it without knowing each other | **new** |
| Things in maps, placed in the editor | chests, people, signs, foes: see [below](#what-stands-in-an-area) | **new** on `main` |
| Stages | more than forty places, each with all of the video memory | yes, 21 |
| Tiles over sprites | walking behind things; the dark around the lantern | the first |
| `gradient` | the day in Brightholm; the sky that gets lighter with each flame | at the dice |
| `bar` | the band of cold that rises behind the Cold Engine | **new** |
| `scroll_lines` | the mine behind the cart | **new** |
| `wave` | the haze of the lair; the Lender's shiver | the first |
| `fade` | the Long Night, in which each fire makes the world a step brighter. Windows get dark too, so it stays above half | only between areas |
| Letters of their own width | 16,000 words | yes |
| Music that keeps its tempo in late frames | the great lamp and the Lender, large scenes that take their time | yes |
| `save` | three slots | **soon** |
| `pad2` | the second player | **new** |
| One source, three machines | all of it | yes |

**The canvas is left out.** A three-dimensional tower would be tempting, but the program has one
canvas, and its tiles are set aside in *every* stage (`all_stages`, in
`rivet-assets/src/packer.rs`), twice over. The areas use all the video memory
there is *(measured: 100% on both consoles)*. If a canvas ever belongs to a stage, the
tower could turn.

## What is in the way

Rivet's limits, what the game takes, and what the whole story would take.

| | Limit | Now, *measured* | The whole game | |
|---|---|---|---|---|
| Texts | 32 KiB | about 21.7 KB, 4400 words | about 80 KB | **too much** |
| Maps, in blocks of 2 by 2 cells | 16384 | 14558 | about 32700 | **too much** |
| Different blocks | 4096 | 3074 | about 7300 | **too much** |
| Tiles of paintings | 32768 | 19779 | about 42700 | **too much** |
| Stages | 32 | 21 | about 45 | **too much** |
| Songs and effects, on a Mega Drive and a PC | 32 KiB | 23.2 KB, 13 songs | 13 songs and 7 more | **too much** |
| Things in one map | 512 | none | about 80 | fits |
| Components of its own | 27 | 15 | about 23 | fits |
| Mega Drive ROM, for a game that saves | 2 MiB | 635 KB | about 1.5 MB | fits |
| Super Nintendo ROM | 4 MiB | 688 KB | about 1.6 MB | fits |
| Mega Drive work RAM | 64 KB | 26.3 KB | about 30 KB | fits |
| Sound memory of the Super Nintendo | 64 KB | 58.5 KB | full | tight, see below |
| A saved game | 1352 bytes | none | about 260 | fits |

All but the stages have one cause: a table has at most 32 KiB, so that every machine can index it
(`MAX_TABLE_BYTES` in `rivet-compiler/src/program.rs`). The new map format changes nothing about
that: a map with things in it has its blocks in the same table. Commit `2094e6b` has shown the way
out for paintings, whose cells go on in a second table. So:

1. **Texts in several tables.** The most urgent: there is room for about 2000 more words, which
   chapters 3 and 4 use up. A text is known by its place in 16 bits (`Context::text`), which
   ends at 64 KB, so for 80 KB that number has to change as well.
2. **Maps in several tables,** each map whole in one of them, and the different blocks in two.
3. **A third table for the tiles of paintings.**
4. **More stages.** Done: `MAX_STAGES` is 128, as tools keep sets of stages in 128 bits.
5. **Notes in several tables,** for the Mega Drive and the PC. A Super Nintendo has a memory of its
   own for them. *Measured* with copies of existing songs: five more fit, at 31.8 KB of 32, and
   with seven the build says "the sounds take more than 32 KiB".

A game can do without 2 to 5 by being smaller. Without 1 there is no story.

### Where the estimates come from

- **Maps:** Brightholm 44x40 cells, Oster 40x40 and its mine 44x42, Low Harbour 44x36, Hearthrow
  48x44, the tower's gallery and six floors 20x16 each, its top and the great lamp 20x18 each, the
  Harbourmaster's house 30x24, and the way of the cart 128x14. That is about 14300 blocks more.
- **One scale:** the ten areas of [the lands](world.md#the-lands) and the deck have 10808 blocks,
  and the two miniatures that go have 7056 *(measured)*. That is about 3750 more.
- **Pictures:** seven new areas of about 1750 tiles, six new scenes of 896, and 1000 for the cart,
  so about 18700 cells. Two sheets for the green land, one for the snow, the deck and the map have
  about 7300, and the two miniatures that go 3136 *(measured)*. Together that is about 22900 more,
  and 5000 tiles of sprites. A tile takes 19.4 bytes of ROM on average today *(measured)*, so that
  is about 540 KB.
- **Stages:** seven areas, nine for fights (three bosses need their own), the cart, two for
  houses, and two for the dark city. Five for the lands, the deck and the map, and two less for
  the miniatures. Areas that share a sheet share a stage, as the houses do.
- **Text:** 16,000 words at 5 bytes, with spaces and points, as today.

### Saved games

Branch `claude/rivet-save` has them: `save.begin`, `save.open`, `save.word` and their like, three
slots, a version and a checksum. Its
[plan](https://github.com/va1erian/bitstudio/blob/claude/rivet-save/docs/save-plan.md) has blue
**crystals** where one saves, seven in the lands there are, and *Continue* on the title. The
design takes that as it is, and adds:

- one crystal in Brightholm, Oster, Low Harbour and Hearthrow, one before each new boss, and one
  at the old shrine;
- before a boss, trying again at once. That needs no saved game, only a copy of health, magic, bag
  and pool in RAM.

| Saved | Bytes |
|---|---|
| up to 160 flags, eight in a byte | 20 |
| three heroes and two guests: level, experience, health, magic, stats, equipment, die | 140 |
| the bag, 48 kinds | 48 |
| the crystal, the boat's harbour, gold, time played, chapter, embers owed | 25 |
| dice den, dice owned, and room to grow | 27 |

- 260 bytes are about 5 frames at the speed the branch documents (3 for 150 bytes, 17 for 1352),
  so saving by itself is not noticed at a change of area.
- What is read back is not trusted: items, areas and places are clamped before they
  are an index, as consoles do not check one. The place is the
  number of a crystal, so nobody can be put into a wall.
- `flags` is a `[bool; 48]`. It stays that way in RAM, and is packed as it is saved.
- **The 2 MiB on a Mega Drive** come from saving as well: above that, save memory and ROM
  would share addresses. That, and not 4 MiB, is the budget for pictures.

### What stands in an area

On `main`, a map also says what is placed in it, and the map editor shows and moves it. The code
has a function for each kind, with `@place` before it, and the map a line for each thing:

```text
thing placed_chest 440 392 item=Item::Tonic flag=Flag::ChestWorld3
thing foe_light 460 440 group=Group::Meadow
```

Today `fill_world` and its like do this with numbers in the code. *Tried* in a copy of Emberfall:
a chest, two foes and a villager who waits for a flag, placed in `world.map`. All three machines
show the same, the foe far away is not made, and it costs 200 bytes of RAM. So:

| What | Life | |
|---|---|---|
| foes that are seen, and Collectors | `again` | beaten, they are gone, and back the next time one comes by |
| chests, signs, people, crystals | `near` | not there costs no entity. The areas can be fuller than `entities = 64` |
| doors and other cells that act when stepped on | `near` | |
| people whom a script calls from far away, bosses | in code, or `always` | a script must not wait for somebody who is not there |

It replaces a part of the program, but three things need care:

1. **A level forgets.** `things.open` makes everything wait again, so what is taken or beaten for
   good stays in `flags`.
2. **Who depends on a flag** gives `none` as long as it is not set, and is asked again while the
   camera is near. An `always` thing is asked only once.
3. **Houses share one map.** A thing in it needs the number of its house, or its people stay in
   code, as today.

`enter_area` calls `things.open` after it has cleared the area, and `follow_leader` calls
`things.look`. During a fight nobody looks, so nobody goes.

### Sound

The driver and the 13 songs take 14 KB of the Super Nintendo's sound memory, and recordings of the
instruments the other 45 KB *(measured)*. With five songs more it is at 98% and the recordings
stay as they are *(measured)*. Seven are wished for:

> Brightholm, Low Harbour, the Long Night, the tower and the Lender first; then Oster and Eira.

The last two wait for step 0. Until then Oster has the song of the mountains, and Eira that of the
tower. All use the instruments there are, as a new one costs more than a song. The Long Night is
the city's song at half the speed, for one voice. Hearthrow has no music, only a broom.

### Video memory

- An area may have about **860 tiles** on a Super Nintendo, tops included, or its letters have no
  room. Dice for the trials need 24 of them, and the city uses all 860 already: it has to give up
  24, or its trials happen in houses.
- **Sprites:** the fullest stage has 15.8 of 16 KB *(measured)*. The three fighters are one sheet
  of 288 tiles. It has to be cut into one for each hero, so that a stage can hold a guest instead.
  Seen foes are one small light for all kinds, not a picture of each.

## To be tried first

Each of these can turn out badly, so a throwaway program answers it before anything is
drawn for it.

| Question | Good enough | If not |
|---|---|---|
| The dark: covering `front` around a leader who walks, in both directions | 60 frames a second on both consoles, no torn edge. A step sideways already redraws 31 rows of *both* layers, about four blanks of 15 rows. In the dark the tops are not drawn at all, and `front` belongs to the darkness | the circle moves with every second step |
| The cart: bands, rails and jumps | 60 on both | fewer bands |
| Embers: do people use C without being told twice? | five of five testers do by the wyrm | embers are an order of their own |
| Breaking: do people borrow for it? | they do against the Harbourmaster, without being told | her announced blow says it louder |
| Sound memory with 20 songs | no instrument sounds wrong | five new songs |
| How long are chapters 1 to 3 really? | 90 to 110 minutes | cut or fill the later ones |

## The order of work

Each step ends with a game that can be played from the start to a real end.

| Step | What | Done when |
|---|---|---|
| **0. Room** | the five limits above; saving merged | a test program with 80 KB of text, 33000 blocks, 45 stages and 20 songs runs on all three machines |
| **1. One scale** | the two miniatures [go](world.md#taking-the-miniatures-out); the map of the world and the deck | the game of today plays to its end, and the bot too; nobody has asked for a shorter way |
| **2. The rules** | saving, embers, breaking, trials, dice, the notebook, all in chapters 1 to 3; what stands in the areas moves to the maps | someone plays those with pleasure, and the times are known |
| **3. One city** | Brightholm, with its mirrors, boss, song and spell | it is as good as the game is going to be; its cost is measured, and the estimates are corrected |
| **4. The coast** | Oster and Low Harbour | both orders of 4 and 5 are tested |
| **5. The fall** | Hearthrow, the tower, Eira | |
| **6. The night** | chapter 8, in areas that exist | |
| **7. The gift** (built) | chapter 9, the end, the credits | the bot walks from the boats to the last picture, whether the party was good to people or not |
| **8. Care** | side stories, the second player, balance | |

**If time is short,** leave out Oster first. Nothing hangs on it but a cart, a die and Marn's
visit home, and four and a half hours remain. If Low Harbour has to go as well, the receipt book
lies in Orsola's archive, Vail's auction is held in her hall, and the chapters that remain are 1
to 4 and 7 to 9: just over four hours, and the whole story. The experience of what is missing goes
to the chapters around it.

## Files

What exists stays. No file reaches 500 lines, so each chapter has several.

| File | |
|---|---|
| `embers.rv` | the pool, stoked orders, debts |
| `trials.rv`, `dice.rv` | dice against a stat, lending one; the odd dice |
| `placed.rv` | the functions with `@place` |
| `notebook.rv` | the page of the menu |
| `atlas.rv`, `deck.rv` | the map of the world, and voyages; most of `sail.rv` goes |
| `keep.rv` | what is saved, and the slots |
| `bosses.rv` | the script of each boss; `blows.rv` has 394 lines and gets none of it |
| `ice.rv`, `bell.rv`, `mirrors.rv`, `cart.rv`, `ball.rv`, `dark.rv`, `lantern.rv`, `book.rv` | an idea each, with a system that runs only in its mode |
| `story_bright.rv`, `story_oster.rv`, `story_low.rv`, `story_hearth.rv`, `story_tower.rv`, `story_night.rv`, `story_gift.rv` | who is there and what they say |
| `streets_*.rv` | what the old streets say in each act |

## Tests

- **The bot plays all of it.** `tests/emberfall/bot.rs` plays from the dice to the boat today, by
  chapters that begin in the middle. Every new chapter gets such a test. The probe
  logs flags in two numbers of 30 each; 160 flags need six.
- **One run from the dice to the end of chapter 8**, once with each city first
  (`tests/emberfall/run.rs`). The bot plays as a sensible player would: it opens chests, talks to
  people, buys and equips, breaks announced blows, tries a boss again, and trains after losing. It
  is never handed levels, gold or flags. The test fails if a level is more than one short of the
  one planned before a boss. To measure, ask for more runs and read the table:
  `EMBERFALL_RUNS=12 cargo test --release -p rivet-project --test emberfall can_be_played -- --nocapture`
- **Games of skill** are played with a list of buttons. A bot that wins the cart also proves that
  it can be won.
- **Both consoles** start, win a fight, and show each new idea once, compared by pixels.
- **A save** is read back in each chapter, and a damaged one is refused.
- **Balance** is a test as well: the simulation of [fights](gameplay.md#does-it-work) becomes one
  that plays the real rules on the PC, and fails if a party that borrows to break wins less than
  90 of 100 fights at the level before a boss.
- **Voices.** The texts of each place are read alone, in one go, by somebody who has not written
  them. If they could be swapped with those of another place, they are written again.
- **Lent and given.** A test finds both words in all texts and shows who says them, as the story
  hangs on it.
- **Words.** A test reads all texts and reports a name without a speaker, and messages of more than
  three windows.
