# The gameplay

[Overview](README.md) · [Story](story.md) · **Gameplay** · [World](world.md) · [Production](production.md) · [Reviews](reviews.md)

Three things carry the five hours: fights with **embers**, **dice** outside of fights, and
a **new idea** in every chapter. All else is as one knows it: walking, talking, chests, the
menu, `Train`.

## Fights: embers

A fight is Fight, Magic, Item, Guard and Run, and by themselves the best answer is mostly the
first. One rule changes that, and needs one button.

**A chooses an order. C chooses the same order *stoked***, for one ember of the party:

| Order | Stoked |
|---|---|
| Fight | never misses, and hits for twice as much |
| Magic | twice the points; a spell without points lasts twice as long |
| Item | what heals one heals everyone; what burns everyone burns twice as much |
| Guard | covers the whole party for this round |
| Run | always works, except from a boss |

**The pool.** The party shares it, from -3 to 5. A fight begins with one ember, or with what was
owed at the end of the last one.

| An ember comes | |
|---|---|
| when a blow lands on somebody who guards | one a round at most, and none under a stoked Guard |
| with a critical hit | one |
| when a foe falls | one |

**Borrowing.** Without embers C still works, down to -3. Each ember owed belongs to the foes: their
next blow *that lands* hits for twice as much, and pays one back. A blow that hits everyone
pays back one as well. A miss pays nothing. What is owed when a fight ends, or when the party
runs, is owed at the start of the next one. Sleep does not change that.

**Breaking.** A boss says a round ahead that something large is coming, and how much it takes to
stop it: "The great lamp turns to you. (65)". If the party deals that much in the round before it
falls, it does not fall. That is what borrowing is *for*.

It is the plot as a rule: borrowing is easy, it can save you, and somebody collects.

### Does it work?

`balance.rs` among the tests plays 200 fights for each boss and each way to play, with the rules and
numbers of the game itself: how many are won, and in how many rounds.

| Boss | Level | Never stoked | Embers to break | Borrowed to break | Always borrowed |
|---|---|---|---|---|---|
| Red Marn | 3 | 100%, 5.8 | 100%, 5.7 | 100%, 5.7 | 100%, 3.4 |
| Wyrm | 5 | 100%, 6.0 | 100%, 5.4 | 100%, 5.3 | 96%, 4.1 |
| Lamplighter, first | 7 | 100%, 6.6 | 100%, 5.9 | 100%, 5.8 | 96%, 4.4 |
| Lamplighter, second | 8 | 100%, 7.6 | 100%, 6.5 | 100%, 6.2 | 96%, 5.2 |
| Cold Engine, first | 7 | 100%, 6.7 | 100%, 6.4 | 100%, 6.4 | 100%, 5.0 |
| Cold Engine, second | 8 | 100%, 7.3 | 100%, 6.4 | 100%, 6.4 | 98%, 5.4 |
| Harbourmaster | 9 | 87%, 10.0 | 98%, 8.4 | 97%, 7.8 | 85%, 5.9 |
| Mister Vail | 10 | 100%, 9.4 | 100%, 7.7 | 100%, 7.4 | 89%, 4.7 |

So the rule is learnt while it is harmless, and helps most from chapter 6 on. Borrowing without a
plan is the quickest way to win, and there also the quickest to lose.

*How the simulated party plays:* it begins with full health, Bran and Finn strike and Lyra casts Flame
while she can; whoever is below 45% gets Mend or one of five Tonics; Bran guards when an announced
blow cannot be stopped. Stats begin at 10 or 11.

**In a whole run** nobody begins with full health. A bot that plays sensibly, in 24 runs with 12 for each
city first, never loses against the wyrm. It loses at least once against Red Marn, the Lamplighter
and the Cold Engine in 1 or 2 runs each, the Harbourmaster in 7 and Mister Vail in 4. The wyrm took 10 of 24
before there was a warm wall to rest at in its cave: its numbers were fair, but the party came to it
with half its health.

**The two last hosts pour.** At level 9 and with full health the best play wins against Mister Vail in
39 of 100 fights without a tonic and in 86 with three, and nobody sells any in the tower: one run
fell 49 times before him. Whoever comes back to him or to the Harbourmaster has at least three.

| To begin with | Health | Attack | Defence | Agility | Turns | Announced: hits all | Breaks at |
|---|---|---|---|---|---|---|---|
| Red Marn | 150 | 28 | 9 | 11 | 1 | strikes twice as hard | |
| Wyrm | 280 | 34 | 10 | 12 | 1 | 14 + 2 dice | 50 |
| Lamplighter, first / second | 380 / 460 | 46 / 52 | 12 | 13 | 1 | 16 / 20 + 2 dice | 65 / 75 |
| Cold Engine, first / second | 420 / 480 | 46 / 50 | 14 / 16 | 6 | 1, or 2 at the top | 20 / 24 + 2 dice | 60 / 70 |
| Harbourmaster | 470 | 48 | 14 | 15 | 2 | 18 + 2 dice | 80 |
| Mister Vail | 580 | 53 | 16 | 14 | 2 | 14 + 2 dice, and up to four single blows for what he has written down | 90 |

Chapters 4 and 5 can come in either order, so their bosses have numbers for both.

### Bosses are puzzles with health

| Boss | The idea |
|---|---|
| Red Marn | the first who borrows. Judith hits twice as hard, and then Marn is out of breath |
| Wyrm | draws breath. The first blow that can be broken, or covered by a stoked Guard |
| Lamplighter | three of him, and two are mirrored. Only one faces the way his light falls. Hitting a reflection gives him an ember |
| Cold Engine | a band of cold rises behind it. Fire pushes it down, and at the top the engine takes two turns |
| Harbourmaster | changes hats: one guards, one attacks, one takes an ember from the pool, which can put the party in debt. Once she offers gold to call it a draw. Who accepts is thrown out by the kitchen door, and has to come back |
| Mister Vail | writes down every stoked order, and at the end of *each* third round pays them back, a blow for each. His book is what his announced blow is made of, so breaking it means stoking. How much is up to the player |
| The siege | nine foes, three at a time, no rest between, and no embers |
| Eira | [the book](#eira-the-book) |
| The Lender | [Give](#give) |

### Foes on the way

About eight fights in a chapter, bosses included, and no two regions feel alike. Each kind has *one*
trait, which says something about embers.

| Where | Foe | Trait |
|---|---|---|
| Frostmark | Shade, Yeti | a Shade cannot be guarded against; a Yeti's blow can be broken |
| Chapters 3 to 7 | **Collector** | see below |
| Brightholm | **Glint**, a moth of glass | gives magic back, so it wants to be hit |
| Oster | **Rimer**, a pick that nobody holds | freezes the pool: no ember comes while it stands |
| Hearthrow | **Sweeper**, a coat with a broom | sweeps an ember away each round, and leaves if ignored |
| The Long Night | **Ash**, what a fire leaves | comes back once, unless it falls to a critical hit |

**Collectors** have a coat and a white glove, and stand in the way. "Excuse me. Have you got a
light?" Who gives an ember, so the next fight begins with one less, gets a receipt and may pass.
Who refuses has to fight, and they regret it very much. Eira has all the receipts.

### Magic

Seven spells. Each keeper of a flame teaches one, and there is no buying them. An effect does not
add up with itself: casting again begins it anew.

| Spell | From | Who | Costs | On | Does |
|---|---|---|---|---|---|
| Mend, Flame, Quake | known from the start | | 3, 4, 9 | | |
| Beacon | Saltmere, 3 | Lyra, Finn | 4 | the party | nobody misses for two rounds; shows what a foe has left |
| Mirror | Brightholm, 4 | Lyra | 6 | one hero | the next blow at them alone goes back. Not one that hits everyone |
| Hush | Hearthrow, 7 | Lyra, Finn | 7 | one foe | loses its next turn. Not a boss, not twice in a row |
| Wake | the old shrine, 8 | Lyra, Finn | 8 | a fallen hero | gets up with a third of their health |

At level 6 Bran's Guard becomes **Vow**: blows at one hero go to him while he guards.
It earns no more than any Guard. Mirror does not work on whoever has taken a Vow this round.

### Odd dice

Every blow ends with a die, and every trial has three. So the best things to find are **dice**. Each
hero carries one, in place of an ordinary one, and may change it at any crystal.

| Die | Shows | In a blow | In a trial with a stat of 10: 50% |
|---|---|---|---|
| ordinary | 1 to 6 | | |
| Iron, from Oster | always 4 | one can count on it | 42% |
| Glass, from Brightholm | the higher of two throws | the best on average | 37% |
| Loaded, from Low Harbour | 1 or 6 | all or nothing | 50%, but 31% instead of 26% with an 8 |
| Blank, from Hearthrow | nothing | weak, but twice as many critical hits, and so embers | 72% |

What is good in a fight is bad in a trial, where low is good. So who carries what is a real
question. Rook's cousins play for them. Weapons and armour still come one step in each city.

### Who fights

There are three places, as a fight has room for three. Guests take one for a chapter: **Red Marn**
in the mine, **Captain Ysra** in the siege. A guest has the average level of the party, and dice
that are thrown before the player's eyes, like everyone's. Marn cheats, visibly.

**Finn** joins in the same way: with the experience the others have on average. His dice may be thrown again too.

## Dice outside of fights

> **A trial:** choose a hero. Three dice fall. If their sum is not above the stat, it works.
> Three sixes never do.

| Stat | 8 | 10 | 11 | 12 | 13 | 14 | 16 |
|---|---|---|---|---|---|---|---|
| Works in 100 | 26 | 50 | 63 | 74 | 84 | 91 | 98 |

- The choice says the odds in words: "Lyra would find this easy."
- **Failing goes on**, by another way: the door opens, but loudly.
- **Lending a die.** After a failure one of the others may throw one die again for them, once a
  chapter each. The notebook writes down who owes whom, and the two have a talk about it at the
  camp.
- About twenty in the whole game, half of them on the way and half for the curious.

The rules are in `src/trials.rv`. The dice are 24 tiles, for which the stage of an area needs room.

## The notebook

Bran's notebook is a page of the menu. It says what to do next, and holds the side
stories as debts: who, what, and since when. A paid debt is crossed out and stays.

**It is read once by somebody else.** In chapter 7 Eira asks for it and reads aloud what is open:
the apple, the fish, the gold that was bid and never paid, whoever was told "soon", and the
receipts of the Collectors. She does not judge. "Spring was busy," she says. "I know." What she
reads is what *this* player has left undone, and she is right about all of it.

In chapter 8 Bran tears the page out. After that the same page lists what he was *given*, and
the open debts are still there, under another heading: *Things I would like to do.*

## A new idea every quarter of an hour

Each is **taught** where nothing can go wrong, and **used**. Most come back.

| At | Chapter | Idea | Comes back |
|---|---|---|---|
| 0:00 | 1 | dice make the heroes | trials |
| 0:10 | 1 | dice at Rook's table | his cousins, in every city |
| 0:12 | 1 | **embers**, when one first meets Ysra, with a wooden sword | everywhere |
| 0:25 | 1 | clues in the camp, and **the password** | the ball in 6 |
| 0:35 | 1 | **a foe who borrows**: Red Marn | Vail |
| 0:55 | 2 | **a blow that can be broken** | every boss |
| 1:10 | 3 | **the deck, and the rudder**: she always pulls to the north | the way to the tower |
| 1:20 | 3 | **foes that can be seen**, and Collectors | from here on |
| 1:25 | 3 | **ice**: whoever steps on it slides until something stops them | 7 |
| 1:35 | 3 | **the bell**: guiding a boat by sound | the tower |
| 1:45 | 4 | **mirrors** | the tower |
| 2:05 | 4 | **a foe among his reflections** | |
| 2:15 | 5 | **a guest**, and **the mine cart** | |
| 2:50 | 6 | **the ball**: a chapter without a fight, until its end | |
| 3:20 | 7 | **the dark**, and a circle of light | 8 |
| 3:45 | 7 | **stoking has a price**: Vail; **the notebook is read** | 9 |
| 4:00 | 8 | **three heroes alone**: a siege, a letter, a trail | |
| 4:18 | 8 | **the lantern** | |
| 4:30 | 9 | **passing on**, and **who holds which floor** | |
| 4:55 | 9 | **the book**, then **Give** | |

### 3: ice, and the bell

- **Ice.** The frozen lake of the Frostmark is a puzzle of sliding. A new kind of ground repeats the
  step until the way is blocked, in `arrive`. Chests there are the prize, and the way
  over the lake is a short cut.
- **The rudder.** On the deck of the boat one holds her on her course for ten seconds to half a minute, and she pulls to
  the left. How one travels by sea is in [the lands](world.md#by-sea). It is a joke until chapter 7.
- **The bell.** It is dark, and a boat is out there. Each stroke shows it for a moment and draws
  it towards the ear. Two bells, left and right; rocks between. A minute, and nobody drowns:
  he only gets wetter.

### 4: mirrors

A beam comes in at the top of the screen, and mirrors on pedestals turn by a quarter when one
looks at them. The beam is drawn into the playfield, and changes only when a mirror does. Light
opens glass doors, and wakes what sleeps in the dark. Five floors: one mirror, then two, then a beam
that has to be split, then one that the party blocks by standing in it, then the great lamp.
Beyond the edge of the terraces one sees the sky, a gradient that goes from morning to evening as
the chapter goes on.

### 5: the cart

It is seen from the side and runs by itself. A jumps, B ducks, and up and down choose the rails at
a fork. The mine passes in bands at different speeds. Two minutes in three parts, each of which
begins again at its start. Bats, gaps, and Marn, who shouts what comes next and is wrong once. It
is the only game of reflexes, and after three attempts Marn offers to steer.

### 6: the ball

Twenty minutes of trials, talk and hiding. The player gives each hero a part: who
dances, who distracts, who opens the safe. Bad casting is the funnier way. Guards look
in one direction, and what they see is marked on the floor. Whoever is caught is
politely shown out, and comes in again through the kitchen. Three secrets make the safe
easier; one is enough.

In the middle is **an auction**: bidding against a masked gentleman for a box. One can bid
gold that one does not have. He knows it. He is Mister Vail, and lets the party win. The rest is
written in the notebook, and in his book too.

### 7: the dark

It covers all but a circle around the leader. The circle grows with the
embers in the pool, so how one fights decides how far one sees, and who owes sees least. Frozen
people are shapes at its edge. In the last hall Finn goes ahead alone, and hears someone sweeping.

### 8: alone, and the lantern

There are **no fires**. The pool cannot rise above zero, so one can only
borrow, and what is owed goes along from fight to fight. Flame does nothing. It lasts half an hour
and is meant to feel like that.

- **Bran: the siege.** Nine foes, three at a time, with Ysra and two guards. Between the waves
  there is one minute in the streets, to choose what is barred, who rests, and who stands beside
  him. People he has paid back come by themselves. A test plays a hundred nights for each party:
  at level 10 the gate holds in nine of ten and more for whoever uses the minutes or has paid
  three debts, and nearly never without either; at level 8 it takes both. If the gate falls they
  hold the next street, and after that the square, where nobody loses.
- **Lyra: the letter.** Three trials of Mind to read a burnt contract, and seven letters from her
  school that she has never opened. She can read one, or all.
- **Finn: the trail.** Footprints in the snow, some of them his own from the way before. No
  fights: he hides from what the others fight. At the end is a door, and one has to wait. Really
  wait: whoever presses A says the wrong thing.
- **The lantern.** The flame has to be carried home, from the Old Shrine over the East Road and
  the Toll Bridge to the city's gate: four areas, about 120 steps. It loses a little with every
  step, and more in the wind. Each area has [a fire](world.md#the-lands) that can be lit from it
  and fills it up again. With that the *whole* area is light, and stays so. Whoever turns around
  sees a road of light where there was none. Foes come to the lantern. When it goes out, one
  begins at the last fire, as there now always is one.

### 9: passing on, and the tower

**Passing on.** Since Bran has torn the page, there is a new line in the fight: the first stoked
order in a round is passed to whoever acts next in the party. Theirs is stoked as well, and costs
nothing. The hands learn it an hour before the story says it.

**Who holds which floor.** The tower has six floors and closes behind one. The player says who of
those who came along stays on which: Orsola with the mirrors, Oona with the bell, the miners at
the lift. Who fits opens a short way. Who does not opens a longer and harder one. Nobody is lost.
Whoever was treated well can hold two. It takes about six minutes.

### Eira: the book

She does not fight. The cold around her does, twice a round, and a little harder each time.
She holds a hand with one of hers and **the book** with the other, and that is
what one strikes at: 21 lines, one for each city in each of three centuries.

- An order that lands strikes out one line. Stoked or critical, two. A blow that lands on a
  guard, one a round.
- Stats decide little here, and that is right: no party can have too poor dice for the end.
- She says what is on some of the lines. The last is "Until spring."

Simulated, it takes eight or nine rounds and is won in more than 99 of 100, also at level 11, and
also with stats of 9. The first draft had her beaten down with 800 health, which is not how one
ends an argument with a child who is right.

### Give

The Lender cannot be fought. Whoever tries hits for 0. Then the order *Fight* is
called *Give*:

1. **One flame a round**, as she can only look at one. The player chooses whose. That keeper steps
   forward and says one line, and the backdrop gets a little lighter.
2. The storm answers and hits everyone, harder each time. What the other two do in
   the round matters: Guard, Mend, a stoked Item.
3. **Nobody can lose any more.** Who falls is helped up at once by the keeper who gave last. The
   player is not told, and finds out when it is needed.
4. The pool now goes up to **seven**, and every flame given adds an ember to it. Giving makes one
   stronger. That is the point, and it is never said.
5. After the seventh the music is only a harp.

A city to which the party was kind does more: Orsola's mirror takes a whole storm, the miners
heal.

## Side stories

An hour, for whoever looks. Each is a debt in the notebook, ends in a scene, and gives
something one can use.

| Debt | |
|---|---|
| Per's fish | they have known each other for eleven years. Per would like to know its opinion |
| Odo, first to climb the north face | his flag in chapter 1; in chapter 9, over the ice, to the very top with it |
| The key below the mat | there is no mat. It is in Oster. It is a long story |
| The painter who was paid for two | wants to paint the king once more, warm |
| Rook's four cousins | dice in every city, each with one rule changed, for an odd die; the fourth, Raven, has stood in Hearthrow over his throw for a hundred years |
| Nils, who plays in the dark | he has rolled three sixes a hundred times. In the light it turns out to be true |
| The cold coins | they were its bell: a basket from Low Harbour, cast by Ida, hung at the pier, and rung for supper |

At the end the notebook shows its pages: what was given, what was paid, and what one would do next
time. That, and not stronger foes, is the reason to begin again.

## Comfort

- **Saving** is at fifteen blue crystals: in every inn, in most areas outside, and before what waits
  at the end of a long way.
- **A lost fight** ends at the nearest inn, for half of the gold. A boss can also be tried again at
  once, as strong as at its start.
- **In the north and in the Long Night** there is no inn: one wakes up in the street before the
  tower, in one of its ten beds, or at the last fire that was lit, which costs no gold.
- **Fewer fights.** Beyond the sea foes are lights that move about. Touching one from behind gives
  the party the first round.
- **Prices.** A step of weapon or armour costs what the fights of one chapter bring, so
  one can buy one of the two, and the other is found. Side stories pay for the rest.
- **Nothing is spent for nothing.** A hand that heals begins at whoever is hurt most, and the menu
  uses up nothing on the healthy. A shop says what a thing changes for each hero, and who gains
  most can put it on at once.
- **Two players.** The second pad gives the orders of the second and third hero in a fight, if
  somebody picks it up. Nothing asks for it.

### Experience comes from the story too

Nobody has to look for fights, and nobody is left behind. All three heroes get everything,
wherever they were at the time. The level is reached **before** the boss, who gives gold and
a die, but no experience that is needed.

| Chapter | Level | Takes | Fights before the boss | From the story | Together |
|---|---|---|---|---|---|
| 3 | 5 to 6 | 511 | 8 of 40 | 200 | 520 |
| 4 | 6 to 7 | 875 | 8 of 70 | 320 | 880 |
| 5 | 7 to 8 | 1383 | 8 of 110 | 510 | 1390 |
| 6 | 8 to 9 | 2059 | none | 2060 | 2060 |
| 7 | 9 to 10 | 2927 | 8 of 220 | 1170 | 2930 |
| 8 | 10 to 11 | 4011 | the siege, 1350; 4 of 220 | 1800 | 4030 |
| 9 | 11 to 12 | 5335 | 5 of 350 | 3600 | 5350 |

Chapters 4 and 5 give what their *place* in the order asks for, not their number. Only
`Train` turns it into a level, so a story that pays says so, as a won fight does: once, when the price is reached. After that
`Train!` in the menu says it.
