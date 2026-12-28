//! No two variables of the runtime share a byte of work RAM. Two changes that each take
//! the next free address merge without a conflict, and only this tells.

use std::path::Path;

const RUNTIME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/runtime");
/// Without a size in brackets a variable is a word.
const WORD: u32 = 2;

#[derive(Debug, Clone, PartialEq)]
struct Variable {
    name: String,
    at: u32,
    bytes: u32,
}

/// The variable that a line of `vars.s` declares: `NAME = $ADDRESS ; [bytes] comment`.
fn variable(line: &str) -> Option<Variable> {
    let (code, comment) = line.split_once(';').unwrap_or((line, ""));
    let (name, at) = code.split_once(" = $")?;
    let size = comment.trim_start().strip_prefix('[');
    let bytes = size.and_then(|rest| rest.split_once(']'));
    Some(Variable {
        name: name.to_owned(),
        at: u32::from_str_radix(at.trim(), 16).expect("an address"),
        bytes: bytes.map_or(WORD, |(bytes, _)| bytes.parse().expect("a size")),
    })
}

/// Neighbours by address of which the first one reaches into the second.
fn overlaps(mut variables: Vec<Variable>) -> Vec<(String, String)> {
    variables.sort_by_key(|variable| variable.at);
    let pairs = variables.windows(2);
    let shared = pairs.filter(|pair| pair[0].at + pair[0].bytes > pair[1].at);
    shared
        .map(|pair| (pair[0].name.clone(), pair[1].name.clone()))
        .collect()
}

fn source(file: &Path) -> String {
    std::fs::read_to_string(file).expect("a source of the runtime")
}

fn variables() -> Vec<Variable> {
    let source = source(&Path::new(RUNTIME).join("vars.s"));
    source.lines().filter_map(variable).collect()
}

/// Whether `code` reaches behind the first word of `name`: by an index or an offset.
fn goes_on(code: &str, name: &str) -> bool {
    let is_part = |c: char| c.is_ascii_alphanumeric() || c == '_';
    code.match_indices(name).any(|(at, _)| {
        let rest = &code[at + name.len()..];
        let is_whole = !code[..at].ends_with(is_part) && !rest.starts_with(is_part);
        let offset = rest.strip_prefix('+').map(|offset| {
            let end = offset.find(|c: char| !c.is_ascii_digit());
            offset[..end.unwrap_or(offset.len())].parse::<u32>()
        });
        let is_far = offset.is_some_and(|offset| offset.is_ok_and(|offset| offset >= WORD));
        // `[T1],y` indexes what the variable points to.
        let is_indexed = rest.contains(',') && !rest.starts_with(']');
        is_whole && (is_indexed || is_far)
    })
}

#[test]
fn no_two_variables_share_a_byte() {
    let variables = variables();
    assert!(variables.len() > 60, "only {} found", variables.len());
    assert_eq!(overlaps(variables), []);
}

/// Or the size that the test above goes by would be wrong.
#[test]
fn what_is_more_than_a_word_says_so() {
    let words: Vec<Variable> = variables()
        .into_iter()
        .filter(|v| v.bytes == WORD)
        .collect();
    let mut wrong = Vec::new();
    for file in std::fs::read_dir(RUNTIME).expect("the runtime") {
        let file = file.expect("a file").path();
        // The sound processor has a memory of its own.
        if file.ends_with("driver.s") || file.ends_with("voice.s") {
            continue;
        }
        for line in source(&file).lines() {
            let code = line.split(';').next().unwrap_or_default();
            let found = words.iter().filter(|word| goes_on(code, &word.name));
            wrong.extend(found.map(|word| format!("{}: {}", word.name, line.trim())));
        }
    }
    assert!(wrong.is_empty(), "these need a size in vars.s: {wrong:#?}");
}

#[test]
fn shared_bytes_are_found() {
    let declared = |lines: &[&str]| lines.iter().filter_map(|line| variable(line)).collect();
    let shared = |lines| overlaps(declared(lines));
    let pair = [("A".to_owned(), "B".to_owned())];
    assert_eq!(shared(&["A = $2384 ; one", "B = $2384"]), pair);
    assert_eq!(shared(&["B = $2386", "A = $2384 ; [4] two words"]), pair);
    assert_eq!(shared(&["A = $2384 ; [4] two words", "B = $2388"]), []);
}
