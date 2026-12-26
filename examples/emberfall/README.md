# Emberfall

A small role-playing game in Rivet. The flame of a village has gone out; a party
of heroes, made with dice, brings it back.

| Button | |
|---|---|
| directions | walk |
| A | talk, look, choose; hurries messages while held |
| B | back; hurries messages while held |
| Start, C | the menu |

- Each stat is the sum of three dice. MIGHT hits harder, AGILITY acts earlier,
  hits and dodges, BODY is health and defence, MIND is magic, LUCK makes critical
  hits.
- A blow takes half the attack less half the defence, and 1 to 6 more.
- Experience is spent: `Train` in the menu buys a level and raises a stat.
- Roads are safe. Monsters come now and then in meadows and in the cave, more
  often in high grass, and most in the woods.

Text is set in letters of their own width, on every machine: `label`, `centred`
and `tally` in `src/ui.rv` take cells as places and let the letters run on
by the pixel. Only the numbers that fly off in a fight keep to the cells.

The menu has the whole screen and a stage of its own, with 256 tiles for its
letters. Below it the party camps at a fire (`src/camp.rv`). An area leaves fewer,
at least 137, in the open land: enough for a full message box
with a question. So call `screen.stage` before writing, and add no larger windows
to an area. Lines are two tiles apart (`LINE` in `src/ui.rv`), as letters like `g`
hang into the tile below. The letters are drawn in `tools/emberfall_art/glyphs.py`.

## Adding to the story

Whatever happens is a script, a function that may wait. Put someone in an area (`fill_village` and its
like in `src/story_*.rv`) and say what they do:

```rust
person(4, 8, 9, Dir::Down, woman);       // speaks when spoken to
chest(8, 14, Item::Dew, 0, Flag::ChestWoods);
trap(14, 24, to_village);                // invisible, acts when stepped on
spot(20, 8, shrine);                     // invisible, acts when looked at

fn woman() {
    if is(Flag::FlameBack) {
        talk("MAUD", "The children are playing outside again!");
        return;
    }
    if ask("Will you take my sword?") {
        give(Item::Sword);
        set(Flag::HasSword);
    }
}
```

What has happened is remembered by the names in `Flag`, in `src/actions.rv`; a new
one needs one more place in `flags`.

Besides those there are `say`, `give_gold`, `pay`, `battle(group)` which says
whether the party won, `walk`, `vanish`, `shake`, `rest`, `heal_party`,
`play`, `play_music` and `warp`. Items and spells have scripts of their own in
`src/items.rv` and `src/spells.rv`, and areas have one for entering and one for
leaving in `src/world.rv`.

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

`make.py` writes `gfx`, `maps` and `src/ground.rv`, over any changes made there by
hand. It needs Blender 5; the environment variable `BLENDER` names the program if it
is not on the path. `make.py knight-front tree` renders only these again, and
`make.py --reduce` uses the renders there are, which are in `target/emberfall_art`.
`check.py` looks for tiles that fit no palette, and for colours that a Mega Drive
cannot tell apart.

All but the letters, the windows, the dice, and the hand, sparkles and
blows of a fight are 3D models that
were rendered beforehand, as in [Clay Rally](../rally):

| File | |
|---|---|
| `space.py` | the cameras, the sun and the sizes that all share |
| `rig.py`, `costumes.py` | the body of a person and its poses, and what each of them wears |
| `beasts.py`, `giants.py`, `treasure.py` | the models of the monsters, and of chests, the gate and fire |
| `yard.py`, `room.py`, `land.py`, `grotto.py` | the models of the village, of a house, of the open land and of the cave |
| `ground.py`, `swatch.py` | the grounds, of which each kind of corner is rendered once |
| `stagecraft.py`, `vistas.py`, `depths.py`, `night.py` | the scenes: under the sky, under the mountain, the camp and the title |
| `logo.py`, `title.py` | the letters of the title, and their colours |
| `render.py` | runs in Blender: each model by itself, four times as large, and its shadow |
| `looks.py`, `develop.py` | turn renders into pixels with the colours of the game |
| `kit.py`, `village.py`, `house.py`, `world.py`, `cave.py` | put the areas together, after the letters in `plans.py` |
| `../clay` | what Clay Rally uses too: solids, lights, running Blender, dithers |

- **People and monsters** have large heads and few, bright colours. A second render says what
  material each pixel is, and the light only chooses between the four shades of that
  material, so faces stay clean. Between two shades they have the same dither as the
  scenery, and the line around them has the dark colour of what it is around. Black is
  for eyes.
- **Areas are a kit** of small models, and what is long repeats a small part. All roofs
  repeat 8 pixels of one row of shingles, a fence repeats one post, and a wood is one
  tree again and again. So the village takes 529 tiles, tops included, a house 257,
  the cave 418 and the open land 916.
  Another house needs its letters in `plans.py` and a line in `HOUSES` of `village.py`,
  and hardly any new tiles.
- **Scenes go round.** What is behind a fight is seen from low, still without
  perspective, so that its left side fits its right one. What is far is built smaller.
  Where the windows of a fight cover it, no tiles are spent.

`colors.py` has the colours of the game and `palettes.py` those that go together.

Everything has the same scale, and light from the upper left. Somebody is 24 pixels
wide and 32 high, so a door is 40 high and a house 96.

Both consoles show the same pixels. The Mega Drive rounds the colours to its own,
and its screen is 64 pixels wider, so it shows more on both sides.
[What more palettes could do](../../docs/extra-palettes-plan.md) on a Super Nintendo
and a PC is a study so far.
