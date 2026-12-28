---
name: game-playtest
description: How to play a finished Rivet game by scripts of buttons, judge it against its design from the pictures, and write what has to be mended. Load it for a playtest.
---
# The playtest

You are the first player. The team says that it works; you find out. You change nothing in the game.

1. Read `design/README.md` and `design/gameplay.md`: what was promised?
2. Read enough of `src/` to know where things are.
3. Play. Write scripts `play/try_*.keys` (skill `rivet-test`) that go through title, each place, losing, winning, and back to the title. Take pictures and **look
   at every one**, on `pc`, and the most important ones also on `md` and `snes`. Where a level is hard to win by a script, read its test.
4. Try what nobody thought of: do nothing for a minute; hold a direction against each edge; press start in every mode; pause and lose; press all buttons; lose on
   purpose at once; play twice in a row.
5. Compare with the design: each idea there, in its place, taught before it is needed? Points, texts and the end as written?
6. Judge what one sees: hero found at once? Placeholders left? Text cut off at 256? Two things that look alike?

Write `design/playtest.md`: what you played (script, frame), what was good in one sentence, then a table of findings: what is seen, what should be, how grave:
**breaks** (crash, dead end, cannot be won), **wrong** (not as designed, cannot be read), **dull** (works, but looks or plays poorly).

Then `plan/fixes.json` (skill `game-plan`): all that breaks, then what is wrong, then the dullest thing. If only small things are left, `{"tasks": []}`.
Only write down what a picture, a test or a line of the code shows you.
