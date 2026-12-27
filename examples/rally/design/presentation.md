# How it looks, sounds and feels

[Overview](README.md) · [Gameplay](gameplay.md) · [Tracks](tracks.md) · **Presentation** · [Production](production.md) · [Reviews](reviews.md)

## Clay

The game is called Clay Rally, and today nothing in it is made of clay but the name. It gets a rule: **whatever happens, happens as it would to clay.**

| When | One sees |
|---|---|
| a car is hit | it is a flat disc in its own colour, rolls on, and pops up again |
| a car lands | it is pressed down by a pixel or two, and bounces once |
| two cars touch hard | a crumb flies off |
| hay or a cone is hit | it bursts into crumbs |
| the next track is shown | the lines of the track are rolled out like a string of clay, from the start to the start |
| somebody wins | the cup is still a lump. It is pressed into shape on the podium |
| a dare is done | a thumb is pressed into the card of the track |

**In the pictures** the models of `models.py` get rounder edges, uneven faces and the marks of fingers. The marks belong to the texture of a
material, so they are rendered and cost nothing. The ground gets them as grooves in the road, which are there today and look
like a comb went through.

**Water is a hole.** A game cannot change the colours of its tiles while it runs, but it can change the backdrop at any time. So fords and the
sea are left transparent, and the [backdrop](../../../docs/language.md#lines-with-a-colour-or-a-scroll-of-their-own) shines through. Its colour
changes by a step every half second, which looks like light on water, and by more with every lap on Low Tide. That takes no tiles, no
palette, and hardly any time.

## The cars

![Ada, Bruno, Clara, Diego, Emma and Frank in sixteen headings](cars.png)

*Tried:* six colours in the one palette that sprites have, made of today's red car. Red, blue and yellow are there; white and black
need nothing new, and violet two entries. Green was tried and is no good on grass. The ones above are those of the game, rendered, and
each has a thing of its own that is seen from above: Bruno horns, Clara a scarf, Emma a gramophone, Frank a mattress. Ada and Diego have stripes.

## The camera

| | |
|---|---|
| **Looks ahead** | up to 32 pixels in the direction of the drive, more the faster one is |
| **Is slow to turn** | the lead changes by at most a pixel a frame, so that a drift does not swing the picture, and by less in a spurt: car and lead together never move the picture by more than 3.5 |
| **Shakes** | 2 pixels for 8 frames when the player is flattened or lands crooked. Never for others |
| **Stands still** | three frames, when something hits the player. The one trick that makes a hit feel like one |

*Calculated,* at 2.6 pixels a frame, how far ahead one sees from the car to the edge:

| | Without the lead | With it |
|---|---|---|
| Sideways, on a Super Nintendo | 0.8 s | 1.0 s |
| Upwards, where a step is only three quarters as long | 1.0 s | 1.2 s |

## The co-driver

*Built in step 1.*

At this speed one sees a corner about a second before it comes. A rally has an answer: somebody who
reads out the road. **A sign at the upper edge shows what comes next, two seconds ahead,** and stays until it begins.

It speaks of groups and not of pieces, as a First Furrow with 18 bends would otherwise be a flicker. There are six signs, and
mirrored ones for the other side: **a quarter, a half circle, left and right in a row, a leap,** and since there are [more kinds of
corners](tracks.md#what-a-track-is-made-of) **an eighth and a wide quarter**, which one takes without a drift. A sharp bend shows the quarter larger, by letting it hop. The
tool finds the groups and writes them into the table of the road, so it costs one look a frame and one sprite.

It makes a new track playable on the first lap, without a map in the corner. A map is what everybody would expect
there, but it would take as many sprites on a line as three cars.

**It is also the only teacher.** Until somebody has earned a spurt with a drift for the first time, the sign for a half circle has an **A** beside
it, and never again after that.

## Signs of a race

| Where | What | |
|---|---|---|
| top left | the place, large | *(there)*. It hops when it changes, up for better |
| top right | the lap; below it the time | *(there)* |
| top right, below | the item, in a small round field | new |
| top middle | the co-driver, or 3, 2, 1 | new, and *(there)* |
| lower edge | the Roller's picture, when it is behind the player and near | new |
| above cars | what a rival feels: steam, a note, a drop, a laugh | *(there)*. For a second or two, and for two cars at a time at most |

Nothing else. No speedometer: speed is seen in the dust. No bar for the drift: sparks at the wheels say it where one looks anyway.

## Sound

| | |
|---|---|
| **Songs** | one for each place, Meadow's *(there)*; the title *(there)*; cards, tables and podium together. The last lap has the same song a step faster, after a bell |
| **Drifting** | a hiss of noise, and a click, a fifth higher the second time, when sparks change colour. So one can drift with eyes on the road |
| **Spurt** | the same sound for all of them |
| **Items** | one sound each, when it is thrown and when it hits. The Roller rumbles before one sees it |
| **People** | each rival has a horn of two notes. It sounds when they pass the player, or are passed |
| **The player's engine** | a short, low putt, struck again and again, in four steps: faster and higher with speed. A sound cannot change its pitch while it plays, but a new one can have another. *Built in step 1.* How it sounds after ten minutes nobody has judged yet. The options turn it off. The others have none |

**On a Mega Drive all of these share one voice,** because the song has a recorded guitar in it (`prelude/sound.rv`). A new effect ends the one before. So
they have a rank, and a lower one does not start while a higher one sounds:

1. a hit, and the warning of a Roller or a Lump
2. spurt, click, bell
3. items, horns
4. hiss and putt, which are struck anew every few frames and simply leave a gap

**Every warning is also seen,** so that nothing depends on hearing it.

No new recordings: all of it is played by the instruments of today.

## Between the races

| Screen | What one sees and does |
|---|---|
| **Title** | as today, with the four modes below it. Left alone it shows a race *(there)*, and now a different track each time |
| **Who drives** | the six cars in a row, turning. The chosen one drives a small circle, drifting. A name, three bars, and one line: "BRUNO. HE DOES NOT GO AROUND." |
| **The card of a track** | its name, its place, the string of clay, one's best time, who won here last, and [who dares one to do what](gameplay.md#cups). Three seconds, or a button |
| **The grid** | the camera begins at the last car, which is Frank's, and moves to the first; each hoots, and its name stands beside it. Then 3, 2, 1 |
| **The finish** | the car goes on by itself *(there)*, does one turn on the spot, and crumbs of clay rain down |
| **The table** | places and times *(there)*, with each car beside its name. The points run over to the sum one by one, and cars overtake each other in the list |
| **The podium** | three steps, three cars, the lump that becomes a cup. The others stand below. If Emma is one of them, there is a Slip before the middle step, and the winner slides off it once |
| **The shelf** | where the cups stand, three for each hardness, the cards with their thumbs, and empty rings in the dust where one is missing |

**Words** are few, and short enough for signs: names, places, one line for each driver, eight dares, a bit of mockery in the table. No
story, no dialogue. About 250 words in all.

## What polish means

Polish is not an adjective in this plan but a list. A track is finished when it has all of it.

| | |
|---|---|
| **An answer within a frame** | to every button: A is heard and seen in the frame in which it is pressed |
| **The drift** | dust that fans outwards, sparks in two colours, a nose that comes back softly at the end and not in one step |
| **The jump** | a shadow that gets smaller, a shorter one for a slow car, a bounce, dust on landing |
| **Contact** | a small bump is a small sound. A hard one is a crumb, a deeper sound and a push |
| **The rivals** | never in one heap for longer than a corner; at least one pass a lap that the player sees |
| **The start** | everybody gets away differently. The first corner is wide enough for three |
| **The picture** | nothing on `front` hides a corner, a mound or a lump with a question mark |
| **The end** | the last lap is announced, and heard |
| **Away and back** | from "again" to 3, 2, 1 in under two seconds |
| **No late frame** | in any race, on any machine. A [test](production.md#tests) says so |
| **First tries** | five people drive each track without being told anything. All of them drift by the third lap, and nobody asks what to do |
