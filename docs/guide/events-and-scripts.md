# Events and scripts

A system does one thing in one frame. Two features cover what does not fit into that:
**events**, when one thing has many effects, and **scripts**, when something takes time.
Both are functions. An event is declared without a body, and a script is a function that
is run beside the game.

## Events

The sound goes in a [sound file](sound.md), such as `src/sound.snd`:

```snd
sound DING { instrument: bell, volume: 11, speed: 3, notes: "E5 B5" }
```

The rest is code:

```rust
let STAR = image("gfx/star.png", 8, 8);

fn landed(x: fix);

struct Falling;
let mut landings: i32 = 0;

on start { drop_star(100.0); }

fn drop_star(x: fix) {
    spawn(Pos { x: x, y: 0.0 }, Sprite { image: STAR }, Falling);
}

system fall {
    for (star: Entity, pos: mut Pos, Falling) {
        pos.y += 2.0;
        if pos.y > 200.0 {
            landed(pos.x);
            star.despawn();
        }
    }
}

on landed(x) { landings += 1; }
on landed(x) { play(DING); }
on landed(x) { drop_star(random(200) as fix); }
```

`fn landed(x: fix);` names the event and what it carries, and `fall` calls it like any
function. So `fall` says what happened and knows nothing of points or sounds. Each `on` is one
effect, and may be in the file where it belongs. To add another, nothing else is changed.

All handlers run at once, in the order in which they are written, before the call is done.

**Use an event** when a second effect joins the first. For a single one that always
belongs there, a function is simpler.

## Scripts

```rust
fn count_down() {
    for n in 0..3 {
        front.number(18, 10, (3 - n) as i32, 1);
        wait(30);
    }
    front.text(17, 10, "GO!");
    wait(60);
    front.fill(17, 10, 3, 1, blank);
}

system again if !script.running {
    if pad.pressed.a { run(count_down); }
}
```

`run(count_down)` puts the function in the queue of scripts, and `wait(30)` lets half a
second pass. Meanwhile, systems run and the star keeps falling.
The script goes on after it with all its variables as they were.

A function can wait too, and with that you make the words your stories are written in:

```rust
fn until_pressed() {
    wait(1);
    while !pad.pressed.a { wait(1); }
}

fn greet() {
    front.text(2, 20, "PRESS A TO GO ON");
    until_pressed();
    front.fill(2, 20, 16, 1, blank);
}

system welcome if !script.running {
    if pad.pressed.b { run(greet); }
}
```

Three things to know:

- **Systems cannot wait.** They `run` a script instead. The compiler tells you if one
  tries, also through a function.
- **One script runs at a time.** Others queue, up to 8. For ten enemies that each do
  something slowly, use a component that counts frames.
- `script.running` is how systems step aside, so that nobody walks off during a talk.

## Which one?

| You want | Use |
|---|---|
| something in every frame | a system |
| several effects of one moment | an event |
| first this, then that, then wait for the player | a script |
| a pause for each of many things | a component with a counter |

**Go on:** [one thing, many effects](../cookbook/events.md),
[talk and cutscenes](../cookbook/scripts.md). All rules are in
[the language](../language.md#scripts).
