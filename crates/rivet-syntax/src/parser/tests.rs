use super::{parse, parse_sounds};
use crate::ast::{Binary, ExprKind, Item, SoundItem, StmtKind};

fn items(source: &str) -> Vec<Item> {
    let (file, problems) = parse(0, source);
    assert!(problems.is_empty(), "{problems:?}");
    file.items
}

fn sounds(source: &str) -> Vec<SoundItem> {
    let (file, problems) = parse_sounds(0, source);
    assert!(problems.is_empty(), "{problems:?}");
    file.items
}

fn sound_messages(source: &str) -> Vec<String> {
    let problems = parse_sounds(0, source).1;
    problems.into_iter().map(|p| p.message).collect()
}

fn messages(source: &str) -> Vec<String> {
    parse(0, source).1.into_iter().map(|p| p.message).collect()
}

fn body(source: &str) -> Vec<StmtKind> {
    let source = format!("fn f() {{ {source} }}");
    match items(&source).remove(0) {
        Item::Function(f) => f
            .body
            .expect("a body")
            .stmts
            .into_iter()
            .map(|s| s.kind)
            .collect(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn every_declaration_parses() {
    let source = r#"
        let G = 0.5;
        let T: [u8; 2] = [1, 2,];
        let mut level: u8 = 1;
        struct Game { score: i32 = 0, lives: u8 }
        let mut game = Game { lives: 2 };
        enum Mode { Title, Play }
        struct Ball;
        struct Brick { hits: u8 = 1 }
        fn hit(x: fix);
        fn add(a: i16, b: i16) -> i16 { a + b }
        system run if mode == Mode::Play { }
        on start { }
        on hit(x) { }
        let BALL = image("a.png", 8, 16);
        let T2: tiles = tiles("b.png");
        let M = map("c.map");
        let S2 = stage(BALL, T2);
    "#;
    assert_eq!(items(source).len(), 17);
}

#[test]
fn every_declaration_of_a_sound_file_parses() {
    let source = r#"
        // A comment.
        sound S { instrument: lead, notes: "C4" }
        music X { speed: 6, track { instrument: bass, notes: "C4" } track { notes: "." } }
        instrument L { decay: 2, fm { algorithm: 7, operator { level: 9 } operator { } } wave { waves: "9" } }
    "#;
    assert_eq!(sounds(source).len(), 3);
}

#[test]
fn a_block_reaches_from_its_name_to_its_brace() {
    let source = "music M { speed: 6, track { notes: \".\" } } sound S { notes: \"-\" }";
    let cut = |span: crate::Span| &source[span.start as usize..span.end as usize];
    let [SoundItem::Music(song), SoundItem::Sound(sound)] = &sounds(source)[..] else {
        panic!("not a song and a sound")
    };
    assert_eq!(cut(song.span), "M { speed: 6, track { notes: \".\" } }");
    assert_eq!(cut(song.groups[0].span), "track { notes: \".\" }");
    assert_eq!(cut(sound.span), "S { notes: \"-\" }");
}

#[test]
fn former_asset_words_say_what_to_write() {
    for (old, help) in [
        (
            "sprite A: (8, 8) = \"a.png\";",
            "`let A = image(\"picture.png\", width, height);`",
        ),
        ("tiles B = \"b.png\";", "`let B = tiles(\"picture.png\");`"),
        ("map C = \"c.map\";", "`let C = map(\"level.map\");`"),
        ("stage D { A, B }", "`let D = stage(..);`"),
        ("font: 90 = \"f.png\";", "`[font]` in rivet.toml"),
        ("font = \"f.png\";", "`[font]` in rivet.toml"),
        ("canvas: (64, 32) = [RED];", "`[canvas]` in rivet.toml"),
    ] {
        let found = messages(&format!("{old}\nfn f() {{ }}"));
        assert!(
            found.len() == 1 && found[0].contains(help),
            "{old}: {found:?}"
        );
    }
}

#[test]
fn a_sound_declaration_does_not_belong_in_code() {
    for word in ["sound", "music", "instrument"] {
        let source = format!("{word} A {{ speed: 1 }}\nfn f() {{}}\n{word} B {{ }}");
        let found = messages(&source);
        assert_eq!(found.len(), 2, "{word}: {found:?}");
        assert!(found[0].contains("write it in a `.snd` file"), "{found:?}");
    }
}

#[test]
fn code_does_not_belong_in_a_sound_file() {
    let source = "sound A { notes: \"C4\" }\nfn f() { let x = 1; { } }\n\
        sound B { notes: \"C4\" }\nlet Z = 1;\nmusic C { track { notes: \".\" } }";
    let (file, problems) = parse_sounds(0, source);
    assert_eq!(file.items.len(), 3, "{problems:?}");
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(problems[0].message.contains("`.rv` file"), "{problems:?}");
    assert_eq!(
        problems[0].span.start as usize,
        source.find("fn").unwrap_or(0)
    );
}

#[test]
fn precedence_follows_rust() {
    let stmts = body("x = 1 + 2 * 3 == 7 && a | b << 1 != 0;");
    let StmtKind::Assign(_, None, value) = &stmts[0] else {
        panic!("{stmts:?}")
    };
    let ExprKind::Binary(Binary::And, left, right) = &value.kind else {
        panic!("{value:?}")
    };
    assert!(matches!(left.kind, ExprKind::Binary(Binary::Eq, ..)));
    assert!(matches!(right.kind, ExprKind::Binary(Binary::Ne, ..)));
}

#[test]
fn heads_do_not_swallow_the_body() {
    let stmts = body("if a == B { c(); } for i in 0..N { } match M { 1..=2 | 4 => f(), _ => {} }");
    assert_eq!(stmts.len(), 2, "the match is the block's value");
}

#[test]
fn queries_bind_entities_and_components() {
    let stmts = body("for (p: mut Pos, !Dead, e: Entity, Ball, !Far) { e.despawn(); }");
    let StmtKind::Query(query, _) = &stmts[0] else {
        panic!("{stmts:?}")
    };
    assert_eq!(query.entity.as_ref().map(|n| n.text.as_str()), Some("e"));
    assert!(query.with[0].mutable && query.with[1].name.is_none());
    assert_eq!((query.with.len(), query.without.len()), (2, 2));
    for wrong in [
        "for (a: Entity, b: Entity, Pos) { }",
        "for (a: mut Entity, Pos) { }",
    ] {
        assert_eq!(
            messages(&format!("fn f() {{ {wrong} }}")).len(),
            1,
            "{wrong}"
        );
    }
}

#[test]
fn old_forms_say_what_to_write() {
    let both = messages("fn f() { despawn e; emit hit(1); }");
    assert_eq!(both.len(), 2, "one message for each: {both:?}");
    for (old, help) in [
        ("despawn e;", "e.despawn()"),
        ("emit hit(1);", "hit(..)"),
        ("match a { 1 => emit hit(), _ => {} }", "hit(..)"),
        ("for (Pos) without Dead { }", "!Component"),
        ("for e @ (Pos) { }", "e: Entity"),
    ] {
        let (_, problems) = parse(0, &format!("fn f() {{ {old} }}"));
        let mut found = problems.iter().filter_map(|p| p.help.as_deref());
        assert!(found.any(|h| h.contains(help)), "{old}: {problems:?}");
    }
}

#[test]
fn former_declarations_say_what_to_write() {
    for (old, new) in [
        ("const A: u8 = 1;", "`let`"),
        ("resource a: u8 = 1;", "`let mut`"),
        ("resource game { score: i32 = 0, lives: u8 }", "`struct`"),
        ("component Brick { hits: u8 }", "`struct`"),
        ("component Falling;", "`struct`"),
    ] {
        let found = messages(&format!("{old}\nfn f() {{}}\n{old}"));
        assert_eq!(found.len(), 2, "{old}: {found:?}");
        assert!(found[0].contains(new), "{old}: {found:?}");
    }
}

#[test]
fn former_code_blocks_say_what_to_write() {
    for (old, new) in [
        ("script greet { wait(1); }", "`fn greet()`"),
        ("event Hit(x: fix, y: fix);", "`fn Hit(..);`"),
        ("start { let a = 1; }", "`on start`"),
        ("system s when a > 1 { b(); }", "`if`"),
    ] {
        let found = messages(&format!("{old}\nfn f() {{}}\n{old}"));
        assert_eq!(found.len(), 2, "{old}: {found:?}");
        assert!(found[0].contains(new), "{old}: {found:?}");
    }
}

#[test]
fn a_function_without_a_body_is_an_event() {
    assert_eq!(
        messages("on hit() { }"),
        ["leave out the `()`: write `on hit {`"]
    );
    let [
        Item::Function(event),
        Item::Handler(_, none, _),
        Item::Handler(_, one, _),
    ] = &items("fn hit(a: u8); on hit { } on hit(a) { }")[..]
    else {
        panic!("not an event and two handlers")
    };
    assert!(event.body.is_none());
    assert_eq!((none.len(), one.len()), (0, 1));
}

#[test]
fn a_local_let_is_not_where_declarations_resume() {
    // The signature is wrong, so the whole function is skipped.
    let source = "fn f(a) { { c(); } let x = 1; let mut y = 2; }\nlet Z = 1;\nstruct S;";
    let (file, problems) = parse(0, source);
    assert_eq!(problems.len(), 1, "{problems:?}");
    let [Item::Let(z), Item::Struct(..)] = &file.items[..] else {
        panic!("{:?}", file.items)
    };
    assert_eq!(z.name.text, "Z");
}

#[test]
fn errors_do_not_hide_later_ones() {
    let found = messages("fn f() { let = 1; let b = ; }\nsystem { }\nfn g() { 1 < 2 < 3; }");
    assert_eq!(found.len(), 4, "{found:?}");
}

#[test]
fn hostile_nesting_is_an_error_not_a_crash() {
    for piece in [
        "(",
        "[",
        "-",
        "{",
        "if a {",
        "!",
        "f(",
        "match a { _ => ",
        "1 + ",
        "a.",
    ] {
        let source = format!("fn f() {{ {} }}", piece.repeat(20_000));
        assert!(!messages(&source).is_empty(), "{piece}");
    }
    let blocks = format!("music M {{ {} }}", "a {".repeat(20_000));
    assert!(!sound_messages(&blocks).is_empty());
}

#[test]
fn unfinished_programs_end() {
    for source in [
        "fn",
        "fn f() {",
        "system s if",
        "fn f()",
        "on a(",
        "enum E { A",
        "\"",
        "for",
    ] {
        assert!(!messages(source).is_empty(), "{source}");
    }
}

#[test]
fn unfinished_sound_files_end() {
    for source in [
        "sound",
        "sound S {",
        "music M { track {",
        "music M { speed: 1 track",
        "instrument I { fm { operator { level: 1 }",
        "\"",
        "}}} sound",
    ] {
        assert!(!sound_messages(source).is_empty(), "{source}");
    }
}
