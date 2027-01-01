# Emberfall Undergrounds: the first contract

A mercenary goes down into the cellars under Emberfall, fetches back a clock, and finds that the way out is another one.
This is a slice of the game that [docs/undergrounds](../../docs/undergrounds/README.md) plans: one contract, from the desk to
the receipt, on the PC and the PlayStation.

![Eyes on a bandit, on the PC; the same one held up beside a hole, and the Warden at the door, on the PlayStation](../../docs/images/undergrounds.png)

```bash
rivet run examples/undergrounds
```

| Button | PC | PlayStation | |
|---|---|---|---|
| directions | arrows | pad | walk, away from the camera and towards it; twice the same one, run |
| L | Q | L1 | **watch** the nearest foe, then the next one. Without a foe, the camera goes behind one's back |
| the action | Z | cross | what the picture says beside it: grab, throw, lift, put down, open, take a flame; held at a cold lamp, give one. With a direction, roll |
| strike | X | square | a blow, three in a row; opens doors that are stuck |
| fire | C | circle | a stoked blow, for one flame. It breaks a guard and lights a lamp until the Turn |
| R | E | R1 | guard |
| Select | Backspace | select | the map |
| Start | Enter | start | begin |

**With the eyes on a foe** the camera looks over a shoulder at them, and one circles around them: a side with the action is a hop, and back
is a somersault. A blow, a grab and a throw go where one looks. Whoever is lifted goes overhead, and a throw finds the foe or the hole that is nearly ahead.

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

**One person has played it to the end,** when it was still seen from above: the rules, the light and the Warden worked, the look was too bare, and
throwing felt odd. The camera, the figures, their movements and the rooms were made anew after that, and nobody has played it since. How long a mission takes and whether the
Turn is understood without words are still questions of [the plan](../../docs/undergrounds/production.md#to-be-tried-first). All numbers are those of [gameplay.md](../../docs/undergrounds/gameplay.md) or guesses.

## Where things are

| | |
|---|---|
| `src/main.rv` | what happens in a round, in order |
| `src/mission.rv`, `deal.rv` | a mission from a number: ways, keys, doors before and after the Turn; which room is what |
| `src/acts.rv`, `blows.rv`, `flights.rv` | what a body does, who beats whom, what a throw ends in |
| `src/hero.rv`, `foes.rv`, `warden.rv` | who decides what |
| `src/watch.rv`, `camera.rv`, `hands.rv` | whom one watches, from where it is seen, and what the action button would do |
| `src/rooms.rv`, `ground.rv`, `doors.rv`, `lamps.rv` | the room one is in |
| `src/plans.rv`, `shades.rv`, `widths.rv`, `gfx/`, `models/`, `levels/` | written by `tools/undergrounds_game/make.py`, from the letters in its `plans.py` |
| `tests/` | `rivet test examples/undergrounds`: 1,200 missions walked from end to end, every room crossed from each door, who beats whom, what watching does, that the camera is in no wall, and the first contract with buttons |
| `tours/` | `rivet map examples/undergrounds --out somewhere` draws every room, everybody, and a fight |

[A test in Rust](../../crates/rivet-project/tests/undergrounds.rs) puts as many slimes as there can be into every room, walks to the fullest
neighbour, and sees that no face is left out. In the PlayStation's emulator in this repository most rooms hold
30 pictures a second. With the most foes that there can be, three slimes of the largest size, six of the 14 fall to 20, and so does the half second in which two rooms are seen. It has not run on a console.
