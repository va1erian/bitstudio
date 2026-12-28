# Plan: saved games in Rivet, and crystals in Emberfall

Status: built, with three slots. [What is marked](#marked-values) came later, and is how a game
saves its variables now; `save.byte` and its relatives stay for the rest. What was tried for the plan is marked *measured*. Emberfall has
grown since: what it saves now is in [its design](../examples/emberfall/design/production.md#saved-games).

## In short

- Rivet gets a small `save` object. A game describes its data **once**, in one function
  that both writes and reads it, so the two can never disagree.
- The hardware part is two operations: read a byte, write a byte. Everything else (version,
  checksum, a second copy in case the power fails) is written in Rivet, in the prelude.
- Consoles use battery memory on the cartridge, the PC a file, a web page the browser's storage.
- There are three slots, each a saved game of its own.
- Emberfall gets seven crystals, and "Continue" on its title.
- Two pull requests: the language first, then the game.

## In a game

```rust
let VERSION: u8 = 1;

// Writes the game or reads it, whichever was begun.
fn record() {
    party.gold = save.long(party.gold);
    hero.hp[0] = save.word(hero.hp[0]);
    for i in 0..flags.len() { flags[i] = save.flag(flags[i]); }
}

fn keep(slot: u8) -> bool {
    save.begin(slot, VERSION);
    record();
    save.end()
}

fn recall(slot: u8) -> bool {
    if !save.open(slot, VERSION) { return false; }
    record();
    true
}
```

| Call | Does |
|---|---|
| `save.slots` | how many slots there are: 3, numbered from 0 |
| `save.found(slot: u8, version: u8) -> bool` | whether a slot has an undamaged saved game of this version |
| `save.begin(slot: u8, version: u8)` | starts writing |
| `save.open(slot: u8, version: u8) -> bool` | starts reading; false, and nothing to read, if `found` is false |
| `save.flag(bool)`, `save.byte(u8)`, `save.word(i16)`, `save.long(i32)` | writing: stores the value and returns it. Reading: returns the stored one |
| `save.end() -> bool` | finishes writing, reads it back, and says whether it is there |

- Reading past the end returns the value that was passed, so it never fails.
- A game with too much data gets `false` from `end`, and the older saved game stays.
- The version is the game's. A saved game of another version counts as none.
- A slot that does not exist has no saved game, and `end` says `false` after writing to it.
- A slot can hold up to 1352 bytes.
- Left out: names for slots, and a way to erase one. Saving over it does.

## What is stored

8 KiB on every machine: three slots, each with room for two copies of 1360 bytes. A copy is

| Bytes | Holds |
|---|---|
| 2 | a mark that is neither `00 00` nor `FF FF` |
| 2 | a checksum of all that follows |
| 1 | the game's version |
| 1 | a count that goes up with each save |
| 2 | the length of the data |
| up to 1352 | the data |

`begin` picks the copy of the slot that is *not* the newest good one and spoils its mark. `end`
writes the checksum, then the mark, last of all. If the power fails in between, the other copy is
still good, and so are the other slots. New memory is all `00` on the Mega Drive core and all `FF`
on the Super Nintendo core, and the mark rejects both.

A checksum finds damage, not nonsense. The game still limits every number that it uses as
an index, as it would for any untrusted input.

## The machines

Two new operations in `HalOp`: `ReadSave (at U16) -> U16` and `WriteSave (at U16, value U8)`.
Only a program that uses them gets the memory, the header fields and the routines. All other
ROMs stay the same, byte for byte, and `rivet.toml` needs no new setting.

jgenesis paths are below `backend/` at the revision pinned in `Cargo.toml`.

| | Where | Header | Source |
|---|---|---|---|
| Mega Drive | odd bytes of `$200001`-`$203FFF` | at `$1B0`: `RA`, `$F8`, `$20`, first and last address | `Ram::from_rom_header` in `genesis-components/src/cartridge/external.rs` |
| Super Nintendo | `$30:6000`-`$30:7FFF` | `$FFD8` = 3 for 8 KiB; `$FFD6` = ROM, RAM and battery | `hirom_map_address` and line 298 in `snes-core/src/memory/cartridge.rs` |
| PC | 8 KiB in the virtual machine | none | `crates/rivet-pc` |

- **Mega Drive, 2 MB.** Save memory starts where a third megabyte of ROM would be. Up to 2 MB it is
  simply there (`cartridge.rs:630`, `ram_start_past_rom`). Above that it needs switching
  through `$A130F1`. A game that saves and is larger is a build error;
  Emberfall is 1 MB.
- **Super Nintendo.** The core never reads `$FFD6`, so no test here can prove that value.
  It is cited from fullsnes, like the rest of the header in `link.rs`.
- Neither has been tried on a real console or flash cartridge.

### Keeping the bytes

`Machine` gets two methods, with defaults for machines that save nothing:

```rust
/// Puts saved bytes into the machine and starts the program again.
fn insert_save(&mut self, bytes: &[u8]) {}
/// The saved bytes, if they changed since the last call.
fn take_save(&mut self) -> Option<Vec<u8>> { None }
```

- `reset` keeps the saved bytes, as a console does. `Battery` in `rivet-emu/src/host.rs` holds
  them for the emulators.
- The Super Nintendo core hands its memory over only every 30th frame (`snes-core/src/api.rs:380`).
  So a reset first lets the console run on until it has, and a host resets the machine
  before it takes the bytes for the last time.
- `rivet-emu/src/rom.rs` checks the save memory a ROM's header asks for: the core trusts it.

| Host | Keeps it in |
|---|---|
| `rivet run`, the IDE | `build/<target>/<name>.sav` |
| An exported PC game | `<program>.sav` beside it, or the user's data folder if that cannot be written. Never the temporary folder |
| A web page | `localStorage`, under a key with the game's title, as the demo pages share one site |
| `rivet test` | nothing: each run starts new |

Files are written beside the old one and then renamed. A file of the wrong size is ignored. If
nothing can be written, the game goes on, and the reason is logged.

## Emberfall

### What is saved

168 bytes: the 48 flags, the bag, gold and size of the party; level, experience, health,
magic, five stats, weapon and armour of each hero; where the boat lies; what the city's people
and the dice player have said; and **which crystal** it was.

- The crystal's number stands for the place: a table gives its area, house, cell and
  direction. That is shorter than a position, and nobody can load into a wall.
- Weapons and armour are saved by their number. `Item.at(n, ..)` gives the item for one (there was no
  such thing in Rivet when this was planned), and an unknown one becomes what a hero starts with. The boat can only
  lie in two areas, so a flag says in which. That needs no change to the language.
- `hero.job` never changes, and the rest (fires, music, who stands where) follows from the flags.

### The crystals

A blue crystal that hovers over a stone and glitters now and then. Pressing A asks
"Save your journey?" and in which slot, plays a sound that the game already has, and says whether it worked. It
does not heal, so the inns and shrines keep their use.

| Crystal | Cell | Why there |
|---|---|---|
| Hilde's inn, Emberfall | house 1, (10, 8) | the first safe place, and where a lost fight ends |
| Bede's inn, Saltmere | house 8, (10, 8) | the same beyond the sea |
| The shrine in the open land | (28, 17) | on the way to everything in the first half |
| The hermit's bench | mountains (12, 20) | before the bandit camp |
| The guest room | castle (4, 25) | after the quest, and again for the boat |
| Before the wyrm | cave (29, 12) | just outside its passage, without blocking it |
| The crossroads | Frostmark (24, 19) | between the pier, Saltmere and the watchtower |

All seven cells are open ground in the maps today, with room to stand beside them (*measured*).
There is none in the streets of the city: the inn is there, and see below.

**Room for the picture** (*measured* by building copies of the game with a stand-in):

- One more 32x32 picture is 8 sprite tiles too many for a Super Nintendo in the houses,
  in Saltmere and in the lit city.
- The gate of the cave takes the third frame of `things.png` in eight areas, and only
  the cave uses it. Give the gate a picture of its own and its room to the crystal, and
  every area fits on both consoles.
- So the crystal has the room of one 32x32 picture. The crystal (16x24), its stone (32x16) and
  two stars (8x8) fill it as sprites of their own, so hovering takes no further pictures.
- It can only use the palettes `UI` and `PEOPLE`, which every area has. It is drawn with navy,
  blue, steel, iron and white, which are in `PEOPLE`.

### The title

With a saved game in any slot, the title offers **Continue** and **New game**, with Continue chosen
first. Without one it stays as it is. Continue lists the three slots, each with its place and
the level of the leader, or "Empty". A crystal shows the same list to choose where to save, starts at
the slot used last, and asks before it writes over another journey. A new game leaves the
slots alone. Losing a fight still ends at the inn, as now. The party comes back beside the
crystal, as from below they would hide it.

## Steps

**Pull request 1: the language**

1. The two operations in `rivet-mir`, the PC machine, and `save` in the prelude and compiler.
2. The Mega Drive and the Super Nintendo: routines, headers, the 2 MB error.
3. `insert_save` and `take_save`, `reset`, and the check of ROM headers in `rivet-emu`.
4. The hosts: window, IDE, exported game, web page.
5. `docs/language.md`, the HAL in `docs/architecture.md`, and a recipe in the cookbook.

**Pull request 2: Emberfall**, on top of the first and of the larger story

6. `save.rv`: `record`, the tables, and the limits.
7. The crystal's model and picture, and the gate's own one.
8. The seven crystals, and Continue on the title.

Step 7 depends on none of the others.

## How it is checked

- **The same everywhere:** one program saves, is reset, loads and shows the values, on all three
  machines, with the pictures compared as in `tests/conformance.rs`. Values at the ends of their types too.
- **Slots:** saving in one leaves the others as they were.
- **Damage:** memory of all `00` and all `FF`, each byte of a saved game changed in turn, one cut
  off after every byte written, another version, too much data, a slot that does not exist. Each gives the older copy or
  none, and never a failure.
- **Nonsense:** a saved game with a right checksum and every value at its limits loads into
  Emberfall on the PC, which fails on a bad index, and can be walked in.
- **Unchanged:** the ROMs of the other examples are the same as before, byte for byte.
- **Emberfall:** the bot saves at each crystal, resets, continues, and finds the same flags, gold,
  heroes and place. It then plays on to the end from the one before the wyrm.
- **Pictures:** each crystal looked at on both consoles.
- **Hosts:** a file that cannot be written, one of the wrong size, and a page that is loaded again
  in `tools/test_site.py`.

## Marked values

`record` wrote what a game saves a second time, far from where it lives. Forgetting a value was silent,
and so was forgetting to raise the version. Now a value is marked where it is declared, and the
compiler makes the rest: see [Saved games](language.md#saved-games).

```rust
struct Party {
    @saved(2..=3) size: i16 = 2,
    @saved(0..=999999) gold: i32,
}
let mut party = Party {};
@saved let mut met: [bool; 8] = [false; 8];
```

**Order.** The values are kept by name, those that are flags after the others, eight to a byte. So the
order in the sources means nothing, and moving a declaration to another file changes no save.

**Size.** The range says how many bytes a number needs, whatever its type is. Emberfall went from
324 bytes to 285, with the mark. Saving takes as long as with `record` (*measured* with 150
numbers and 200 flags: two frames on both consoles, either way).

**The version** is a mark of 32 bits, the hash (FNV-1a) of a description of the layout: of each
value the name, type, way it is kept, least it can be, length, and the names of the enums that it or
its index is of. Any change of these gives another mark, and nobody has to think of it. The most a value can be
is not among them, as a wider range that is kept in the same way reads the older one right. A slot with an
unknown mark counts as empty. The price is that a new name in an enum refuses older games, too:
the compiler cannot know whether what it stands for is only new, or another.

**Older games, and adding at the end.** `since 2` puts a value after all that have a smaller number. A
program knows the mark of its own layout and of each that ends before a `since`. So it goes on with
older games, and what they do not have stays as it is. Something new without `since` changes the first
layout, and older games are refused: forgetting it is never wrong, only strict.

**Rules between values** are code after `save.load`, as only the game knows them. In Emberfall this is
`make_sense` in `save.rv`: nobody has more health than their most, somebody stands, and no two have
the same part at the ball. The ranges hold by then, so it never sees a number that finds no place in a list.

**What a slot shows** needs no place of its own at the beginning. The compiler knows where each value is, so
`save.kept(slot)` checks the slot once and `save.peek(hero.level[0])` reads that alone.

**What cannot be marked** is an error at its place: a `text` or a picture, whose number is another one in the
next version; a constant; a struct that only entities have; more than a slot has room for. A struct is
marked field by field, and each variable with it is saved.

**The calls by hand** (`save.begin`, `save.byte`, ..) stay. The marks are built on them, and they are for what
is not a variable. Their version 0 belongs to the marks.

**3D projects** cannot save yet, and a mark in one is an error that says so. They get the same marks,
and nothing else: a `vec` is three `fix`, and `__saved_all` comes to the same two operations. What is
missing is `ReadSave` and `WriteSave` on the PlayStation. A memory card is written in blocks of 8 KiB,
which is all that the three slots need, but a card is slow, can be missing or full, and is not the program's
alone. So there it needs a copy in memory that `save.kept` fills and `save.keep` writes, and a word to
the player for each of these. That is a plan of its own.
