use super::super::highlight::{DECLARATIONS, SOUND_WORDS};
use super::*;
use rivet_compiler::COMPLETIONS;
use rivet_syntax::KEYWORDS;
use xui_markdown::Document;

const GAME: &str = "\
struct Speed { x: fix = 0.0, y: fix }
struct Game { score: i32 = 0 }
let mut game = Game {};
let mut speeds: [Speed; 4] = [Speed {}; 4];
enum Mode { Play, Over }
let STAR = image(\"a.png\", 8, 8);
let WORDS = \"é\";
let LEVEL = map(\"a.map\");
let DUSK: gradient = gradient(0, color(0, 0, 0), 9, color(9, 9, 9));
fn boost(a: fix) -> fix { a }
fn landed(x: i16);
on landed(x) { }
";

const SOUNDS: &str = "\
instrument PLUCK { note: \"C2\" }
sound HIT { instrument: PLUCK, notes: \"C4 PLUCK kick\" }
";

fn sources() -> Vec<(String, String)> {
    [("src/game.rv", GAME), ("src/a.snd", SOUNDS)]
        .map(|(name, text)| (name.to_owned(), text.to_owned()))
        .into()
}

/// Where the word after `^` leads: a file with the text of its line from there
/// on, or a page with a heading.
fn jump_in(file: &str, marked: &str) -> Option<(String, String)> {
    let caret = marked.chars().position(|c| c == '^').unwrap();
    let text = marked.replacen('^', "", 1);
    let mut sources = sources();
    sources.retain(|(name, _)| name != file);
    sources.push((file.to_owned(), text.clone()));
    let found = find(Kind::Flat, &sources, file, &text, caret)?;
    Some(match found {
        Destination::Guide { page, heading } => (page.path.to_owned(), heading),
        Destination::Source(place) => {
            let project = sources.iter().find(|(name, _)| *name == place.file);
            let text = project.map_or_else(|| library(&place.file).unwrap(), |(_, t)| t);
            let line = text.lines().nth(place.line - 1).unwrap();
            let rest = line.chars().skip(place.column - 1).collect();
            (place.file, rest)
        }
    })
}

fn jump(marked: &str) -> (String, String) {
    jump_in("src/main.rv", marked).unwrap_or_else(|| panic!("{marked} leads nowhere"))
}

fn leads(marked: &str, file: &str, rest: &str) {
    let (to, found) = jump(marked);
    assert!(
        to == file && found.starts_with(rest),
        "{marked}: {to} {found}"
    );
}

#[test]
fn names_of_the_project_lead_to_their_declarations() {
    let game = "src/game.rv";
    leads("fn f() { bo^ost(1.0); }", game, "boost(a: fix)");
    leads("fn f() { boost^(1.0); }", game, "boost(a: fix)");
    leads("fn f() { game.^score = 1; }", game, "score: i32");
    leads("fn f() { ^game.score = 1; }", game, "game = Game");
    leads("fn f() { Mode::^Over; }", game, "Over }");
    leads("fn f() { spawn(^Speed { }); }", game, "Speed { x");
    leads("fn f() { spawn(Speed { ^y: 1.0 }); }", game, "y: fix }");
    leads("fn f() { e[Speed].^x = 1.0; }", game, "x: fix = 0.0");
    leads("fn f() { speeds[at[0] + 1].^y = 1.0; }", game, "y: fix }");
    leads("on ^landed(x) { }", game, "landed(x: i16);");
    let main = "src/main.rv";
    leads("enum Way { Up, ^Down }", main, "Down }");
    leads("system ^fly { }", main, "fly { }");
    leads("fn hit(^x: i16);", main, "x: i16);");
    leads("fn f() { play(^HIT); }", "src/a.snd", "HIT {");
    let bound = "system s { for (v: mut Speed) { v.^y = 1.0; } }";
    leads(bound, game, "y: fix }");
    let rest = "fn f() { match a { ^_ => {} } }";
    leads(rest, "docs/keywords.md", "match");
}

#[test]
fn names_in_a_table_lead_to_the_enum() {
    let game = "src/game.rv";
    leads("let T: [i16; Mode] = [Play: 1, ^Over: 2];", game, "Over }");
    leads("let T: [i16; Mode] = [Play | ^Over: 2];", game, "Over }");
    leads(
        "let T: [i16; Mode] = [^Play | Over: 2];",
        game,
        "Play, Over }",
    );
    leads(
        "let T: [color; Mode] = [Play: color(0, 0, 0), ^Over: RED];",
        game,
        "Over }",
    );
    leads("let T: [i16; ^Mode] = [_: 2];", game, "Mode {");
    leads(
        "struct A { all: [i16; Mode] = [^Over: 2, _: 1] }",
        game,
        "Over }",
    );
    let field = "struct A { all: [i16; Mode] } let mut a = A { all: [Play: 1, ^Over: 2] };";
    leads(field, game, "Over }");
    leads("fn f() { for mode in ^Mode { } }", game, "Mode {");
    leads(
        "fn f() { for mode in Mode { g(^mode); } }",
        "src/main.rv",
        "mode in Mode",
    );
    for nothing in [
        "let T: [i16; Mode] = [^Gone: 2];",
        "[^Over: 2",
        "= [^Over: ",
        "] = [^Over: 1];",
    ] {
        assert_eq!(jump_in("src/main.rv", nothing), None, "{nothing}");
    }
}

#[test]
fn local_names_come_first() {
    let main = "src/main.rv";
    leads("fn f() { let game = 1; g(^game); }", main, "game = 1;");
    leads("fn f(boost: fix) { g(^boost); }", main, "boost: fix)");
    // `é` is two bytes and one character.
    leads("fn f() { t(\"é\"); let a = 1; g(^a); }", main, "a = 1;");
}

/// The versions of a file have the same names, each with fields of its own.
#[test]
fn names_of_the_file_come_before_those_of_its_other_versions() {
    let version = "struct Game { lives: i32 = 3 }\nlet mut game = Game {};\n";
    for (code, rest) in [
        ("fn f() { game.^lives = 1; }", "lives: i32"),
        ("fn f() { ^game.lives = 1; }", "game = Game"),
        ("fn f() { ^boost(1.0); }", "boost(a: fix)"),
    ] {
        let (to, found) = jump_in("src/game.md.rv", &format!("{version}{code}")).expect(code);
        let file = if rest.starts_with("boost") {
            "src/game.rv"
        } else {
            "src/game.md.rv"
        };
        assert!(
            to == file && found.starts_with(rest),
            "{code}: {to} {found}"
        );
    }
}

#[test]
fn names_of_the_prelude_lead_to_its_source() {
    let place = |marked, part: &str, rest| leads(marked, &format!("//prelude/{part}"), rest);
    place("fn f() { ^random(3); }", "numbers.rv", "random(n: u16)");
    place("fn f() { front.^put(1, 1, t); }", "playfields.rv", "__put(");
    place("fn f() { canvas.^line(); }", "canvas.rv", "__canvas_line(");
    place("fn f() { ^Pos { }; }", "components.rv", "Pos { x");
    place(
        "system s { for (p: Pos) { p.^y; } }",
        "components.rv",
        "y: fix",
    );
    place("on ^start { }", "pads.rv", "start();");
    // From inside of the prelude.
    let name = "//prelude/playfields.rv";
    let text = library(name)
        .unwrap()
        .replacen("fn __clear(", "fn ^__clear(", 1);
    assert_eq!(jump_in(name, &text).unwrap().0, name);
    assert_eq!(library("//prelude/nothing.rv"), None);
}

#[test]
fn members_without_a_source_lead_to_the_guide() {
    let language = "docs/language.md";
    leads("fn f() { g(STAR.^width); }", language, "assets");
    leads("fn f() { g(WORDS.^width()); }", language, "letters-of");
    leads("fn f() { g(DUSK.^height); }", language, "lines-with");
    leads("fn f() { g(LEVEL.^at(1, 2)); }", language, "assets");
    leads("fn f(t: text) { g(t.^at(1)); }", language, "the-screen");
    leads("fn f() { g(e.^has(Speed)); }", language, "entities");
    leads("fn f() { g(game.score.^abs()); }", language, "values");
    leads("fn f() { g(pad.pressed.^a); }", language, "input");
    leads("fn f() { g(screen.^width); }", language, "the-screen");
}

#[test]
fn sound_files_have_names_of_their_own() {
    let jump = |marked: &str| jump_in("src/b.snd", marked).unwrap();
    let hit = |rest: &str| format!("sound HIT {{ {rest} }}");
    let (file, rest) = jump(&hit("instrument: ^PLUCK"));
    assert_eq!(
        (file.as_str(), &rest[..5]),
        ("src/a.snd", "PLUCK"),
        "{rest}"
    );
    let library = "//prelude/instruments.snd";
    assert_eq!(jump(&hit("notes: \"C4 ki^ck .\"")).0, library);
    assert_eq!(jump(&hit("notes: \"C4 kick^\"")).0, library);
    assert_eq!(jump(&hit("instrument: ^piano")).0, library);
    assert_eq!(jump(&hit("notes: \"C^4\"")).1, "sound");
    assert_eq!(jump(&hit("^volume: 1")).1, "sound");
    assert_eq!(jump("^sound HIT { }").1, "sound");
    let own = "instrument A { fm { ^algorithm: 4 } }";
    assert_eq!(jump(own).1, "your-own-instruments");
}

/// The heading is on the page.
fn check(word: &str, to: Option<Destination>) {
    match to {
        Some(Destination::Guide { page, heading }) => {
            let anchor = Document::parse(page.text).anchor(&heading);
            assert!(anchor.is_some(), "{word}: no {heading} in {}", page.path);
        }
        Some(Destination::Source(_)) => {}
        None => panic!("{word} leads nowhere"),
    }
}

#[test]
fn every_keyword_is_explained() {
    for word in KEYWORDS.iter().chain(&DECLARATIONS) {
        let to = find(Kind::Flat, &[], "src/main.rv", word, 0);
        assert!(matches!(&to, Some(Destination::Guide { page, .. })
            if page.path == "docs/keywords.md"));
        check(word, to);
    }
    let text = "@place fn f(x: i16, y: i16) {}";
    check("@place", find(Kind::Flat, &[], "src/main.rv", text, 1));
    let text = "@saved(0..=9) let mut a: i16 = 3;";
    check("@saved", find(Kind::Flat, &[], "src/main.rv", text, 1));
    for word in SOUND_WORDS {
        check(word, find(Kind::Flat, &[], "src/a.snd", word, 0));
    }
}

#[test]
fn every_word_that_is_offered_leads_somewhere() {
    for word in COMPLETIONS {
        let text = match word.owner {
            "" => word.word.to_owned(),
            owner => format!("{owner}.{}", word.word),
        };
        for kind in word.kind.map_or(Kind::ALL.to_vec(), |kind| vec![kind]) {
            check(&text, find(kind, &[], "src/main.rv", &text, text.len()));
        }
    }
    let members = ["abs", "min", "max", "clamp", "has", "add", "remove"];
    let more = [
        "alive", "despawn", "over", "flip_x", "len", "at", "from", "frames",
    ];
    for word in members.iter().chain(&more) {
        check(
            word,
            find(Kind::Flat, &[], "src/main.rv", &format!("x.{word}"), 2),
        );
    }
}

#[test]
fn nothing_is_found_for_what_has_no_meaning() {
    for marked in ["fn f() { ^nope(); }", "^", "  ^  ", "// ^random", "1 ^+ 2"] {
        assert_eq!(jump_in("src/main.rv", marked), None, "{marked}");
    }
    assert_eq!(jump_in("src/main.rv", "fn f() { t(\"^random\"); }"), None);
    assert_eq!(jump_in("rivet.toml", "sound = ^true"), None);
}

/// The sources in the folder of an example.
fn example(name: &str) -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let files = std::fs::read_dir(root.join(name).join("src")).unwrap();
    let sources = files.map(|file| {
        let path = file.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        (
            format!("src/{name}"),
            std::fs::read_to_string(&path).unwrap(),
        )
    });
    sources.collect()
}

/// The words of a source that lead nowhere.
fn lost<'t>(known: &Known, file: &str, text: &'t str) -> Vec<&'t str> {
    let (tokens, _) = rivet_syntax::lex(0, text);
    let own = Declarations::read([(file, text)]);
    let words = tokens.iter().enumerate();
    let words = words.filter(|(_, t)| matches!(t.kind, TokenKind::Ident | TokenKind::Keyword));
    let lost = words.filter(|&(index, token)| {
        let search = Search {
            known,
            own: &own,
            file,
            text,
            tokens: &tokens,
            index,
        };
        let found = if is_sound_file(file) {
            search.in_sounds(token.span.start)
        } else {
            search.in_code()
        };
        found.is_none()
    });
    lost.map(|(_, token)| token.text).collect()
}

#[test]
fn every_name_in_the_examples_leads_somewhere() {
    for name in [
        "bricks",
        "chess",
        "copper",
        "sampler",
        "emberfall",
        "rally",
        "shapes",
        "tether",
    ] {
        let sources = example(name);
        let known = Known::read(Kind::Flat, &sources);
        for (file, text) in &sources {
            let lost = lost(&known, file, text);
            assert!(lost.is_empty(), "{name}, {file}: {lost:?}");
        }
    }
}
