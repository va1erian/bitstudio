//! Whoever comes in a place of `examples/hard_landing` has their picture in the stage of that place.
//! The compiler cannot say so: a picture that is not there is only not seen.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

const GAME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/hard_landing");

fn read(path: &str) -> String {
    fs::read_to_string(format!("{GAME}/{path}")).expect("a file of the game")
}

/// What stands between two marks, for each place where the first is.
fn between<'a>(text: &'a str, start: &str, end: &str) -> Vec<&'a str> {
    let parts = text.split(start).skip(1);
    parts
        .filter_map(|part| Some(part.split_once(end)?.0))
        .collect()
}

/// What stands between two marks that have to be there.
fn only<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    between(text, start, end).first().expect(start)
}

/// The entries of a table with a value for each place.
fn table(text: &str, name: &str) -> BTreeMap<String, String> {
    let body = only(text, &format!("let {name}: "), "];");
    let body = body.split_once("= [").expect("a table").1;
    let mut entries = BTreeMap::new();
    for entry in body.split(',') {
        if let Some((places, value)) = entry.split_once(':') {
            for place in places.split('|') {
                entries.insert(place.trim().to_string(), value.trim().to_string());
            }
        }
    }
    entries
}

/// The picture of each kind of enemy that a map can name, from the line above its function.
fn pictures() -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for file in ["soldiers", "machines", "brood", "traps"] {
        let text = read(&format!("src/{file}.rv"));
        for entry in text.split("@place(near, ").skip(1) {
            let kind = only(entry, "fn ", "(");
            let picture = entry.split(',').next().expect("its picture");
            found.insert(kind.to_string(), picture.to_string());
        }
    }
    // The editor shows what is in it, and not the pod.
    found.insert("pod".to_string(), "POD".to_string());
    found
}

/// The kinds that an ambush sends.
fn sent(waves: &str, ambush: &str) -> Vec<String> {
    let body = only(waves, &format!("fn {ambush}()"), "\n}");
    let kinds = between(body, "Kind::", ",");
    kinds.into_iter().map(str::to_lowercase).collect()
}

#[test]
fn whoever_comes_is_seen() {
    let (assets, places) = (read("src/assets.rv"), read("src/places.rv"));
    let waves = read("src/waves.rv");
    let (lands, stages) = (table(&places, "LANDS"), table(&places, "STAGES"));
    let pictures = pictures();
    assert_eq!(lands.len(), 20);
    let mut missing = BTreeSet::new();
    let mut seen = 0;
    for (place, land) in &lands {
        let map = only(&assets, &format!("let {land} = map(\""), "\"");
        let stage = only(&assets, &format!("let {} = stage(", stages[place]), ")");
        let loaded: Vec<_> = stage.split(", ").collect();
        for line in read(map).lines() {
            let Some(thing) = line.strip_prefix("thing ") else {
                continue;
            };
            let kinds = match thing.split_once("who=") {
                Some((_, ambush)) => sent(&waves, ambush.trim()),
                None => thing.split(' ').take(1).map(str::to_string).collect(),
            };
            for picture in kinds.iter().filter_map(|kind| pictures.get(kind)) {
                seen += 1;
                if !loaded.contains(&picture.as_str()) {
                    missing.insert(format!("{picture} in {place}"));
                }
            }
        }
    }
    assert!(seen > 200, "only {seen} were found");
    assert!(missing.is_empty(), "{missing:?}");
}
