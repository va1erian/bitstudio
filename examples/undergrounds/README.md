# Emberfall Undergrounds: the first contract

A mercenary goes down into the cellars under Emberfall, fetches back a clock, and finds that the way out is another one.
This is a slice of the game that [docs/undergrounds](../../docs/undergrounds/README.md) plans: one contract, from the desk to
the receipt, on the PC and the PlayStation.

![The title on the PC; a bandit on his way down a hole on the PC and on the PlayStation](../../docs/images/undergrounds.png)

```bash
rivet run examples/undergrounds
```

| Button | PC | PlayStation | |
|---|---|---|---|
| directions | arrows | pad | walk; twice the same one, run |
| A | Z | cross | strike, three in a row; opens doors that are stuck |
| B | X | circle | guard; with a direction, step aside |
| C | C | square | grab, lift, put down; with a direction, throw; held at a cold lamp, give a flame |
| L with A | Q with Z | L1 with cross | a stoked blow, for one flame. It breaks a guard and lights a lamp until the Turn |
| Select | Backspace | select | the map |
| Start | Enter | start | begin |

**Strike beats grab, grab beats guard, guard beats strike.** Whoever is held can be thrown into a wall, a hole, a brazier or a
friend. Slimes only grow from blows.

**A flame has three uses,** and there are few: a harder blow, a light for a while, or a lamp that burns for good. A given
lamp heals, wakes whoever falls, once, and the Warden does not come near it.

**When the clock is lifted, the halls turn.** Doors fall shut, others open, lent light goes out, and a stove begins to walk. It
takes one back and leaves what one carried where it lay.

## What is there

- Two floors of eight rooms, put together from a number, out of 14 drawn rooms that can be mirrored. The first contract is always
  the same mission, and teaches as it goes. The ones after it are free contracts of the same kind.
- The mercenary, bandits that announce what they do and look what one does, slimes, the Warden.
- The desk of Mister Vail, the map, the receipt. How far one is, is saved.
- Two songs that Emberfall has too. That of the cellars gets its other instruments with the Turn.

## What is not

Tools, food in four parts, flasks, guests, small print, the other three regions, seven of the eight jobs, contracts 2 to 12, foes
beside these, and the stair as a scene.

**Nobody has played it yet but tests and their author's scripts.** Whether throwing is fun, whether the Turn is understood
without words and how long a mission takes are the questions of [the plan](../../docs/undergrounds/production.md#to-be-tried-first), and this is
there so that somebody can answer them. All numbers are those of [gameplay.md](../../docs/undergrounds/gameplay.md) or guesses.

## Where things are

| | |
|---|---|
| `src/main.rv` | what happens in a round, in order |
| `src/mission.rv`, `deal.rv` | a mission from a number: ways, keys, doors before and after the Turn; which room is what |
| `src/acts.rv`, `blows.rv`, `flights.rv` | what a body does, who beats whom, what a throw ends in |
| `src/hero.rv`, `foes.rv`, `warden.rv` | who decides what |
| `src/rooms.rv`, `ground.rv`, `doors.rv`, `lamps.rv` | the room one is in |
| `src/plans.rv`, `shades.rv`, `widths.rv`, `gfx/`, `models/`, `levels/` | written by `tools/undergrounds_game/make.py`, from the letters in its `plans.py` |
| `tests/` | `rivet test examples/undergrounds`: 1,200 missions walked from end to end, every room crossed from each door, who beats whom, and the first contract with buttons |
| `tours/` | `rivet map examples/undergrounds --out somewhere` draws every room and everybody in it |

[A test in Rust](../../crates/rivet-project/tests/undergrounds.rs) puts as many slimes as there can be into every room, walks to the fullest
neighbour, and sees that no face is left out. In the PlayStation's emulator in this repository a room holds its speed, and it falls to
about 20 pictures a second for the half second in which two rooms are seen. It has not run on a console.
