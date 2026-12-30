# Emberfall

A role-playing game in nine chapters, written in Rivet. The flame of a city has gone
out. Three heroes, made with dice, bring it back, and find out that this was only the
beginning: across the sea are more cities where nothing burns any more, and somebody
has a receipt for each of their fires.

![The title on the PC, a fight in the woods on the Mega Drive, a city of mirrors on the Super Nintendo](../../docs/images/emberfall.png)

![The brazier of Emberfall on the PC, a ride through a mine on the Mega Drive, the furnaces of Oster on the Super Nintendo](../../docs/images/emberfall_ways.png)

*From left to right: the PC, the Mega Drive and the Super Nintendo.*

## Playing it

```bash
rivet test examples/emberfall                 # its tests in Rivet, in tests/
rivet run examples/emberfall                  # in a window of the PC
rivet run examples/emberfall --target md      # the Mega Drive's program, in an emulator
rivet run examples/emberfall --target snes    # the Super Nintendo's
rivet build examples/emberfall                # the ROMs, for an emulator or a cartridge
```

| Button | Super Nintendo | Keyboard | |
|---|---|---|---|
| directions | directions | arrows | walk |
| A | B | Z | talk, look, choose; hurries messages while held |
| B | A | X | back; hurries messages while held |
| Start, C | Start, Y, X | Enter, C | the menu; in the mine cart and at sea, Start pauses |
| C in a fight | Y, X | C | chooses like A, but stokes the order with an ember, or borrows one |

- Each stat is the sum of three dice. MIGHT hits harder, AGILITY acts earlier,
  hits and dodges, BODY is health and defence, MIND is magic, LUCK makes critical
  hits.
- A blow takes half the attack less half the defence, and 1 to 6 more.
- The party shares a pool of embers, from -3 to 5. A stoked order does twice as much. One comes
  when a blow lands on somebody who guards, with a critical hit and when a foe falls. What
  is borrowed belongs to the foes: their next blow that lands does twice as much for each.
- Bosses announce their largest blow a round ahead, with a number. Whoever deals that much stops it.
- Experience is spent: `Train` in the menu buys a level and raises a stat.
- Roads are safe. Monsters come now and then in meadows and in the cave, more
  often in high grass, and most in the woods.
- Outside of fights three dice against a stat decide a trial. Whoever fails gets on by
  another way, and a friend may throw one die again, which is a debt.
- `Options` in the menu sets how loud the music and the effects are, from 0 to 10. The journey keeps it.
- `Notes` in the menu is Bran's notebook: what to do next, and what the party owes. Paid
  debts are crossed out. When somebody has something to say, C lets them talk at the fire.
- Odd dice are found, and changed at crystals. They fall in trials, blows and spells.
- Fifteen crystals save the journey, in one of three slots: one in each inn, one in most areas
  outside, and one before what waits at the end of a long way. The title then
  offers to continue.

## What it shows of Rivet

- One source for three machines. They draw the same pictures and play the same songs; a
  screen that is 320 pixels wide shows more of the land than one of 256.
- The story is told by scripts that wait: a talk, a walk, a trial of dice or a fight is one
  function from top to bottom (`src/story_*.rv`).
- `stage` says what is in video memory in each place, and the compiler reports what does
  not fit. The same tiles return in other colours by night (`src/night_land.rv`), in a city that
  has lost its flame (`src/pale_city.rv`) and in the houses of other towns (`src/homes.rv`).
- Lines that scroll by themselves: the mine passes in bands of different speed (`src/cart.rv`).
- Layers over sprites: tops of trees and roofs, rays of light, and a darkness with a round
  hole that goes along with whoever carries the light, by the pixel. On a Mega Drive the edge
  of the hole is a ring of sprites (`src/veil.md.rv`), and elsewhere a spotlight (`src/veil.snes.pc.rv`).
- Walking keeps up with the screen on both consoles, and a test counts the frames that
  come late (`crates/rivet-project/tests/emberfall/smooth.rs`). A Super Nintendo is late now and
  then in Hearthrow, and both are in the largest fights.

## Text and windows

Text is set in letters of their own width, on every machine: `label`, `centred`
and `tally` in `src/ui.rv` take cells as places and let the letters run on
by the pixel.

The menu has the whole screen and a stage of its own, with 256 tiles for its
letters. Below it the party camps at a fire (`src/camp.rv`). An area leaves fewer,
the city fewest: still enough for a full message box with a question. So call
`screen.stage` before writing, and add no larger windows to an area. Lines are two tiles apart (`LINE` in `src/ui.rv`), as letters like `g`
hang into the tile below. The letters are drawn in `tools/emberfall_art/glyphs.py`.

## Maps of the areas

```bash
rivet map examples/emberfall                  # all of them, in build/maps
rivet map examples/emberfall --filter tower   # only some
```

This makes a picture of each area as a whole, as a PC draws it, with the people and chests in it.
[`tours/areas.rv`](tours/areas.rv) says which there are, and at what time of the story. A new area needs a line there.

## The way through the story

| Area | Cells | |
|---|---|---|
| the city | 44x40 | the elder, the ranger Finn, two shops, an inn, a dice den, and the castle's gate |
| the Gate Road | 40x32 | the wall of the city, a shrine to rest at, and a sign that jokes |
| the Toll Bridge | 36x26 | the bandit who says it is his, and a way below it |
| the East Road | 40x32 | the cave, in a cliff higher than the screen |
| the Old Shrine | 32x28 | a painted flame, and the pillars of a ruin |
| the King's Landing | 32x28 | the boat; at low water, a way around the rocks |
| the mountains | 46x44 | a hermit, and the bandits' camp with its clues and chests |
| the castle | 29x30 | the king, his library and his armoury |
| the cave | 44x42 | a locked gate, a lake, and the wyrm |
| the Frozen Pier | 32x26 | beyond the sea: a lamp without a light, and snow that falls upwards |
| the Lake | 40x36 | ice on which one slides, with a chest in the middle |
| the Watchtower | 32x32 | a dark beacon, the tower of ice far away, and a cellar below |
| Saltmere | 32x26 | a harbour where nothing burns any more, and two bells |
| the deck of the boat | 24x18 | where the great voyages stop, with a rudder that pulls to the left |
| the Glass Road | 32x34 | the pier of Brightholm, a melted dune, and moths of glass |
| Brightholm | 40x61 | three terraces, of which only the upper one has daylight |
| the house of the lamp | 16x72 | five floors of mirrors, one above the other, and a man who sells the day |
| the Slag Road | 32x28 | the pier of Oster, and heaps of slag, of which one is still warm |
| Oster | 40x40 | four furnaces that shine and do not warm, and people who shout |
| the mine of Oster | 44x42 | a frozen lake, a door of ice, and the Cold Engine |
| Low Harbour | 44x36 | a city below the sea, behind a wall that freezes from the inside |
| the ball | 30x24 | the house of the Harbourmaster, where one is not a guest without a mask |
| Hearthrow | 48x44 | a city that has lent away every light, and somebody who sweeps |
| the tower | 20x96 | six floors, one above the other: a bell, ice, a mirror, a lift, ten beds, a hall |
| the gallery and the top | 20x16, 20x18 | seven lanterns, a door without a lock, and who is behind it |

1. Captain Ysra keeps the gate of the castle. She lets in whoever brings her proof
   from the bandits' camp, over the pass in the north.
2. The king gives the quest, and his seal opens the cave in the east.
3. The wyrm has the ember, and the brazier in the square needs it.
4. A messenger tells that other cities have lost their fire too. The king gives his
   boat to them, which lies at the pier south of the city.
5. Over the plank one goes aboard, and chooses a pier on the map of the world: `src/harbour.rv`
   lists them. The first voyage stops at the deck (`src/deck.rv`).
6. In Saltmere Sister Oona has a receipt instead of a flame. The party rings a boat in through
   the dark (`src/bell.rv`), and hears of three more cities.
7. In Brightholm Orsola counts the minutes of light that are missing. Rays, turned from mirror
   to mirror, open the way up to the great lamp (`src/mirrors.rv`), and there the party
   decides who gets the light. In the archive hangs a map with seven cities.
8. In Oster, before or after that, Red Marn takes the seat of Finn (`src/guest.rv`). The way down
   into the mine is a ride in a cart (`src/cart.rv`): A jumps, B ducks, up and down choose the
   rails. At the end of it the party breaks the Cold Engine or turns it down.
9. After both of them Low Harbour can be reached. Each hero gets a part for the ball
   (`src/story_ball.rv`), and one of them goes to the safe upstairs, past ushers whose glances
   are marked on the floor (`src/ball.rv`). The Harbourmaster fights with her hats. The book from the safe
   is read at sea, and then the boat shows the way to the north.
10. In the north only the Emberblade gives light: around a circle that is larger for each
   ember that was left in the last fight, all is black (`src/dark.rv`). Hearthrow has no music. The chapter ends at the top of the tower, on the map of
   the world (`src/story_eira.rv`).
11. In the Long Night the last fire is carried home from the pier.
12. Then it goes to whoever stands next in the line: a keeper in each city (`src/story_gift.rv`),
   in any order. All of them climb the tower (`src/story_climb.rv`), and one has to stay on each
   floor. At the top Eira's book is closed line by line (`src/book.rv`), and the last fight is
   none (`src/gift.rv`). The end is a walk (`src/story_walk.rv`) without foes, in which one
   sees what became of whom. It goes on after the last picture, and can be saved.

In the dice den (`src/den.rv`) one throws dice up to 21 against Rook, for 10 to 100
gold. Who holds at 19 wins about 5% of the stakes in the long run, who holds at 18
loses 9%.

Why the game is as it is, from its story to its tests, is in [the design](design/README.md). It gives
the story away.

The sky over Brightholm is a gradient, which goes from morning to evening with the story:
`open_sky` in `src/story_bright.rv`.

## Adding to the story

Whatever happens is a script, a function that may wait. Who and what stands in an area is
said by its map, `maps/*.map`, in lines that name a function of `src/placed.rv`, a place in
pixels and what else that function wants to know:

```
thing someone 128 144 look=VILLAGE_FOLK row=0 says=woman
thing treasure 208 528 flag=Flag::ChestWoods item=Item::Dew
```

`src/lights.rv` has the foes of the lands beyond the sea, which are seen before they are met:
`thing cold_light 448 208 group=Group::Tundra`. On the roads there stand Collectors, who ask for
an ember: `thing collector 96 336` (`src/collectors.rv`).

The map of the world is `src/atlas.rv`. C opens it from the notebook, and it shows each voyage, the
cities whose names are known, and where to go next: `aim("What to do", Area::Haven)` says both.
A new area costs a line in each table there. From chapter 3 on it also leads from one crystal to
those of the same side of the sea.

What a person says is a script in the story file of the area, `src/story_*.rv`:

```rust
fn woman() {
    if is(Flag::FlameBack) {
        talk("Maud", "The children are playing outside again!");
        return;
    }
    if ask("Will you take my sword?") {
        give(Item::Sword);
        set(Flag::HasSword);
    }
}
```

What has happened is remembered by the names in `Flag`, in `src/actions.rv`; a new
one makes older saved games count as none, as they do not have it. Anything else that has to come
back with a journey has `@saved` before it, where it is declared.

Besides those there are `say`, `give_gold`, `pay`, `battle(group)` which says
whether the party won, `walk`, `vanish`, `shake`, `rest`, `heal_party`,
`play`, `play_music` and `warp`. Items and spells have scripts of their own in
`src/items.rv` and `src/spells.rv`, and areas have one for entering in their story file.
`src/world.rv` lists the areas.

## Behind things

People walk behind trees, fences, roofs and the brazier. An area is painted in two
layers: the ground is in `back`, and the tops of things are in `front`, over the
sprites. `draw_cell` in `src/world.rv` puts both, from one map: the sheet of an area
has the ground in its upper half and, in the same order, the tops in its lower half.
`tools/emberfall_art/stage.py` finds the tops by itself, from where people can stand.

Windows are in `front` too, which goes with the map. So place them with `put`, `fill`
and `label` of `src/ui.rv`, which count from the corner of the screen, and take them
away with `close`, which shows the tops again. Open them only while the leader
stands.

## Pictures

The pictures and maps are made by programs in
[`tools/emberfall_art`](../../tools/emberfall_art):

```bash
pip install pillow numpy
python tools/emberfall_art/make.py
python tools/emberfall_art/check.py
```

`make.py` writes `gfx`, `maps` and `src/ground.rv`, those with [finer colours](#finer-colours) last, over any changes made there by
hand. It needs Blender 5; the environment variable `BLENDER` names the program if it
is not on the path. `make.py knight-front tree` renders only these again, and
`make.py --reduce` uses the renders there are, which are in `target/emberfall_art`, and says so
when a ground was rendered for an older plan of its area.
The rooms of the houses are plans in `plans_rooms.py`, and `src/rooms.rv` says which house has which.
They share the tiles of one sheet for each country, so a new room may need few that are not there yet.
`atlas.py` draws the map of the world, dot by dot. `check.py` looks for tiles that fit no palette, and for colours that a Mega Drive
cannot tell apart.

All but the letters, the windows, the dice, and the hand, sparkles and
blows of a fight are 3D models that
were rendered beforehand, as in [Clay Rally](../rally):

| File | |
|---|---|
| `space.py` | the cameras, the sun and the sizes that all share |
| `rig.py`, `costumes.py`, `dress_*.py` | the body of a person and its poses, and what each of them wears |
| `beasts.py`, `critters.py`, `giants.py`, `chill.py`, `gleaming.py`, `hatted.py`, `treasure.py` | the models of the monsters, and of chests, the crystal, the gate and fire |
| `yard.py`, `streets.py`, `room.py`, `land.py`, `grotto.py`, `crags.py`, `wayside.py`, `keep.py`, `frost.py`, `rime.py`, `ship.py`, `harbour.py`, `terrace.py`, `panes.py`, `mirrors.py`, `smelter.py`, `pitwork.py`, `machines.py`, `ride.py`, `hulls.py`, `flotsam.py`, `saloon.py`, `icework.py` | the models of the city, of a house, of the open land, the cave, the mountains, the castle, the Frostmark, the boat and the bells, Brightholm and its mirrors, Oster, its mine, its machines and the cart, Low Harbour, its rooms and what the sea has washed there, Hearthrow and the tower |
| `ground.py`, `swatch.py` | the grounds, of which each kind of corner is rendered once |
| `stagecraft.py`, `vistas.py`, `depths.py`, `frostscape.py`, `lightscape.py`, `pitscape.py`, `ballscape.py`, `icescape.py`, `nightscape.py`, `lastscape.py`, `night.py` | the scenes: under the sky, under the mountain, in the snow, on the roofs of Brightholm, in the mine of Oster, at the ball, in Hearthrow, before the wall at night, at the top of the tower, and the camp, the title and the last picture |
| `logo.py`, `title.py` | the letters of the title, and their colours |
| `render.py` | runs in Blender: each model by itself, four times as large, and its shadow |
| `looks.py`, `develop.py` | turn renders into pixels with the colours of the game |
| `kit.py`, `village.py`, `house.py`, `green.py`, `cave.py`, `mountains.py`, `castle.py`, `snow.py`, `deck.py`, `strait.py`, `haven.py`, `bright.py`, `parlour.py`, `glassroad.py`, `lamphouse.py`, `oster.py`, `pit.py`, `track.py`, `low.py`, `saloons.py`, `hearthrow.py` | put the areas together, after the letters in `plans*.py` |
| `homes.py`, `moonlight.py`, `pallor.py`, `awake.py`, `dark.py` | the same tiles in other colours, by night and in the cold, the people of Hearthrow awake, and the dark around a light |
| `effects.py`, `pennant.py`, `ui.py` | what is drawn by hand: blows and sparkles, a flag, windows, letters and dice |
| `../clay` | what Clay Rally uses too: solids, lights, running Blender, dithers |

- **People and monsters** have large heads and few, bright colours. A second render says what
  material each pixel is, and the light only chooses between the four shades of that
  material, so faces stay clean. Between two shades they have the same dither as the
  scenery, and the line around them has the dark colour of what it is around. Black is
  for eyes.
- **Areas are a kit** of small models, and what is long repeats a small part. All roofs
  repeat 8 pixels of one row of shingles, a fence repeats one post, and a wood is one
  tree again and again. So the city takes 860 tiles, tops included, a house 257,
  the cave 598, the Gate Road 713, the mountains 780, the castle 768, the frozen lake 642
  and Saltmere 435. More than 860 would leave a Super Nintendo too few for its letters.
  Another house needs its letters in `plans.py` and a line in `HOUSES` of `village.py`,
  and hardly any new tiles.
- **Scenes go round.** What is behind a fight is seen from low, still without
  perspective, so that its left side fits its right one. What is far is built smaller.
  Where the windows of a fight cover it, no tiles are spent.

`colors.py` has the colours of the game and `palettes.py` those that go together.

### Finer colours

A Mega Drive has 4 palettes for everything, so between two colours there are dots of both. The other machines have
11, and get [pictures of their own](../../docs/language.md#files-for-a-machine), such as
`gfx/village.snes.pc.png`. `python tools/emberfall_art/fine.py village` makes this one again, and all that
shares its palettes.

| File | |
|---|---|
| `blends.py` | while a `Book` is open, renders become blends of the colours of the game in place of dots of them |
| `finepaint.py` | paints each area, scene and person like that, with the same programs as before |
| `fine.py` | puts the blends where the sheet of the Mega Drive has each tile, and writes the pictures |
| `../clay/quantize.py` | finds the palettes, also for Hard Landing: for a sheet that is there by day and by night, one for both at once |
| `finecast.py` | which sheets share palettes: up to 6 for the tiles of a stage, and one for each group of sprites |

- **The layout is that of the other picture**, tile for tile. So maps and the program are the same, and the
  finer pictures take no more video memory. `check.py` makes sure of it.
- **The night has the dots of the day**, only in other palettes, so a cartridge has these tiles once.
- **Finer must not mean flatter.** A palette that is shared by too many hues has one colour left for each, and
  without dots that is flat. `fine.py` says so: it names each sheet that shows less of its render than the
  picture of the Mega Drive. Such a sheet belongs with others of its hues, or alone if its stages have a palette left.
- A new sheet goes into `finecast.py`. One that is not there looks the same everywhere, and needs a palette
  among those of its stage, or `rivet` says that there are too many. The letters, windows and dice are such sheets,
  as is the water that falls down cliffs.

Everything has the same scale, and light from the upper left. Somebody is 24 pixels
wide and 32 high, so a door is 40 high and a house 96.

The Mega Drive rounds colours to its own,
and its screen is 64 pixels wider, so it shows more on both sides.
[What more palettes could also do](../../docs/extra-palettes-plan.md) on a Super Nintendo
and a PC, roofs and clothes in other colours, is a study so far.
