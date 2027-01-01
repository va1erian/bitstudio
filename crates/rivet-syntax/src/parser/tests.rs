use super::{parse, parse_sounds, parse_tests, parse_value};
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
        problems[0].at.span().unwrap().start as usize,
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

#[test]
fn things_say_how_a_level_uses_them() {
    let source = "@place(always, FOE, 0, -8, -8) fn foe(x: i16, y: i16, reach: i16 = 24 * 2) -> Entity { none }
        @place fn bell(x: i16, y: i16) {}
        fn place(near: i16) -> i16 { near }";
    let functions: Vec<_> = items(source)
        .into_iter()
        .map(|item| match item {
            Item::Function(function) => function,
            other => panic!("{other:?}"),
        })
        .collect();
    let foe = functions[0].placed.as_ref().expect("it is a thing");
    assert_eq!(foe.life.as_ref().expect("a life").text, "always");
    assert_eq!(foe.look.as_ref().expect("a look").len(), 4);
    let given: Vec<_> = functions[0]
        .params
        .iter()
        .map(|p| p.value.is_some())
        .collect();
    assert_eq!(given, [false, false, true]);
    let bell = functions[1].placed.as_ref().expect("it is a thing");
    assert!(bell.life.is_none() && bell.look.is_none());
    assert!(functions[2].placed.is_none());
    let car = items("@place(CAR) fn car(x: i16, y: i16) {} on start {}");
    let [Item::Function(car), Item::Handler(..)] = &car[..] else {
        panic!("{car:?}");
    };
    let car = car.placed.as_ref().expect("it is a thing");
    assert!(car.life.is_none() && car.look.as_ref().is_some_and(|look| look.len() == 1));
}

#[test]
fn marks_of_what_is_saved() {
    let source =
        "@saved let mut a: u8 = 0; @saved(0..=9, since 2) let mut b: u8 = 0; let mut saved: u8 = 0;
        struct S { @saved a: u8, @saved(since 3) b: u8, @saved(0..=1) c: u8, saved: u8 }";
    let items = items(source);
    let [
        Item::Let(a),
        Item::Let(b),
        Item::Let(c),
        Item::Struct(_, fields),
    ] = &items[..]
    else {
        panic!("{items:?}");
    };
    let marked = [&a.saved, &b.saved, &c.saved];
    let fields = fields.iter().map(|field| &field.saved);
    let shape = |saved: &Option<crate::ast::Saved>| {
        let saved = saved.as_ref()?;
        Some((saved.range.is_some(), saved.since.is_some()))
    };
    let shapes: Vec<_> = marked.into_iter().chain(fields).map(shape).collect();
    let (plain, both) = (Some((false, false)), Some((true, true)));
    let (since, range) = (Some((false, true)), Some((true, false)));
    assert_eq!(shapes, [plain, both, None, plain, since, range, None]);
    for (source, wanted) in [
        (
            "struct S { @place a: u8 }",
            "a field has no `@place`, only `@saved`",
        ),
        ("@saved fn a() {}", "expected `let`, but found `fn`"),
        (
            "@saved(1..2) let mut a: u8 = 0;",
            "expected `..=`, but found `..`",
        ),
        (
            "@saved(1..=2, 3) let mut a: u8 = 0;",
            "expected `since`, and with which layout this came, but found `3`",
        ),
        (
            "@saved let mut a: u8 = 0; @saved(1) fn a() {}",
            "expected `..=`, but found `)`",
        ),
    ] {
        assert_eq!(messages(source)[0], wanted, "{source}");
    }
}

#[test]
fn wrong_annotations_are_explained() {
    for (source, wanted) in [
        ("@", "expected an annotation's name, but the file ends"),
        ("@place", "expected `fn`, but the file ends"),
        ("@place @place fn a() {}", "expected `fn`, but found `@`"),
        ("@place struct A;", "expected `fn`, but found `struct`"),
        ("@place(", "expected a value, but the file ends"),
        ("@place() fn a() {}", "leave out the `()`: write `@place`"),
        (
            "@place(near always) fn a() {}",
            "expected `)`, but found `always`",
        ),
        (
            "@place(A, 1, 2, 3, 4) fn a() {}",
            "`@place` takes a life and at most four values, which say how it looks",
        ),
        ("@place fn a();", "expected `{`, but found `;`"),
        (
            "@place fn a(x: i16 =) {}",
            "expected a value, but found `)`",
        ),
        (
            "@palce fn a() {}",
            "there is no `@palce`; there are `@place` and `@saved`",
        ),
        (
            "fn a(x: i16 = 1) {}",
            "only a function with `@place` can have usual values",
        ),
    ] {
        assert_eq!(
            messages(source).first().map(String::as_str),
            Some(wanted),
            "{source}"
        );
    }
}

#[test]
fn a_value_stands_alone() {
    assert!(parse_value("A.at(1) + 2").is_ok());
    for text in ["", "1 2", "1 +", "(", "\"a", "let"] {
        assert!(!parse_value(text).expect_err(text).is_empty(), "{text}");
    }
    assert!(parse_value(&"(".repeat(20_000)).is_err());
}

#[test]
fn tests_are_read_from_their_own_files_only() {
    let source = "test \"it holds\" { expect(true); } fn test() {} let expect = 1;";
    let (file, problems) = parse_tests(0, source);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(matches!(&file.items[0], Item::Test(name, _) if name.text == "it holds"));
    assert_eq!(file.items.len(), 3);
    let (file, problems) = parse(0, source);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(
        problems[0].message,
        "a test cannot be among the sources of the game"
    );
    // The rest is read all the same.
    assert!(
        matches!(&file.items[..], [Item::Function(_), Item::Let(_)]),
        "{file:?}"
    );
}

#[test]
fn wrong_tests_are_explained() {
    for (source, wanted) in [
        ("test \"\" {}", "a test's name says what holds"),
        ("test \"a\"", "expected `{`, but the file ends"),
        ("test \"a\" fn", "expected `{`, but found `fn`"),
    ] {
        let (_, problems) = parse_tests(0, source);
        assert_eq!(problems[0].message, wanted, "{source}");
    }
}

#[test]
fn a_computed_array_is_read() {
    let (file, problems) = parse(0, "let T: [u8; 4] = [for i in 0..=3 { let a = i; a }];");
    assert!(problems.is_empty(), "{problems:?}");
    let Item::Let(variable) = &file.items[0] else {
        panic!("{file:?}");
    };
    let ExprKind::Computed(computed) = &variable.value.kind else {
        panic!("{variable:?}");
    };
    assert_eq!(computed.name.text, "i");
    assert!(computed.inclusive);
    assert_eq!(computed.body.stmts.len(), 1);
}

#[test]
fn a_wrong_computed_array_is_explained_once() {
    for (source, wanted) in [
        ("[for 0..4 { 1 }]", "expected the name of the index"),
        ("[for i 0..4 { 1 }]", "expected `in`"),
        ("[for i in Foe { 1 }]", "expected `..`"),
        ("[for i in 0..4]", "expected `{`"),
        ("[for i in 0..4 { i }, 1]", "expected `]`"),
        ("[for i in 0..4 { i + }]", "expected a value"),
    ] {
        let source = format!("let T: [u8; 4] = {source};");
        let (_, problems) = parse(0, &source);
        assert_eq!(problems.len(), 1, "{source}: {problems:?}");
        assert!(problems[0].message.starts_with(wanted), "{problems:?}");
    }
    let deep = "[for i in 0..4 { ".repeat(20_000);
    let (_, problems) = parse(0, &format!("let T: [u8; 4] = {deep}"));
    assert!(!problems.is_empty());
}
