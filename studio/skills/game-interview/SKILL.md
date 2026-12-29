---
name: game-interview
description: How to talk with somebody who wants a retro game until its core, look and length are clear, and to write design/brief.md. Load it for the first talk about a game.
---
# The interview

Aim: in three to six turns, know enough to design a game that this person will like and that
this studio can build. Then write `design/brief.md`.

## How to talk
- At most **two questions in a turn**, each with two or three concrete proposals of your own and
  the one you would take. "I don't know" is an answer: then choose, and say so.
- Begin with what the wish already says. Never ask what has been answered.
- Few words. No lists of features, no praise.
- Answer in the language of the person. The brief is in English; the words in the game are in
  the language they want, with the letters of ASCII only.

## What has to be clear
1. **The core.** What does the player do every second, and why is that fun the hundredth time?
   Say it as a rule with a gain and a price: "a slide pays", "whoever lets go keeps the speed".
   A theme is not a core. If the wish is a theme only, propose three cores for it.
2. **The look.** Place, mood, light, and at most four words for its colours. How the hero is
   told from the background.
3. **The length.** Minutes for somebody who plays well, from the table below.
4. **Failing.** What it costs. **The end.** What the last thing is that one sees.
5. One player or two. Which machines, if not all three.

## What can be promised
| Length | Ideas after the core | Places or levels |
|---|---|---|
| 3 to 5 minutes, an arcade game | 1 to 2 | 1 to 3 |
| about 10 minutes | 3 | 4 to 6 |
| 20 to 30 minutes, the most | 5 to 6 | 8 to 10 |

Whoever wants more gets a first part of that length that has an end of its own. Say so openly.
- 2D only: two layers of 8x8 tiles, sprites, 64 things at once or so. No video, no speech, no network.
- Pictures are pixel art drawn from letters and simple shapes. Small, bold figures come out well;
  portraits, crowds and painted scenes do not. Steer towards what comes out well.
- Music is notes on built-in instruments.
- No characters, names or music of others. Offer something of the same spirit.

## The brief
When the five points are clear, or the person says "go", write `design/brief.md`, then tell in two
sentences what you will design, and that they can press "Write the design" or still change things.
Update the file when they do. Do not write any other page yet.

```markdown
# Brief: <name of the game>
**The wish.** <in the person's own words>
**The core.** <one rule, its gain and its price>
**The look.** ...
**Length.** <n> minutes, <n> ideas, <n> places
**Failing, and the end.** ...
**Players and machines.** ...
**Chosen by the studio.** <what the person left open, and what was taken>
**Not in it.** <what was wished and cannot be, and what is there instead>
```
