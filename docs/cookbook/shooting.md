# Shots, enemies and waves

Hold A to shoot at what comes down in waves. Each wave is larger than the one before,
and its enemies take more hits.

## Shooting

Without a limit, a held button makes 60 shots a second. The ship counts the frames
until it is ready again:

```rust
system shoot {
    for (pos: Pos, player: mut Player) {
        if player.reload > 0 {
            player.reload -= 1;
        } else if pad.a {
            player.reload = RELOAD;
            play(PEW);
            spawn(
                Pos { x: pos.x + 4.0, y: pos.y - 8.0 },
                Sprite { image: STAR },
                Hitbox { w: 8.0, h: 8.0 },
                Shot,
            );
        }
    }
}
```

`pad.a` is true while the button is held. With `pad.pressed.a` every shot would need a
press of its own; then no reload time is needed, and thumbs get tired.

What leaves the screen must go, or the game fills up with shots that nobody sees:

```rust
system fly_shots {
    for (shot: Entity, pos: mut Pos, Shot) {
        pos.y -= SHOT_SPEED;
        if pos.y < -8.0 { shot.despawn(); }
    }
}
```

`spawn` does nothing when all places for entities are taken. There are 128 unless
`entities` in the project's settings says otherwise.

## Hits

```rust
system hit {
    for (shot: Entity, Shot) {
        for (target: Entity, enemy: mut Enemy) {
            if touching(shot, target) {
                enemy.hits -= 1;
                enemy.flash = 6;
                if enemy.hits == 0 {
                    target.despawn();
                    score += 50;
                    play(BOOM);
                }
                shot.despawn();
                break;
            }
        }
    }
}
```

- `break` leaves the inner loop, so a shot hits one enemy and not two that overlap.
- `enemy: mut Enemy` changes the component in place.
- `flash` is for the eye: without an answer to each hit, an enemy that takes three of
  them looks as if it could not be hurt.

## Waves from a table

The numbers of all waves stand together, so making the game harder means changing a
table and not the program:

```rust
let COUNT: [u8; 4] = [4, 6, 6, 8];

let HITS: [u8; 4] = [1, 1, 2, 3];

let SWAY: [u8; 4] = [1, 2, 2, 3];
```

A system waits until everyone is gone, then for a moment longer, and sends the next:

```rust
system send_waves {
    if enemies_left() > 0 { return; }
    if pause > 0 {
        pause -= 1;
        return;
    }
    // After the last wave, that one comes again and again.
    let n = level.min(COUNT.len() as u8 - 1);
    for i in 0..COUNT[n] {
        spawn(
            Pos { x: 0.0, y: -16.0 - (i as fix) * 20.0 },
            Sprite { image: SHIP, flip: 2 },
            Hitbox { w: 16.0, h: 16.0 },
            Enemy {
                hits: HITS[n],
                angle: i * 32,
                home: (screen.width / 2 - 8) as fix,
            },
        );
    }
    level += 1;
    pause = 60;
}
```

The enemies start above the screen, each a little higher than the last. That alone
makes them arrive one after another. They sway with `sin`, whose angle is a `u8`: 256
is a full turn, so it can count up for ever and never needs to be set back.

```rust
system fly_enemies {
    for (pos: mut Pos, enemy: mut Enemy) {
        enemy.angle += SWAY[(level - 1).min(SWAY.len() as u8 - 1)];
        pos.x = enemy.home + sin(enemy.angle) * 80.0;
        pos.y += 0.5;
        if pos.y > screen.height as fix { pos.y = -16.0; }
        if enemy.flash > 0 { enemy.flash -= 1; }
    }
}
```

## The whole program

```rust
let SHIP = image("gfx/ship.png", 16, 16);
let STAR = image("gfx/star.png", 8, 8);

let RELOAD: u8 = 10;
let SHOT_SPEED: fix = 5.0;

// The waves: how many enemies, how many hits each takes, how fast they sway.
let COUNT: [u8; 4] = [4, 6, 6, 8];
let HITS: [u8; 4] = [1, 1, 2, 3];
let SWAY: [u8; 4] = [1, 2, 2, 3];

struct Player { reload: u8 }
struct Shot;
struct Enemy { hits: u8, angle: u8, home: fix, flash: u8 }

let mut level: u8 = 0;
let mut pause: u8 = 60;        // frames until the next wave
let mut score: i32 = 0;

on start {
    front.text(1, 1, "SCORE");
    front.text(20, 1, "WAVE");
    spawn(
        Pos { x: 120.0, y: 196.0 },
        Sprite { image: SHIP },
        Player,
    );
}

system steer {
    for (pos: mut Pos, Player) {
        if pad.left { pos.x -= 2.5; }
        if pad.right { pos.x += 2.5; }
        pos.x = pos.x.clamp(0.0, (screen.width - 16) as fix);
    }
}

system shoot {
    for (pos: Pos, player: mut Player) {
        if player.reload > 0 {
            player.reload -= 1;
        } else if pad.a {
            player.reload = RELOAD;
            play(PEW);
            spawn(
                Pos { x: pos.x + 4.0, y: pos.y - 8.0 },
                Sprite { image: STAR },
                Hitbox { w: 8.0, h: 8.0 },
                Shot,
            );
        }
    }
}

system fly_shots {
    for (shot: Entity, pos: mut Pos, Shot) {
        pos.y -= SHOT_SPEED;
        if pos.y < -8.0 { shot.despawn(); }
    }
}

system send_waves {
    if enemies_left() > 0 { return; }
    if pause > 0 {
        pause -= 1;
        return;
    }
    // After the last wave, that one comes again and again.
    let n = level.min(COUNT.len() as u8 - 1);
    for i in 0..COUNT[n] {
        spawn(
            Pos { x: 0.0, y: -16.0 - (i as fix) * 20.0 },
            Sprite { image: SHIP, flip: 2 },
            Hitbox { w: 16.0, h: 16.0 },
            Enemy {
                hits: HITS[n],
                angle: i * 32,
                home: (screen.width / 2 - 8) as fix,
            },
        );
    }
    level += 1;
    pause = 60;
}

fn enemies_left() -> u8 {
    let mut count: u8 = 0;
    for (Enemy) { count += 1; }
    count
}

system fly_enemies {
    for (pos: mut Pos, enemy: mut Enemy) {
        enemy.angle += SWAY[(level - 1).min(SWAY.len() as u8 - 1)];
        pos.x = enemy.home + sin(enemy.angle) * 80.0;
        pos.y += 0.5;
        if pos.y > screen.height as fix { pos.y = -16.0; }
        if enemy.flash > 0 { enemy.flash -= 1; }
    }
}

system hit {
    for (shot: Entity, Shot) {
        for (target: Entity, enemy: mut Enemy) {
            if touching(shot, target) {
                enemy.hits -= 1;
                enemy.flash = 6;
                if enemy.hits == 0 {
                    target.despawn();
                    score += 50;
                    play(BOOM);
                }
                shot.despawn();
                break;
            }
        }
    }
}

system show {
    // Whoever was hit is upright for a moment.
    for (enemy: Enemy, sprite: mut Sprite) {
        sprite.flip = if enemy.flash > 0 { 0 } else { 2 };
    }
    front.number(7, 1, score, 5);
    front.number(25, 1, level as i32, 2);
}
```

## The sounds

The whole sound file, `src/sound.snd`:

```snd
sound PEW { instrument: lead, volume: 7, speed: 2, slide: -12, notes: "C6 G5" }
sound BOOM { instrument: noise, volume: 12, speed: 4, decay: 2, notes: "C4 G3" }
```

## Going on

- Let enemies shoot back, and use the [safe moment](collisions.md#one-hit-at-a-time)
  after a hit.
- Several kinds of enemies: an `enum` in `Enemy`, one more table, and a `match` in
  `fly_enemies`.
- Send `score` and `BOOM` through an [event](events.md).
