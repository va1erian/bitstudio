//! A made-up game under the debugger, as its snapshots would tell it.

use bitstudio::game::debug::Snapshot;
use rivet_pc::debug::{Entity, EntityComponent, Frame, FuncKind, Query, Reason, System, Variable};

/// The game of the guide's hunt for a bug.
pub const HUNT: &str = r#"let STAR = image("gfx/star.png", 8, 8);
let SHIP = image("gfx/ship.png", 16, 16);

struct Player;
struct Falling { speed: fix = 2.0 }

let mut score: i32 = 0;

on start {
    spawn(
        Pos { x: 152.0, y: 192.0 },
        Sprite { image: SHIP },
        Hitbox { w: 16.0, h: 16.0 },
        Player,
    );
    spawn(
        Pos { x: 156.0, y: 0.0 },
        Sprite { image: STAR },
        Hitbox { w: 8.0, h: 8.0 },
        Falling,
    );
    front.text(1, 1, "SCORE");
}

system fall {
    for (pos: mut Pos, falling: Falling) {
        pos.y += falling.speed;
        if pos.y > screen.height as fix { pos.y = -8.0; }
    }
}

system catch {
    for (ship: Entity, Player) {
        for (star: Entity, pos: mut Pos, Falling) {
            if touching(ship, star) {
                score += 1;
                pos.y -= 8.0;
            }
        }
    }
}

system show {
    front.number(7, 1, score, 4);
}
"#;

fn value(name: &str, value: &str) -> Variable {
    Variable {
        name: name.to_owned(),
        path: name.to_owned(),
        value: value.to_owned(),
        children: Vec::new(),
        elements: None,
    }
}

fn board() -> Variable {
    let mut board = value("board", "3 elements");
    board.elements = Some(3);
    board.children = (0..3)
        .map(|i| {
            let mut element = value(&format!("[{i}]"), "7");
            element.path = format!("board[{i}]");
            element
        })
        .collect();
    board
}

fn frame(name: &str, kind: FuncKind, line: u32) -> Frame {
    Frame {
        func: 0,
        name: name.to_owned(),
        kind,
        file: "src/main.rv".to_owned(),
        line,
    }
}

fn component(name: &str, fields: &[(&str, &str)]) -> EntityComponent {
    let fields = fields
        .iter()
        .map(|(field, value)| ((*field).to_owned(), (*value).to_owned()));
    EntityComponent {
        component: 0,
        name: name.to_owned(),
        fields: fields.collect(),
    }
}

fn system(name: &str, line: u32, queries: &[(&str, u32)], instructions: u64) -> System {
    let queries = queries.iter().map(|&(text, line)| Query {
        text: text.to_owned(),
        line,
        matches: 1,
    });
    System {
        name: name.to_owned(),
        file: "src/main.rv".to_owned(),
        line,
        conditional: false,
        queries: queries.collect(),
        instructions,
        breaks: false,
    }
}

/// The game while it runs.
pub fn running() -> Box<Snapshot> {
    let player = component("Player", &[]);
    let ship = component("Pos", &[("x", "152.0"), ("y", "192.0")]);
    let star = component("Pos", &[("x", "156.0"), ("y", "186.0")]);
    let falling = component("Falling", &[("speed", "2.0")]);
    Box::new(Snapshot {
        globals: vec![board(), value("score", "0")],
        entities: vec![
            Entity {
                slot: 0,
                components: vec![player, ship],
            },
            Entity {
                slot: 1,
                components: vec![star, falling],
            },
        ],
        components: ["Falling", "Player", "Pos"].map(str::to_owned).to_vec(),
        systems: vec![
            system("fall", 25, &[("(mut Pos, Falling)", 26)], 24),
            system(
                "catch",
                32,
                &[("(Player)", 33), ("(mut Pos, Falling)", 34)],
                61,
            ),
            system("show", 43, &[], 12),
        ],
        ..Snapshot::default()
    })
}

/// The game stopped on `line` with `score` points.
pub fn stopped(line: u32, score: u32) -> Box<Snapshot> {
    let mut snapshot = *running();
    snapshot.stopped = Some(Reason::Step);
    snapshot.frames = 93;
    snapshot.stack = vec![
        frame("catch", FuncKind::System, line),
        frame("fall", FuncKind::Function, 27),
    ];
    snapshot.locals = vec![value("ship", "#0"), value("star", "#1")];
    snapshot.globals[1] = value("score", &score.to_string());
    snapshot.watches = vec![
        Ok(value("score", &score.to_string())),
        Ok(value("#1[Pos].y", "186.0")),
        Ok(board()),
        Err("there is no `hp`".to_owned()),
    ];
    Box::new(snapshot)
}

/// The game stopped at the breakpoint where points are made.
pub fn caught() -> Box<Snapshot> {
    let mut snapshot = *stopped(36, 0);
    snapshot.stopped = Some(Reason::Breakpoint(0));
    Box::new(snapshot)
}

/// The snapshot out of its box.
pub fn snapshot(boxed: Box<Snapshot>) -> Snapshot {
    *boxed
}
