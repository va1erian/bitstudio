# Effects

What made old games glow was often not a picture but a trick: changing something while the
screen was being drawn. Rivet has these tricks as plain functions.

## A sky of many colours

```rust
let DUSK: gradient = gradient(
    0, color(16, 16, 64), 90, color(150, 60, 120), 223, color(255, 170, 90));
let GLOW: gradient = gradient(0, color(60, 0, 0), 8, color(255, 200, 90), 15, color(60, 0, 0));

on start { screen.gradient(DUSK, 0); }

system bar {
    screen.bar(GLOW, 60 + (sin(screen.ticks as u8) * 20.0) as i16);
}
```

A `gradient` gives colours for some lines, and the compiler mixes those between. It is
shown wherever both playfields are transparent, takes no tiles, and once set it stays.

A **bar** is a short gradient that moves over it: a sunset, a scanner, a title that
shines. It is for one frame, so a system repeats it.

## Distance and water

```rust
let SKY = tiles("gfx/sky.png");
let RIPPLE: wave = wave(3, 32);

on start { back.fill(0, 16, 64, 12, SKY); }

system water {
    back.scroll_lines(128, 32, (screen.ticks / 4) as i16);
    back.scroll_lines(160, 24, (screen.ticks / 2) as i16);
    back.wave(184, 40, RIPPLE, screen.ticks);
}
```

`scroll_lines` gives some lines of the screen a scroll of their own. What is far passes
slowly and what is near passes fast, and a flat picture gets depth.

`wave` lets lines sway: water, heat, a dream.

## Fading

```rust
fn to_black_and_back() {
    for level in 0..=15 {
        screen.fade((15 - level) as u8);
        wait(2);
    }
    for level in 0..=15 {
        screen.fade(level as u8);
        wait(2);
    }
}

system door if !script.running {
    if pad.pressed.a { run(to_black_and_back); }
}
```

15 is full brightness and 0 is black. Change the scene in the dark, and nobody sees the
work.

## Lines and solids

The **canvas** is a bitmap to draw into: lines, triangles, and solids seen by a camera.

A program has one canvas. Its size and colours are set in `rivet.toml`:

```toml
[canvas]
width = 128
height = 96
inks = ["#dbb692", "#ffffff"]
```

```rust
system draw_solid if canvas.ready() {
    canvas.clear();
    canvas.camera(screen.ticks as u8, 24, 5.0);
    canvas.row(0, 2, -1.0, 0.0, 1.0, 2.0, 0.0, 0.0);
    canvas.row(2, 2, -1.0, 0.0, -1.0, 2.0, 0.0, 0.0);
    canvas.face(0, 1, 3, 2, 1);
    front.canvas(8, 2);
}
```

It is for a few pictures a second and not for 60: a console needs some frames to send one
to the screen. Keep what must move smoothly in sprites. Always ask for `canvas.ready()`.

## Small tricks that cost nothing

- **Shake:** scroll by 2 pixels every other frame, for a third of a second after a hit.
- **Blink:** take the `Sprite` away for two frames of every four.
- **Freeze:** let the game stand still for 4 frames at a heavy hit, with a counter that
  the systems ask in their `if`.

[Copper Coast](../../examples/copper) shows raster effects, [Sphere World](../../examples/shapes)
solids made of sprites, and [Chess 3D](../../examples/chess) the canvas. The rules and what
each effect costs are in
[the language](../language.md#lines-with-a-colour-or-a-scroll-of-their-own).
