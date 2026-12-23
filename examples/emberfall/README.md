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
- Experience is spent: `TRAIN` in the menu buys a level and raises a stat.
- Roads are safe. Monsters come now and then in meadows and in the cave, more
  often in high grass, and most in the woods.

Text is set in letters of their own width, on every machine: `label`, `centred`
and `tally` in `src/ui.rv` take cells as places and let the letters run on
by the pixel. Only the numbers that fly off in a fight keep to the cells.

## Adding to the story

Whatever happens is a script. Put someone in an area (`fill_village` and its
like in `src/story_*.rv`) and say what they do:

```rust
person(4, 8, 9, Dir::Down, woman);       // speaks when spoken to
chest(8, 14, Item::Dew, 0, Flag::ChestWoods);
trap(14, 24, to_village);                // invisible, acts when stepped on
spot(20, 8, shrine);                     // invisible, acts when looked at

script woman {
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
