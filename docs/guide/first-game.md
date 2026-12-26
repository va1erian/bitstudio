# Your first game

Choose **File > New project** and pick the **Starter**, then press F5. A ship flies and
catches stars: arrows move it. This page builds a smaller game step by step, to show
what the parts are. You can type along in `src/main.rv` of a starter project, after
deleting what is in it and in `src/sound.snd`.

## A picture on the screen

```rust
let SHIP = image("gfx/ship.png", 16, 16);

struct Player { speed: fix = 2.0 }

on start {
    front.text(1, 1, "FLY!");
    spawn(
        Pos { x: 120.0, y: 160.0 },
        Sprite { image: SHIP },
        Player,
    );
}
```

- `image` names a picture of the project and the size of one frame in it. An asset is
  made by calling its type's name in a `let` at the top: `tiles` and `map` are two more.
- `on start` runs once, when the game begins.
- `spawn` makes an **entity**: a thing in the game. It is nothing but the **components**
  it is given. `Pos` and `Sprite` come with the language, and whoever has both is drawn.
  `Player` is our own.

`fix` is a number with a fraction. The type matters: `2.0` is a `fix`, and `2` is a
whole number.

## Something that moves

```rust
system fly {
    for (pos: mut Pos, player: Player) {
        if pad.left { pos.x -= player.speed; }
        if pad.right { pos.x += player.speed; }
        pos.x = pos.x.clamp(0.0, (screen.width - 16) as fix);
    }
}
```

A **system** runs once in every frame, 60 times a second. The `for` visits each entity
that has a `Pos` and a `Player`. `mut` says that the position will be changed.

`screen.width` is not the same on all machines, so nothing here says 320.

## Something to count

```rust
let mut seconds: i32 = 0;

system clock {
    if screen.ticks % 60 == 0 { seconds += 1; }
    front.number(1, 3, seconds, 4);
}
```

`let mut` outside of a system makes a **variable** of the whole game, such as a score.
Everything in the project can read and change it.

## Make it yours

Double click `gfx/ship.png` in the explorer. It opens in the picture editor; paint, press
Ctrl+S, and run again.

If something is wrong with the program, it is in the list of **Problems** as you type.
Click a line there to go to the place.

Next: [entities and systems](entities.md), or straight to
[the cookbook](../cookbook/index.md).
