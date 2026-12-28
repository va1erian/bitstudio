# The tracks

[Overview](README.md) · [Gameplay](gameplay.md) · **Tracks** · [Presentation](presentation.md) · [Production](production.md) · [Reviews](reviews.md)

## What a track is made of

A world is 1024x1024 pixels, as today: 8 by 8 pieces of 128 pixels. A piece is grass, a straight, or a quarter
circle. That stays, because it makes a world small enough for a console. Six pieces are new, and a track has **one or two of
them, for 120 tiles together**:

| Piece | | Tiles, *estimated* |
|---|---|---|
| Crossing | two straights in one. The route goes through it twice, and the stops keep it apart | 60 |
| Leap | a crossing with a mound on either side of one of the roads, 40 pixels from the middle of the other | 100 |
| Mound | on a straight, lying either way | 40 |
| Pad | on a straight, half as wide as the road | 30 |
| Ford | on a straight, with a shore on either side | 60 |
| Sharp bend | a quarter circle of 32 pixels in place of 64, with short straights at both ends. The one corner for which one brakes | 80 |

**More kinds of corners.** *Built after step 3.* Somebody who had played said that the tracks use the same curve everywhere, and asked for roads
that are not only upright or level. So these are new:

| Shape | | Names in `pieces.py` |
|---|---|---|
| Slanted | at 45 degrees on the screen, from the middle of one side to that of the next | `se%` |
| Bend by an eighth | into a slanted road and out of it. It lies on two pieces, half on each | `wEs`, then `Ws%` |
| Wide bend | two of those in a row, with 109 pixels in place of 64. One is as fast around it without a drift, and a drift has to be held against | `wEs`, `WS`, `Nsw` |
| Bend from slanted to slanted | with 90 pixels | `ns%e` |

A road is lit from all four sides now, so that one picture of a shape does for all its mirrors. *Measured:* with nine or ten shapes beside the start and the
crossing, First Furrow has 1224 different tiles and Long Drop 1205, and `alike.py` replaces what is more than 900 by ones that look nearly the same.
Mirrors are different *cells* though, 1593 and 1750, for which a map had to be allowed to have more than 1024.

*Built in step 1,* in grey: crossing, leap, mound, pad, water in place of a ford, and the sharp bend. They are on a track of their own, the **Proving
Ground**, with mud and ice, and the title offers it beside First Furrow until the real ones are there.

**A leap has to be one piece.** With a mound on the piece before a crossing one takes off 64 pixels from its middle going east, and 85 going
north, because a step north is only three quarters as long on the screen. No [jump](gameplay.md#jumps) of a sensible length is right for both.

**Mounds and pads are at least two tiles long.** A rival feels the ground only every fourth frame (`cars.rv`), which is 12 pixels in
a spurt.

**Room for them.** *Measured* on today's track: 604 of its 890 different tiles have road on them, and 286 show grass, shadows and seven
kinds of things. A kind of thing takes about 40. So a track has four kinds and not seven, and that pays for it.

**What a good track has:** one straight that is long enough for a slipstream, a half circle, two corners in a row that go opposite ways, one thing
that only this track has, and its best corner in the last quarter.

## The eight tracks

Each was laid out on the grid by a throwaway script, which checked that it closes, that no piece is used twice but
straight across, and that no crossing is next to the start. Then the [search](gameplay.md) drove it, with round bends, dry roads and no mounds.
`S` is the start, and all of them begin eastwards. The times are from before step 1. With [the numbers as built](gameplay.md#the-drift) First Furrow
takes 27.6 and 24.1 seconds. After step 3 First Furrow and Long Drop were laid out anew, with [more kinds of corners](#what-a-track-is-made-of): 23.4 and 21.2
seconds, and 32.1 and 30.6.

| | Track | Place | Length | Bends | Crossings | Best lap, without drifts | With them | Laps | Race |
|---|---|---|---|---|---|---|---|---|---|
| 1 | First Furrow | Meadow | 4720 | 18 | 0 | 27.7 s | 24.7 s | 3 | 1:14 |
| 2 | Barn Dance | Meadow | 5296 | 16 | 0 | 31.4 s | 27.8 s | 3 | 1:23 |
| 3 | Long Drop | Quarry | 5316 | 10 | 3 | 32.5 s | 30.4 s | 3 | 1:31 |
| 4 | Crossfire | Quarry | 4740 | 12 | 2 | 28.7 s | 25.5 s | 3 | 1:17 |
| 5 | Low Tide | Shore | 4484 | 12 | 0 | 26.8 s | 24.4 s | 3 | 1:13 |
| 6 | Driftwood | Shore | 3675 | 16 | 0 | 21.5 s | 19.5 s | 4 | 1:18 |
| 7 | Thin Ice | Frost | 4996 | 12 | 0 | 30.3 s | 27.3 s | 3 | 1:22 |
| 8 | Cold Snap | Frost | 5679 | 12 | 2 | 34.6 s | 31.7 s | 3 | 1:35 |

The race is the best lap with drifts, times the laps. People will take longer, and pads and items make it shorter.

```text
 First Furrow   Barn Dance     Long Drop      Crossfire
 (there)
 ┌──┐·┌┐·       ┌───┐·┌┐       ┌S─┐····       ·····┌─┐
 │··└─┘│·       │···│·││       │··│·┌─┐       ··┌┐·│·│
 └┐····│·       └─┐·└─┘│       │··│·│·│       ··└┼─┼┐│
 ·│·┌┐·│·       ··│····│       └──┼─┼─┘       ···│·│││
 ┌┘·│└─┘·       ┌─┘·┌──┘       ···│·│··       ┌──┘·│└┘
 │··└──┐·       │···└──┐       ┌──┼─┘··       │····│··
 └─S───┘·       └──S───┘       │··│····       └─S──┘··
                               └──┘····

 Low Tide       Driftwood      Thin Ice       Cold Snap
 ┌──S───┐       ········       ┌──────┐       ┌─S──┐··
 │······│       ·┌─┐┌─┐·       └─┐····│       │····│┌┐
 └──┐·┌─┘       ·│·││·│·       ┌─┘····│       └──┐·│││
 ···│·│··       ┌┘·└┘·└┐       │··┌───┘       ···│·│││
 ·┌─┘·└─┐       │······│       │··└───┐       ·┌─┼─┼┘│
 ·│·····│       └┐····┌┘       │······│       ·│·│·│·│
 ·└─────┘       ·└─S──┘·       └──S───┘       ·└─┘·└─┘
```

**As built,** with slanted roads and wide bends. `╱` is a slanted road, and a round top or side is a bend from slanted to slanted:

```text
 First Furrow        Long Drop
 · · · · ╱ ⌒ ╲ ·     ╭─S───╮ · · · ·
 · · · ╱ ╱ · ) ·     │ · · │ · ╱ ⌒ ╲
 · · ╱ ╱ · ╱ ╱ ·     │ · · │ · │ · │
 ┌───╱ · · │ · ·     ╰─────┼───┼───┘
 └─╮ · · ╭─╯ · ·     · · · │ · │ · ·
 ╭─╯ · · ╰─────┐     ┌─────┼───╯ · ·
 └─────S───────┘     │ · · │ · · · ·
 · · · · · · · ·     ╰─────┘ · · · ·
```

| Track | New pieces | What only it has |
|---|---|---|
| **First Furrow** | mound | nothing else that is new. One learns to drift here. The mound is on the last straight |
| **Barn Dance** | sharp bend | corners that go left, right, left. The short cut leads through the barn, whose roof hides the cars inside, and [hay](gameplay.md#items) closes it |
| **Long Drop** | leap | three crossings, and a leap over each. Whoever is too slow meets the rest of the field |
| **Crossfire** | crossing | a loop so tight that one is back at its crossing after **three seconds**, *calculated*, and meets everybody who is a little behind. At the other crossing a cart rolls over the road, always at the same beat of the song |
| **Low Tide** | ford, pad | two fords, each with a pad **in** the water. It rises with every lap. In the first the pads are the best line, in the second one wonders, and in the third they are a trap |
| **Driftwood** | sharp bend | small, all corners, hardly a straight. The one track where Diego is the favourite |
| **Thin Ice** | none, but ice | the longest straight, and then a half circle on ice. A drift begins a car's length earlier than one thinks |
| **Cold Snap** | leap | everything: ice, two leaps, a sharp eye for whoever comes down, and a long way home for a slipstream |

**The sharp bend** is in the last quarter of its track, where a race can still turn. Low Tide is the one track without a half circle: its
corners come in pairs that go opposite ways, and the water is its difficulty.

**The short cut** may not leave the stops of the road by more than 96 pixels, because the game counts them one after the other within that
distance (`cars.rv`). The tool checks it. Otherwise whoever takes it is put back.

**The Jug** is Barn Dance, Long Drop, Low Tide and Cold Snap the other way round. It needs a second table of the
road for each, which the tool writes, and a second grid. The cars are placed and turned by the route: today `car()` always looks east.
Nothing is painted for it.

## The four places

Each has its own light, one ground of its own, four kinds of things and a song.

| | Ground | Things | Light | What only this place has |
|---|---|---|---|---|
| **Meadow** *(there)* | grass, mud | house, barn, pine, hay | noon | hay that bursts when one drives into it |
| **Quarry** | red clay, gravel | crane, shed, cone, boulder | late afternoon, long shadows | layers of clay in five colours, where it was cut |
| **Shore** | sand, water | beach hut, boat, palm, rock | morning, pale | water that shines: it is [a hole in the picture](presentation.md#clay) |
| **Frost** | snow, ice | fir with snow, igloo, lamp, snowman | dusk, blue, lamps lit | tracks in the snow on either side of the road |

- **One light and one camera,** as [today](../README.md#from-models-to-tiles), and the sun stands where it stands: the cars are drawn once, for
  all places. Another time of day is another *colour* of light.
- **Every car has to be seen on every ground.** A pale car on snow, a blue one at dusk and a yellow one on sand are the hard cases. The cars get a dark
  edge, the grounds keep to the middle of the scale, and all 24 pairs are looked at in one picture before a place is painted.
- **Things that move** are not scenery. A place has one, as a small sprite: a cow, the cart, a gull, a snowman
  who takes off his hat to the leader.
- **Solid things give way** where that is funny. Hay and cones on the edge of the road burst into lumps, and are whole again on the next lap,
  two or three for a track. Houses do not give way.

## How one is made

1. **On paper, as eight lines** like those above. The script says at once whether it closes, and how long a lap is.
2. **Grey.** The tool makes it of today's pieces, and one drives it. If nobody wants a second go, it is thrown away. That costs
   an hour, and no picture.
3. **Dressed.** Things are placed as letters, as in `layout.py` today, and the tool stops if there are too many
   tiles.
4. **Lumps, hay and what moves** are letters of the same maps, and the tool writes them into tables. The [things of a
   level](../../../docs/language.md#things-in-a-level) are no use here: they do not go on at the other edge of a world without edges, and
   seven of the eight tracks come close to it.
5. **Timed,** by a person with [the recorder](../../../docs/guide/machines.md#playing-the-same-thing-twice), and the table of the rivals is measured against that.
