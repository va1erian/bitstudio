---
name: make-game
description: Make a retro game in Rivet from a wish with BitStudio's studio - talk it through, design, review, build with a small team of OpenCode agents, watch it on a page. For Claude Code or a person at the command line, not for the studio's own workers. Use when somebody asks to generate or make a whole game.
---
# Making a game with the studio

The studio is `studio/` in the BitStudio repository; its README says how it is set up. It runs the whole way by itself, and models never decide what is done.

1. `python -m studio serve`, in the root of the repository and in the background, and give the person the address that it prints.
2. The person talks to the designer there, reads the design, and approves it or says what to change. **That is theirs to do**, as is starting: it spends
   their Fireworks tokens, up to `budget_dollars` of `studio/studio.toml`.
3. While it builds, `python -m studio status` lists games, tasks and cost.
4. If it stops with a problem, read it on the page. "Go on" tries again. If a task fails the same way twice, look at `<game>/work/<task>` and mend there what
   the worker could not, or make its goal clearer in the plan.
5. When it is done, play it: `rivet run "<game>/repo"`. Say honestly what is good and what is not. It was tested on emulators, not on consoles.

To design by hand instead, use the skills `game-interview`, `game-design` and `design-review` in this order, here with the person.
