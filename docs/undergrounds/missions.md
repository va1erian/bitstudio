# The missions

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · **Missions** · [Presentation](presentation.md) · [Engine](engine.md) · [Production](production.md) · [Reviews](reviews.md)

A mission is a **job**, in a **region**, with **small print**, on two floors that are put together anew each time. Each of the four is a list from which one is
drawn, and they are made to get in each other's way.

## The eight jobs

| Job | In the last room | On the way out |
|---|---|---|
| **Fetch** | a heavy thing, and what sits on it | both hands are full |
| **Find** | somebody who is lost, behind something | walks along, is afraid of the dark, stops at every lamp that is out |
| **Quiet** | a nest, and what is in it. Three waves, or one large one | nothing in the hands. But what fled comes back, by the other doors |
| **Chart** | five marks on two floors. Four in any order; the fifth is in the last room, and appears on the map when the others are made | one knows more than ever, and half of it is wrong now |
| **Mend** | a machine: three parts, somewhere on the floor, and a riddle to put them in | it runs, and changes the region: the water sinks, the lifts go, the ice melts |
| **Bring** | an empty place, for a thing that one has carried *all the way in* | light hands. The Turn is earlier: as one comes onto the last floor |
| **Catch** | something fast that must stay alive. Tire it, corner it, throw a net or a dinner | it kicks. Every half a minute it gets loose, unless it is fed |
| **Guide** | what the guest wanted to see | the guest was there from the first room, had an opinion on everything, and wants to go back for the hat |

## The Turn

![The same room on the way in and on the way out](turn.png)

*The same room, on the way in and after the Turn. The left lamp was given. Drawn by Rivet3D.*

When the job is done, a deep bell, dust, and the camera shakes. Then:

1. Two of the ways that one came by **fall shut**. Every shutter **and every lock** opens, and up to two walls between rooms become doors. No room is cut off.
2. **All lamps go out** that were not given.
3. Rooms change by their own mark: a floor sinks, water rises, a cart has moved. Each pattern has a second state that its author has drawn.
4. No door falls on anybody: it waits, or pushes them out. A **Warden** starts at the job, a room behind, and takes the shortest way to the door.
5. The map keeps what one knew, in faded ink. New doors are drawn when one sees them.

The locks are for those who came down by a pit, or who have something to bring: without that rule about 15% of missions could leave them on the wrong side of a door, with
the key on the other (*calculated*).

It is fair, as the player can prepare for it: with lamps, with chalk, and with a look at the shutters on the way in, which show from which side they open.

## The regions

| | Cellars | Drowned Stair | Old Workings | Ice Halls |
|---|---|---|---|---|
| Under | Emberfall | Saltmere | Oster | Hearthrow |
| Looks like | brick, warm, crowded | green stone, moss, water | rock, planks, soot, glow from below | blue blocks, white light, haze |
| **What the ground does** | cracks: the third step falls | water that rises and falls by a wheel | carts on rails, lifts, planks over nothing | one slides until something is in the way |
| What the light does | many lamps, small ones | lamps go out when the water comes | fires below, that shine up | dark blue haze: one sees as far as one has flames. It is [light on corners, not fog](engine.md#fog) |
| What can be thrown | barrels, jars | nets, wet foes | coal, boulders, carts | ice blocks, which slide on |
| Riddles | jars and weights, false walls | what floats, and how high | rails, switches, what counterweighs what | mirrors, light through ice, blocks that slide |
| After the Turn | walls fall in, cellars join | the water is at the other height | all lifts are at the other end | the ice breaks where one has walked |

The Warm Hall, for contract 12, is one room that is drawn once and used once.

## Rooms and what they are for

A floor has eight rooms on a grid of 4 by 3. Each is a little larger than the screen, 17 by 13 cells of which about 13 by 10 are seen at once, and has up to four doors, each two cells wide. A room has a **role**, a **pattern** that a person has drawn
for it, and what the rules put onto its marks.

| Role | On two floors | |
|---|---|---|
| Fight | 4 | two to four foes, and something to throw them into |
| Crossing | 3 | the ground is the foe |
| Riddle | 2 | one on each floor has the key |
| Store | 1 | loot; sometimes Mrs Flott |
| Hearth | 1 on each floor | two cold lamps, a pot, a rest |
| Guest | in place of a fight, if there is one | somebody with a wish, a wager, or an axe |
| Door, stairs, the job | 4 | the ends of the two floors |

The first five rows are a bag of ten and the hearths beside it. It is shuffled until each key lies in a riddle and no kind comes three times in a row on the way in. So no kind is ever missing.

**Guests,** one or none in a mission, in the story as [the table](#what-is-new-and-when) says: Marn, who fights along for two rooms. Magpie, who bets that one cannot do the next one unhurt. A cousin of Rook's with a
stolen key, for sale. A cat behind a wall. Somebody who stands in the ice, and gets a lamp or does not. A Warden that has got stuck, and can be helped: it will remember.

## How a mission is made

1. **A way** of five or six rooms from the stairs to the end, over the grid, never through a room twice.
2. **Rooms beside it**, until there are eight. None behind the last one.
3. **A lock** somewhere on the way, and its **key** in a room beside it that one can get to before.
4. **Up to two shutters**: from a deep room back to an early one next to it, to be opened from the deep side.
5. **The Turn is worked out at once.** Two ways fall shut. Of all pairs that cut off no room, the one is taken that makes the most new doors, with three to seven rooms left to walk.
   If there is none, or no way out has a new door, the floor is thrown away and made again.
6. **Roles** from the bag.
7. **Patterns** from a pile for each role and region. What was used goes to the bottom of the pile.
8. **Things onto marks:** foes for a budget that grows with the floor, loot, lamps. Then a check: enough cold lamps, enough flames, nothing in a doorway.

Everything comes from **one number**, which is on the receipt. Whoever types it in gets the same mission. A test can walk ten thousand of them, and a mistake that a player finds can be found again.
So nothing else may have a say, also not what was played before. A free mission shuffles its piles from its number. In the story they are shuffled once, from the number of the story, and
the contract and the try say from which place on is dealt; all three are in the number on the receipt.

![One mission, on the way in and out](mission.png)

*One mission as the study made it. Blue is the way in, red the way out, red doors are new. Dark rooms are not on the way out, but can still be reached.*

## Tried

[`missions.py`](../../tools/undergrounds_art/missions.py) follows the first six steps, and walks through every mission that it makes. *Calculated* from
3,600 of them, and from guesses of what a room takes, such as 55 seconds for a fight and 170 for each job:

| | |
|---|---|
| Missions with a way in and a way out, a hearth on each floor, a store, and no room cut off by the Turn | all 3,600 |
| A mission of two floors, with the office | 17.6 to 19.1 minutes, by the job. Eight of ten are within 1.5 minutes of that |
| The last contract, three floors | 24.7 minutes |
| The whole story | **3.8 hours** |
| The way out | 4.3 rooms a floor, and 51% of its doors are new |

**How many patterns are needed?** One that comes back too soon shows how the trick is done. That matters for fights, crossings, riddles and the rooms of the jobs, ten in a mission
of two floors. A hearth or a stair may be known. **84 are drawn:**

| | Fight | Crossing | Riddle | Job | Stairs | Hearth | Store | Guest | |
|---|---|---|---|---|---|---|---|---|---|
| Each region | 7 | 5 | 4 | 2 | | | | | 18, four times |
| For all | | | | | 4 | 4 | 2 | 2 | 12, in the stones of the region |

Each can be mirrored, and all hangs on whether the eye takes that for a new room (*calculated*, a story without a lost try):

| Drawn | Rooms with a trick that were seen before, if a mirrored one is new | if it is not |
|---|---|---|
| 56 | 6 or 7 of 10 in contracts 6, 9 and 11, and 12 of 15 in the last | 8 or 9 of 10 whenever a region comes again |
| **84** | **none**, and then 0.5 of 15 in the last | 1 or 2 of 10 when a region comes for the second time, 9 of 10 at the third, all in the last |
| 116 | none | 2 to 3 of 10 in contracts 6, 9 and 11, 8 of 15 in the last |

So 84 are either just enough or far too few, and [trial 6](production.md#to-be-tried-first) says which. It costs a day, and has to come before the first pattern is drawn. Lost tries and free contracts
use up patterns as well. This is the first number that [may have to grow](reviews.md#still-open).

## What is new, and when

Four hours are carried by the story's contracts, as each brings something that has not been there:

| | Region and job | Ground | Foe | Tool | Small print | Guest |
|---|---|---|---|---|---|---|
| 1 | Cellars, fetch | cracks, pits | slime, bandit | | | |
| 2 | Cellars, quiet | jars that hide things | bat | hook | | Marn |
| 3 | Drowned Stair, find | water, wheels | spider | | the first | |
| 4 | Drowned Stair, chart | rafts | nipper | chalk | | Magpie |
| 5 | Old Workings, mend | carts, rails | wolf | keg | | Mrs Flott |
| 6 | Cellars, bring | the Turn comes early | a Warden on the way in | | two at once | Tilda, almost |
| 7 | Old Workings, catch | lifts | **the goat** | bell | | |
| 8 | Ice Halls, guide | ice, haze | slider, sweeper | | | the scholar |
| 9 | Drowned Stair, fetch | it rises while one is there | a Warden that swims | bellows | | the cat |
| 10 | Ice Halls, quiet | mirrors | shade; two Wardens | | | Halvard |
| 11 | Old Workings, find | everything on a slope | golem | plank | | a cousin |
| 12 | Ice Halls, bring | three floors | all of them, and then none | | none | everybody |

After that, regions can be mixed: a cellar with water, workings in the ice.

## Small print

From contract 3 on, a contract may have a clause. It pays more if it is kept, and nothing happens if it is not.

| Clause | |
|---|---|
| No lamp below may be lit twice | what goes out stays out |
| The client is asleep above | noise brings a Warden at once |
| By noon | 17 minutes below, and a clock that one can hear. Six to ten of ten missions fit at the pace of the study, by the job |
| Nothing is to be broken | jars count. There are many jars |
| The client would rather not know | nobody may be thrown into a pit |
| One tool only | |
| Whatever is found belongs to the client | no loot, double pay |
| Do not wake the thing on floor 2 | it is asleep in the middle of the way |
| Bring your own light | no flames down there but the lantern's, which is full with five at the start |
| Payment in soup | no money, a bite of each kind at the start |
| The way is known to be safe | the map is given. It is from before the Turn |
| Witnesses are to be present | Magpie comes along, and comments |

## Loot, and what it is good for

Money buys what makes the next mission *different*: a third contract on the desk, a coat, a tool that is ahead of the story, a shelf for finds. Things that were lost by
somebody in Emberfall go back to them, and they have something to say about it: 40 of those, on the shelves of the office. That is the collection, and the only list to complete.
