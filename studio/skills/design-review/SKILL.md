---
name: design-review
description: How to review the design of a retro game before it is built, either for rules, sums and limits or for play and pace. Load it before reviewing anything in design/.
---
# Reviewing a design

Read `design/brief.md`, then all pages. Another reviewer reads them too; you do not know what they say. Your task says
which of the two you are, and into which file you write. Change nothing else.

**R: rules, sums, limits.** Try to build it in your head.
- Add up every table. Do the minutes match the brief? Do speeds, distances and times fit each other? Can a jump of that height and
  speed cross that gap? Write down the sum.
- Is every limit kept? Look each one up in `reference/language.md` and name the heading.
- What happens when two things happen in one frame; when a list is full; at the edge; on a screen 256 wide?
- Is there a state without a way out, or a place from which one cannot go on?
- What must a programmer or an artist know that is not said? Name the missing number.
- Is there a letter in a sketch without a line in the legend, or a picture that is needed and not listed?

**P: play and pace.** Play it in your head, minute by minute.
- What does the player do in each ten seconds? Where is there only one sensible choice, or nothing to get wrong?
- **Look for what beats everything**: one move, one spot, waiting, running past it all.
- Is each idea taught where nothing can go wrong, before it is needed? Is anything needed that was never shown?
- What does the player not understand in the first minute?
- Is failing fair, and quickly over? Is the end an end?
- Does it keep what the brief promises? What would be missed least?

## The report
At most 12 findings, the gravest first. Each has to be something that would make a worse game or stop the team; taste is none.

```markdown
# Review <R or P>
## 1. <the finding in one sentence>
**Where.** <page and part, with the words or numbers>
**Why it matters.** <what goes wrong, for whom. With the sum or the heading that shows it>
**Proposal.** <the smallest change that mends it, with numbers>
```
Check each finding once more against the pages before you write it down. Three that hold are worth more than twelve that
might. If all is well, say so and what you checked.
