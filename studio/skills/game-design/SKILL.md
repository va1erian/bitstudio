---
name: game-design
description: How to write the design of a retro game for Rivet - five short pages with pillars, shape, rules in numbers, places, limits and an order of work. Load it before writing or revising anything in design/.
---
# The design

It is written once, read by reviewers and by a team that never met the person. **What it leaves
open, somebody will guess.** Begin with `design/brief.md`; nothing may contradict it.

The empty pages are in `reference/design/`. Read all of them, and write them anew in `design/`, filled. Keep every heading that is
there: a check looks for them. Leave out all advice in <angle brackets>.

| Page | Says |
|---|---|
| `README.md` | the game in short, pillars, shape and pace, first minute and last, decisions |
| `gameplay.md` | buttons, rules in numbers, each idea and when it comes |
| `world.md` | each place or level: what it teaches, how it is laid out, what stands in it |
| `presentation.md` | colours, a list of all pictures, screens, sound, feel |
| `production.md` | limits, order of work, what to leave out, tests |

## Rules
1. **One idea behind all of it.** One sentence. Everything in the game is a case of it.
2. **Three to five pillars**, each of which forbids something. "Good graphics" is none.
3. **Numbers, not words.** Speeds in pixels a frame (60 frames a second), times in frames, sizes in
   pixels, health, points. Say of each important number whether it is *calculated* (show the sum) or
   *a guess*. Never call something measured that nobody ran.
4. **Every idea has four rooms**: safe, dangerous, mixed with another, turned around. Then it rests.
   Say at which minute each comes. A new one every one to three minutes.
5. **Shown, not said.** The first screen teaches the core without a page of text.
6. **Nobody is robbed.** What hurts is seen before. Say what failing costs, in seconds.
7. **Decisions with their losers.** For each choice that is dear to change: what was decided, what was
   not taken, why.
8. **Every state has a way out**: title, play, pause, lost, won, and back to the title. No dead ends.
9. **What is left out if time is short**, in order; and what must not be.
10. The minutes in the table of the shape add up to the length in the brief. Add them up.
11. Short: 2,500 words in all for 5 minutes of game, 6,000 for 30. Tables rather than prose.

## Limits of the machines
Look up what you are not sure of in `reference/language.md`; cite the heading.
- Screen 320x224 on PC and Mega Drive, **256x224 on the Super Nintendo**. Lay everything out from
  `screen.width`. What matters stays within 256.
- Buttons: directions, A, B, C, Start. No others.
- **4 palettes of 15 colours** for all that is on the screen together. An image has 15 colours at most. Plan 12
  to 24 colours for the whole game, in one shared palette file.
- Sprites: at most 80 pieces at a time, about 20 in one line. Things of 16x16 to 32x32. Keep moving
  things under 30.
- 27 components, at most 256 cells a side for a map, 64 to 128 entities.
- Collisions of all with all are slow: at most about 10 against 10.
- What moves in every frame is made of sprites, or is a playfield that scrolls. A playfield redrawn over the whole screen takes a console
  several frames, and the picture tears meanwhile. It may change now and then.
- A whole screen, a beam or a big foe can be one painting for a playfield. All that is there at once has about 1000 different 8x8 tiles.
- Pictures are drawn from letters and shapes by `px`. So: bold shapes, clear outlines, 2 to 4 frames for a
  movement. No portraits, no painted scenes.

## The order of work
Step 0 is always the **grey box**: the core in one place with plain pictures, from title to lost and won.
It alone has to be fun. Each step after that ends with a game that can be played from its start to a real end.
Each has a "done when" that **a test or a screenshot can show**, such as "a test clears level 1" - never "it feels good".

## Revising
After a review: check each finding against the pages and `reference/` before you change anything. Reviewers err
too. Then write `reviews.md` from `reference/design/reviews.md`: what was found and what it is now, what was not taken and why, what is still
open. Change all places that a finding touches, sums included.
When the person comments, their word wins over reviewers. Say in your answer what has changed, in three sentences.
