# Saving a game

A ship gathers stars, for as long as you like. Start keeps the journey in one of three
slots, and it is there again after the console was off.

## What is saved

`@saved` before a variable makes it a part of the saved game, with the range that it is
held to:

```rust
@saved(0..=99999) let mut stars: i32 = 0;
@saved(0..=screen.width - 16) let mut ship_x: i16 = 120;
@saved(16..=screen.height - 16) let mut ship_y: i16 = 160;
```

`save.keep(slot)` saves them all, and `save.load(slot)` brings them back. The numbers come from
outside of the program, so none is trusted: whatever a file says, the ship is on the screen.

`save.keep` reads everything back. Only when it says `true` is the game saved, so show
the player what it says. If the power fails halfway, the slot still has the game that was
saved before.

## A list of slots

`save.kept(slot)` says whether there is a game, and `save.peek(stars)` how many stars it has,
without loading it. So the list changes nothing.

## A new version

There is nothing to do. When what is saved changes, a game that an older program saved
counts as none, instead of being read wrong. To go on with older games, mark what is new
with `since 2`: see [Saved games](../language.md#saved-games).

## What to save

Save what cannot be worked out again. Pictures, music and who stands where usually
follow from a few numbers. Entities cannot be saved as they are, so this program copies
the place of the ship into two variables first.

## The whole program

```rust
let SHIP = image("gfx/ship.png", 16, 16);
let STAR = image("gfx/star.png", 8, 8);

struct Player;
struct Star;

let mut playing: bool = false;
let mut slot: u8 = 0;

// What is saved.
@saved(0..=99999) let mut stars: i32 = 0;
@saved(0..=screen.width - 16) let mut ship_x: i16 = 120;
@saved(16..=screen.height - 16) let mut ship_y: i16 = 160;

on start { show_slots(); }

// ---- The slots ----

fn show_slots() {
    front.text(8, 6, "CHOOSE A JOURNEY");
    for i in 0..save.slots {
        let y = 10 + i as i16 * 2;
        if save.kept(i) {
            front.text(10, y, "STARS");
            front.number(16, y, save.peek(stars), 5);
        } else {
            front.text(10, y, "EMPTY");
        }
    }
}

system choose if !playing {
    if pad.pressed.up && slot > 0 { slot -= 1; }
    if pad.pressed.down && slot < save.slots - 1 { slot += 1; }
    for i in 0..save.slots {
        front.text(8, 10 + i as i16 * 2, if i == slot { ">" } else { " " });
    }
    if pad.pressed.a { begin(); }
}

fn begin() {
    if !save.load(slot) {
        stars = 0;
        ship_x = 120;
        ship_y = 160;
    }
    front.clear();
    front.text(1, 1, "STARS");
    spawn(
        Pos { x: ship_x as fix, y: ship_y as fix },
        Sprite { image: SHIP },
        Hitbox { w: 16.0, h: 16.0 },
        Player,
    );
    new_star();
    playing = true;
}

fn leave() {
    for (pos: Pos, Player) {
        ship_x = pos.x as i16;
        ship_y = pos.y as i16;
    }
    let kept = save.keep(slot);
    for (thing: Entity, Pos) { thing.despawn(); }
    front.clear();
    show_slots();
    front.text(8, 18, if kept { "SAVED" } else { "THAT WAS NOT SAVED" });
    playing = false;
}

// ---- The game ----

fn new_star() {
    spawn(
        Pos {
            x: random(screen.width as u16 - 8) as fix,
            y: 24.0 + (random(160) as fix),
        },
        Sprite { image: STAR },
        Hitbox { w: 8.0, h: 8.0 },
        Star,
    );
}

system steer if playing {
    for (pos: mut Pos, Player) {
        if pad.left { pos.x -= 2.0; }
        if pad.right { pos.x += 2.0; }
        if pad.up { pos.y -= 2.0; }
        if pad.down { pos.y += 2.0; }
        pos.x = pos.x.clamp(0.0, (screen.width - 16) as fix);
        pos.y = pos.y.clamp(16.0, (screen.height - 16) as fix);
    }
}

system gather if playing {
    for (ship: Entity, Player) {
        for (star: Entity, Star) {
            if touching(ship, star) {
                star.despawn();
                stars += 1;
                new_star();
                return;
            }
        }
    }
}

system show if playing {
    front.number(7, 1, stars, 5);
    if pad.pressed.start { leave(); }
}
```

## Going on

- Ask before a journey is written over, or let the player choose the slot at the end.
- Save without being asked, at the end of each level. Do it at a quiet moment: a
  console needs about 3 frames for 150 bytes, and 17 for a full slot.
- On a PlayStation `save.keep` is `false` without a memory card, and with a full one. Say so, and let the
  player try again.
- Keep a table of best scores in a slot of its own.
