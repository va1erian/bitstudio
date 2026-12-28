//! No two variables of the runtime share a byte of work RAM. Two changes that each take
//! the next free address merge without a conflict, and only this tells.

const RUNTIME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/runtime");
/// Without a size in brackets a variable is a word.
const WORD: u32 = 2;
/// The variables of the program begin behind so many (`src/codegen/layout.rs`).
const RUNTIME_BYTES: u32 = 0x500;
/// Moved as one with the word behind it.
const MOVED_WITH_NEXT: &str = "rt_canvas_layer";

#[derive(Debug, Clone)]
struct Variable {
    name: String,
    at: u32,
    bytes: u32,
    /// Whether the size is written there.
    is_sized: bool,
}

/// The name and the value that `code` equates, in every spelling that the assembler takes
/// (`src/asm/source.rs`).
fn equate(code: &str) -> Option<(&str, String)> {
    let mut words = code.split_whitespace();
    let (name, equ) = (words.next()?, words.next()?);
    let is_equate = equ.eq_ignore_ascii_case("equ") || equ == "=";
    is_equate.then(|| (name, words.collect()))
}

/// The variable that a line declares: `name equ rt_base+$offset ; [bytes] comment`. One
/// that is placed in another way would be missed, so it is an error.
fn variable(line: &str) -> Option<Variable> {
    let (code, comment) = line.split_once(';').unwrap_or((line, ""));
    let (name, value) = equate(code)?;
    let is_variable = name.starts_with("rt_") || value.contains("rt_");
    if !is_variable || name == "rt_base" {
        return None;
    }
    let at = value.strip_prefix("rt_base+$");
    let at = at.unwrap_or_else(|| panic!("not placed as `rt_base+$...`: {line}"));
    let size = comment.trim_start().strip_prefix('[');
    let bytes = size.and_then(|rest| rest.split_once(']'));
    Some(Variable {
        name: name.to_owned(),
        at: u32::from_str_radix(at, 16).expect("an offset"),
        bytes: bytes.map_or(WORD, |(bytes, _)| bytes.parse().expect("a size")),
        is_sized: bytes.is_some(),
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

/// The lines of all sources of the runtime.
fn lines() -> Vec<String> {
    let files = std::fs::read_dir(RUNTIME).expect("the runtime");
    let sources = files.map(|file| {
        std::fs::read_to_string(file.expect("a file").path()).expect("a source of the runtime")
    });
    sources
        .flat_map(|source| source.lines().map(str::to_owned).collect::<Vec<_>>())
        .collect()
}

/// Up to which of its bytes `code` uses the variable `name`, as in `move.l (name+2).w,d0`.
fn used(code: &str, name: &str) -> Option<u32> {
    let instruction = code.split_whitespace().find(|word| !word.ends_with(':'))?;
    let width = match instruction.rsplit_once('.') {
        Some((_, "b")) => 1,
        Some((_, "l")) => 4,
        // Of memory, these take a byte (M68000 Family Programmer's Reference Manual).
        _ if ["btst", "bset", "bclr", "bchg"].contains(&instruction) => 1,
        _ => WORD,
    };
    let places = code.split('(').skip(1);
    let ends = places.filter_map(|place| {
        let (place, _) = place.split_once(')')?;
        let (variable, offset) = place.split_once('+').unwrap_or((place, "0"));
        (variable == name).then(|| offset.parse::<u32>().expect("an offset") + width)
    });
    ends.max()
}

#[test]
fn no_two_variables_share_a_byte() {
    let variables: Vec<Variable> = lines().iter().filter_map(|line| variable(line)).collect();
    assert!(variables.len() > 50, "only {} found", variables.len());
    let end = variables.iter().map(|v| v.at + v.bytes).max();
    assert!(end <= Some(RUNTIME_BYTES), "they end at {end:x?}");
    assert_eq!(overlaps(variables), []);
}

/// Or the size that the test above goes by would be wrong. What is used by its address
/// has to say its size, as nothing else tells.
#[test]
fn no_variable_is_used_beyond_its_size() {
    let lines = lines();
    let mut wrong = Vec::new();
    for variable in lines.iter().filter_map(|line| variable(line)) {
        if variable.name == MOVED_WITH_NEXT {
            continue;
        }
        let is_beyond = |line: &&String| {
            let code = line.split(';').next().unwrap_or_default();
            let is_lost = !variable.is_sized && code.contains("lea ");
            used(code, &variable.name).is_some_and(|end| is_lost || end > variable.bytes)
        };
        let found = lines.iter().filter(is_beyond);
        wrong.extend(found.map(|line| format!("{}: {}", variable.name, line.trim())));
    }
    assert!(
        wrong.is_empty(),
        "these need a size, or a larger one: {wrong:#?}"
    );
}

#[test]
fn shared_bytes_are_found() {
    let shared = |a, b| overlaps([a, b].into_iter().filter_map(variable).collect());
    let pair = [("a".to_owned(), "b".to_owned())];
    let long = "a   equ rt_base+$452 ; [4] two words";
    assert_eq!(shared("a equ rt_base+$452", "b equ rt_base+$452"), pair);
    assert_eq!(shared("b equ rt_base+$454", long), pair);
    assert_eq!(shared(long, "b equ rt_base+$456"), []);
    assert_eq!(shared("a = rt_base+$452", "b\tEQU  rt_base + $452"), pair);
}

#[test]
#[should_panic(expected = "not placed as")]
fn a_variable_placed_by_another_is_refused() {
    variable("rt_a equ rt_turn+2");
}

#[test]
fn uses_are_measured() {
    assert_eq!(used("    move.l (a+2).w,d0", "a"), Some(6));
    assert_eq!(used(".x: move.b d0,(a).w", "a"), Some(1));
    assert_eq!(used("    bset #7,(a+1).w", "a"), Some(2));
    assert_eq!(used("    move.w (ab).w,d0", "a"), None);
}
