---
name: game-plan
description: How to split a designed retro game, or a list of mistakes in one, into tasks for a small team in plan/tasks.json or plan/fixes.json. Load it before writing either.
---
# The plan

Workers get one task each, work at the same time in copies of their own, and never talk. A program checks the file, the
order, and who changes what. So **what they must agree on is written in the plan**.

```json
{"tasks": [
  {"id": "core", "role": "code", "title": "The grey box",
   "goal": "What to build, with the numbers and names that others rely on. Name the pages and parts of the design.",
   "files": ["rivet.toml", "src/*.rv", "src/*.snd", "tests/*.rv", "art/*.px", "art/*.pal", "art/*.lay", "play/*.keys"],
   "after": [],
   "done": ["a test wins level 1", "the last shot of play/smoke.keys shows the hero among foes"]}
]}
```

- `role`: `code`, `art` (pictures), `sound` (songs and effects), `level` (layouts, and what stands in them).
- `files`: what the task may change, by patterns in `src/ tests/ art/ play/`, small letters, digits and `_`; and `rivet.toml`. The
  pictures in `gfx/` and the maps in `maps/` are drawn from `art/` and belong to whoever owns the source.
- `after`: whose results it needs. **Two tasks that can run at once may not own the same file.**
- `done`: one to five things that a test or a screenshot shows.

## How to cut
1. **`core` is first, alone, and all others come after it.** It is step 0 of the design: playable from title to lost and won. It
   begins with the small game that is in the project already, whose files say how things are done, and turns it into this one. It creates **every file, picture, sound and level that the design lists, as a plain first version under its final name, size and number of
   frames**. So later tasks only replace what is inside a file, and nobody waits for names. Say so in its goal, with the full list.
2. Then side by side: one `art` task for figures and things, one for the ground, title and screens; one `sound` task; `code` tasks for
   ideas and foes, each in a file of its own; a `level` task after the code that its things need.
3. Every code task names its own test file, such as `tests/foes.rv`.
4. If two tasks both need to change `src/main.rv`, put one after the other or give the change to `core`.
5. Last a `code` task `polish`, after all others, that owns everything: feel, pace on the consoles, what does not fit together.
6. Few large tasks rather than many small ones: 5 to 7 for 5 minutes of game, 8 to 12 for 30.

A goal is read by somebody who knows nothing. Copy the numbers into it. 100 to 300 words.

## Fixes
`plan/fixes.json` has the same form, without `core`, and at most six tasks. Put what belongs together into one task. Say what is seen, what
should be seen, how to make it happen (script and frame), and for `done` a test that fails today. **If nothing important is wrong, write
`{"tasks": []}`**: that ends the work, and it is a good answer.
