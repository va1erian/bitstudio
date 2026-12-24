//! Every kind of change, to every declaration there is.

use rivet_compiler::settings::{ENVELOPE, FM, Field, MANNER, OPERATOR, SPEED, SWEEP, VOLUME};
use rivet_syntax::ast::{Group, Item as Declared};

use super::*;

/// The language's own instruments and the sources of the examples with sounds.
fn sources() -> Vec<String> {
    let examples = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/");
    let files = [
        "bricks/src/sound.rv",
        "chess/src/sound.rv",
        "copper/src/coast.rv",
        "emberfall/src/sound.rv",
        "shapes/src/show.rv",
    ];
    let read = |file: &str| std::fs::read_to_string(format!("{examples}{file}")).expect(file);
    let mut texts: Vec<String> = files.map(read).to_vec();
    texts.push(rivet_compiler::INSTRUMENTS.to_owned());
    texts
}

fn tokens(text: &str) -> Vec<&str> {
    let tokens = rivet_syntax::lex(0, text).0;
    tokens.iter().map(|t| t.text).collect()
}

/// Everything that is not a token: comments and spacing.
fn gaps(text: &str) -> String {
    let mut gaps = String::new();
    let mut at = 0;
    for token in rivet_syntax::lex(0, text).0 {
        gaps += &text[at..token.span.start as usize];
        at = token.span.end as usize;
    }
    gaps
}

/// Every declaration and block of a text.
fn places(text: &str) -> Vec<(Place, Group)> {
    fn add(place: Place, group: &Group, all: &mut Vec<(Place, Group)>) {
        for (number, inner) in group.groups.iter().enumerate() {
            add(place.block(number), inner, all);
        }
        all.push((place, group.clone()));
    }
    let mut all = Vec::new();
    for item in rivet_syntax::parse(0, text).0.items {
        let (item, group) = match &item {
            Declared::Music(group) | Declared::Sound(group) => {
                (Item::Piece(group.name.text.clone()), group)
            }
            Declared::Instrument(group) => (Item::Instrument(group.name.text.clone()), group),
            _ => continue,
        };
        add(Place::of(item), group, &mut all);
    }
    all
}

fn fields(place: &Place, group: &Group) -> Vec<Field> {
    match (&place.item, group.name.text.as_str()) {
        (Item::Piece(_), _) if group.settings.iter().any(|s| s.key.text == "notes") => {
            [&[VOLUME, SPEED], &MANNER[..]].concat()
        }
        (Item::Piece(_), _) => vec![SPEED],
        (_, "fm") => FM.to_vec(),
        (_, "operator") => OPERATOR.to_vec(),
        (_, "wave") => [&ENVELOPE[..], &SWEEP].concat(),
        _ => MANNER.to_vec(),
    }
}

#[test]
fn a_setting_changes_only_its_own_words() {
    let mut count = 0;
    for text in sources() {
        for (place, group) in places(&text) {
            for field in fields(&place, &group) {
                count += 1;
                let written = group.settings.iter().find(|s| s.key.text == field.name);
                let set = Edit::number(place.clone(), field.name, field.high);
                let changed = edited(&text, std::slice::from_ref(&set)).expect("it is there");
                let value = field.high.to_string();
                if let Some(setting) = written {
                    let span = setting.value.span;
                    let (start, end) = (span.start as usize, span.end as usize);
                    let expected = [&text[..start], &value, &text[end..]].concat();
                    assert_eq!(changed, expected);
                    continue;
                }
                // A new one adds three tokens and a comma, and goes again
                // without a trace.
                assert_eq!(tokens(&changed).len(), tokens(&text).len() + 4);
                let unset = Edit::Unset(place.clone(), field.name.to_owned());
                assert_eq!(edited(&changed, &[unset]).as_deref(), Some(&text[..]));
            }
        }
    }
    assert!(count > 1000, "{count}");
}

#[test]
fn blocks_and_declarations_come_and_go() {
    for text in sources() {
        for (place, group) in places(&text) {
            let Some(_) = place.blocks.last() else {
                let new = "sound NEW { notes: \"C4\" }";
                let add = Edit::Declare(Some(place.item.clone()), new.to_owned());
                let more = edited(&text, &[add]).expect("it is there");
                let delete = Edit::Delete(Item::Piece("NEW".into()));
                assert_eq!(edited(&more, &[delete]).as_deref(), Some(&text[..]));
                let one_less = edited(&text, &[Edit::Delete(place.item.clone())]);
                let one_less = one_less.expect("it is there");
                assert!(
                    !places(&one_less)
                        .iter()
                        .any(|(other, _)| other.item == place.item)
                );
                assert_eq!(gaps(&one_less).matches("//").count(), {
                    let own = &text[group.span.start as usize..group.span.end as usize];
                    gaps(&text).matches("//").count() - gaps(own).matches("//").count()
                });
                continue;
            };
            let mut parent = place.clone();
            parent.blocks.pop();
            let more = edited(&text, &[Edit::Add(parent.clone(), "extra {}".into())]);
            let more = more.expect("it is there");
            let all = places(&more);
            let (_, outer) = all.iter().find(|(p, _)| *p == parent).expect("the parent");
            assert_eq!(outer.groups.last().expect("a block").name.text, "extra");
            let last = parent.block(outer.groups.len() - 1);
            let less = edited(&more, &[Edit::Remove(last)]).expect("it is there");
            assert_eq!(tokens(&less), tokens(&text));
        }
    }
}

#[test]
fn neighbours_change_places_and_back() {
    let text = "music M { /* first */ track { notes: \"C4\" } // é\n track { notes: \"D4\" }, }";
    let swap = Edit::Swap(Place::of(Item::Piece("M".into())).block(0));
    let swapped = edited(text, std::slice::from_ref(&swap)).expect("two tracks");
    assert_eq!(
        swapped,
        "music M { /* first */ track { notes: \"D4\" } // é\n track { notes: \"C4\" }, }"
    );
    assert_eq!(edited(&swapped, &[swap]).as_deref(), Some(text));
    let last = Edit::Swap(Place::of(Item::Piece("M".into())).block(1));
    assert_eq!(edited(text, &[last]), None);
}

#[test]
fn comments_and_line_ends_stay() {
    let text = "// é\r\nsound S {\r\n    volume: 3 /* loud */, // ß\r\n    notes: \"C4\",\r\n}\r\n";
    let place = Place::of(Item::Piece("S".into()));
    let after = |edit| edited(text, &[edit]).expect("it is there");
    let unset = |key: &str| Edit::Unset(place.clone(), key.into());
    assert_eq!(
        after(unset("volume")),
        "// é\r\nsound S {\r\n    /* loud */ // ß\r\n    notes: \"C4\",\r\n}\r\n"
    );
    assert_eq!(
        after(Edit::string(place.clone(), "notes", "C4 D4")),
        text.replace("C4", "C4 D4")
    );
    assert_eq!(
        after(Edit::number(place.clone(), "slide", -4)),
        text.replace("notes", "slide: -4, notes")
    );
}

#[test]
fn the_first_and_the_last_setting_find_their_place() {
    let set = |text: &str, key: &str, value| {
        edited(
            text,
            &[Edit::number(
                Place::of(Item::Instrument("I".into())),
                key,
                value,
            )],
        )
    };
    let is = |text: &str, expected: &str| {
        assert_eq!(set(text, "decay", 1).as_deref(), Some(expected));
    };
    is("instrument I {}", "instrument I { decay: 1 }");
    is("instrument I { }", "instrument I { decay: 1 }");
    is(
        "instrument I { fm { } }",
        "instrument I { decay: 1, fm { } }",
    );
    is(
        "instrument I { slide: 2 fm {} }",
        "instrument I { slide: 2, decay: 1 fm {} }",
    );
    is(
        "instrument I { decay: (A + 2) * 3 }",
        "instrument I { decay: 1 }",
    );
    // The last one counts.
    is(
        "instrument I { decay: 5, decay: 6 }",
        "instrument I { decay: 5, decay: 1 }",
    );
    assert_eq!(set("instrument J {}", "decay", 1), None);
    assert_eq!(set("instrument I { decay: }", "decay", 1), None);
}

#[test]
fn a_declaration_starts_an_empty_file() {
    let new = || Edit::Declare(None, "sound S { notes: \"C4\" }".into());
    let one = edited("", &[new()]).expect("a file");
    assert_eq!(one, "sound S { notes: \"C4\" }\n");
    let after = edited("start { }\n", &[new()]).expect("a file");
    assert_eq!(after, "start { }\n\nsound S { notes: \"C4\" }\n");
    let item = Item::Piece("S".into());
    assert_eq!(declaration(&after, &item).as_deref(), Some(one.trim_end()));
    let renamed = edited(&one, &[Edit::Name(item, "T".into())]);
    assert_eq!(renamed.as_deref(), Some("sound T { notes: \"C4\" }\n"));
}
