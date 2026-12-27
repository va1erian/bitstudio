# What the reviews changed

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · [World](world.md) · [Production](production.md) · **Reviews**

Two reviewers read the first draft without knowing of each other: one checked rules, limits and
story against the code, one compared it with the great role-playing games. Both were language
models, so this is no substitute for people who play. This page keeps the reasons, so that nobody
has to find them again.

## Found by both

| Finding | Now |
|---|---|
| **The twist was no twist.** Everyone knows that a candle lights another; the elder says so in the first hour. And by the draft's own rule the lantern could not have lit the cities | what is lent goes out, what is given stays. Bran's lent light dies in chapter 3 and again in chapter 8, before he tears the page |
| **Guarding beat everything.** A guard paid for its own stoked version, so Bran could cover all for ever | an ember only when a blow lands on a guard, one a round, none under a stoked one |
| **Borrowing had no use.** It won no more fights than saving did | announced blows can be broken, and borrowing is the best way |
| **Eira's fight** was the longest and the least fair, and beat down someone who is right | the book |
| **Give** was over in three rounds, or could be lost in the last | one flame a round, and nobody can lose |

## Found in the code and the sums

| Finding | Now |
|---|---|
| Seven songs do not fit in the table of notes of a Mega Drive or a PC | the compiler has more room for notes; five new songs, as the sound memory of a Super Nintendo holds no more |
| Each boss was tuned for the level that one has *after* it | levels are reached before; all numbers new |
| Two chapters had hardly any fights to give experience | the story pays, and all three heroes get everything |
| Gaps in the rules: running, misses, blows at all, what a spell costs, the bribe, Vail's third round | each has an answer in [the rules](gameplay.md#fights-embers) |
| Saltmere has been dark for three weeks, and other cities have built an economy on it | since last autumn |
| The password was told by a man behind the men who ask for it | the hermit tells it |
| Finn joined on level 3 in a party of level 5, and was a stranger in his own city | the average level; he is from there |
| Nobody noticed for years that one flame was missing | Halvard handed in an empty lantern, "too small to see" |
| Why a wyrm, if Vail always asks? | Ysra threw him out |
| Kindness paid off in seven cities, but only two asked for any | each has its deed, in [chapter 9](story.md#9-all-our-fires) |
| The short version was 245 minutes and not 210, and left out its own turning point | written anew |
| The test of the dark forgot what scrolling costs | the light goes along a few rows a frame, and a test counts late frames |

## From the great games

| Taken | From | How it differs |
|---|---|---|
| Eira reads the notebook aloud | the trial in *Chrono Trigger* | there is no verdict |
| Passing on a stoked order | *Bravely Default*, the other way round | a gift and not a debt |
| Odd dice as treasure | *Dicey Dungeons* | they are worn, and what is good in a blow is bad in a trial |
| Collectors on the road | talking to demons in *Shin Megami Tensei* | they always keep their word |
| Who holds which floor | the last mission of *Mass Effect 2* | nobody dies of it |
| Lending a die | inspiration in *Baldur's Gate 3* | it is owed to a friend |
| The question "Have you got a light?" in the middle | the reviewer's own | it cannot be answered wrongly |

**Left out** on their advice: the chase at sea, the forge, putting together a torn page, rooms for
two groups, the spells Fence and Temper, the word "kindle", and a city of that name, which sounded
like *Dark Souls*.

## Not taken

| Advice | Why not |
|---|---|
| Let the player choose who stays above in Oster | each choice needs stages with other fighters, and there is no room for more. Finn gets a scene instead |
| Let Eira start without any debt, and drop the idea | the book keeps it, as the aim of the fight |
| Leave the old retry at the inn, as the save plan has it | kept for all fights, but a boss can also be tried again at once |

## Still open

- How long people take for it. The bot's time is known (`run.rs`), and people are not bots.
- Whether one *feels* any of this. Only people who play can tell.

## Dropped while it was built

| What the design had | Why it is not there |
|---|---|
| A canvas for a tower that turns | its tiles would be set aside in every stage |
| Events that tell the notebook of a paid debt | the script that pays it can say so |
| A fourth voyage on the deck, with everybody aboard | six lines on the map say more, and the deck has no room for all of them |
| Mirrors whose light melts ice | five floors were enough |
| Songs for Oster and Eira | they would cost the instruments their sound |
