//! What is marked `@saved` comes back on every machine, in its range, and never from a game
//! that kept something else.

mod common;

use common::machine;
use rivet_machine::{Machine, Pad};
use rivet_project::{Target, Unsaved};

/// A value of every form that one is kept in, and arrays of them. `set` gives them others,
/// and `are` says whether they have those.
const MARKED: &str = "
    enum Fruit { Fig, Pear, Plum }
    struct Purse {
        @saved(0..=999999) gold: i32 = 30,
        @saved(-3..=1) debt: i16,
        @saved(40000..=60000) key: u16 = 40000,
        @saved(-1.5..=1.5) lean: fix,
        @saved ripe: Fruit,
        unsaved: i16 = 7,
        @saved(0..=300) steps: [i16; 3] = [1, 2, 3],
    }
    let mut purse = Purse {};
    @saved let mut first: bool = false;
    @saved let mut seen: [bool; 11] = [false; 11];
    @saved let mut had: [u8; Fruit] = [0; Fruit];
    @saved let mut all: i32 = 0;
    fn set() {
        purse.gold = 70001; purse.debt = -3; purse.key = 60000; purse.lean = -0.75;
        purse.ripe = Fruit::Plum; purse.unsaved = 9; purse.steps[1] = 300; first = true;
        for i in 0..seen.len() { seen[i] = i % 3 == 0; }
        had[Fruit::Pear] = 255; all = -2147483647 - 1;
    }
    fn reset() {
        purse.gold = 0; purse.debt = 0; purse.key = 50000; purse.lean = 0.0;
        purse.ripe = Fruit::Fig; purse.steps[1] = 0; first = false;
        for i in 0..seen.len() { seen[i] = false; }
        had[Fruit::Pear] = 0; all = 5;
    }
    fn are() -> bool {
        for i in 0..seen.len() { if seen[i] != (i % 3 == 0) { return false; } }
        purse.gold == 70001 && purse.debt == -3 && purse.key == 60000 && purse.lean == -0.75
            && purse.ripe == Fruit::Plum && purse.steps[0] == 1 && purse.steps[1] == 300
            && purse.steps[2] == 3 && first && had[Fruit::Fig] == 0 && had[Fruit::Pear] == 255
            && all == -2147483647 - 1
    }
    fn check(at: i16, fine: bool) { front.text(at, 1, if fine { \"Y\" } else { \"N\" }); }";

fn step(machine: &mut dyn Machine, frames: u32) {
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
    }
}

/// What a program logs in its first frames on the PC, with `@saved` in its memory.
fn told(source: &str, saved: Option<&[u8]>) -> (Vec<i32>, Option<Vec<u8>>) {
    let mut pc = machine(source, &Unsaved::new(), Target::Pc);
    if let Some(bytes) = saved {
        pc.insert_save(bytes);
    }
    step(pc.as_mut(), 2);
    let log = pc.take_log().iter().map(|l| l.parse().unwrap()).collect();
    (log, pc.take_save())
}

/// The memory after a program with `declarations` has kept them in slot 0.
fn kept(declarations: &str) -> Vec<u8> {
    let source = format!("{declarations} on start {{ log(save.keep(0) as i32); }}");
    let (log, saved) = told(&source, None);
    assert_eq!(log, [1]);
    saved.expect("it saved")
}

/// What a program with `declarations` logs with that memory.
fn found(memory: &[u8], declarations: &str, body: &str) -> Vec<i32> {
    let source = format!("{declarations} on start {{ {body} }}");
    told(&source, Some(memory)).0
}

/// Shows white cells for what is true, and requires as many of them on every console.
fn holds_everywhere(source: &str, checks: usize, memory: Option<&[u8]>) {
    let ones = "Y".repeat(checks);
    let wanted = format!("on start {{ front.text(0, 1, \"{ones}\"); }}");
    for target in Target::FLAT {
        let [mut wanted, mut found] =
            [&wanted, source].map(|source| machine(source, &Unsaved::new(), target));
        if let Some(memory) = memory {
            found.insert_save(memory);
        }
        step(wanted.as_mut(), 60);
        step(found.as_mut(), 60);
        let same = found.picture() == wanted.picture();
        assert!(same, "on {}", target.title());
    }
}

#[test]
fn every_form_of_value_comes_back_on_every_machine() {
    let source = format!(
        "{MARKED} on start {{
            check(0, !save.kept(1) && !save.load(1));
            set();
            check(1, save.keep(1) && are());
            reset();
            check(2, !are());
            check(3, save.load(1) && are());
            check(4, purse.unsaved == 9);
            reset();
            check(5, !save.kept(0) && !save.kept(3) && !save.keep(3) && save.kept(1));
            check(6, save.peek(purse.gold) == 70001 && save.peek(purse.debt) == -3);
            check(7, save.peek(purse.key) == 60000 && save.peek(purse.lean) == -0.75);
            check(8, save.peek(purse.ripe) == Fruit::Plum && save.peek(all) < 0);
            let mut fine = save.peek(first);
            for i in 0..seen.len() {{ fine = fine && save.peek(seen[i]) == (i % 3 == 0); }}
            for i in 0..3 {{ fine = fine && save.peek(purse.steps[i]) == [1, 300, 3][i]; }}
            check(9, fine && save.peek(had[Fruit::Pear]) == 255);
            check(10, purse.gold == 0 && !first);
        }}"
    );
    let source = source.replace("[1, 300, 3][i]", "STEPS[i]");
    let source = format!("let STEPS: [i16; 3] = [1, 300, 3]; {source}");
    holds_everywhere(&source, 11, None);
}

/// Where a copy of slot 0 has its checksum, version, length and data: see `prelude/save.rv`.
const SUM: usize = 2;
const VERSION: usize = 4;
const LENGTH: usize = 6;
const DATA: usize = 8;
/// The mark of the layout.
const MARK: usize = 4;

/// So do the marked fields of an array of structs, and of structs in it.
#[test]
fn arrays_of_structs_come_back_on_every_machine() {
    let source = "
        enum Fruit { Fig, Pear }
        struct Place { @saved(-9..=300) x: i16, y: i16 = 4 }
        struct Tree { at: Place, @saved ripe: Fruit, seen: bool }
        let mut trees: [Tree; 3] = [Tree { at: Place { x: 1 } }; 3];
        fn set() { for i in 0..3 { trees[i] = Tree { at: Place { x: 298 + i, y: 9 }, ripe: Fruit::Pear, seen: true }; } }
        fn reset() { for i in 0..3 { trees[i] = Tree { }; } }
        fn are() -> bool {
            for i in 0..3 {
                let t = trees[i];
                if t.at.x != 298 + i || t.ripe != Fruit::Pear || t.at.y != 4 || t.seen { return false; }
            }
            true
        }
        on start {
            set(); let kept = save.keep(0);
            reset(); let mut found = save.kept(0);
            for i in 0..3 { found = found && save.peek(trees[i].at.x) == 298 + i && trees[i].at.x == 0; }
            found = save.load(0) && found;
            front.text(0, 1, if kept && found && are() { \"Y\" } else { \"N\" });
            log((kept && found && are()) as i32);
        }";
    assert_eq!(told(source, None).0, [1]);
    holds_everywhere(source, 1, None);
}

/// Makes every value of slot 0 be read from these bytes, over and over, with a right
/// checksum, as someone could do on purpose.
fn forged(mut memory: Vec<u8>, bytes: &[u8]) -> Vec<u8> {
    let length = usize::from(u16::from_le_bytes([memory[LENGTH], memory[LENGTH + 1]]));
    let data = memory[DATA + MARK..DATA + length].iter_mut();
    data.zip(bytes.iter().cycle())
        .for_each(|(at, to)| *at = *to);
    let add = |sum: u16, byte: &u8| sum.rotate_left(1).wrapping_add((*byte).into());
    let sum = memory[DATA..DATA + length].iter().fold(0, add);
    let sum = memory[VERSION..DATA].iter().fold(sum, add);
    memory[SUM..SUM + 2].copy_from_slice(&sum.to_le_bytes());
    memory
}

#[test]
fn what_is_out_of_range_is_brought_into_it_on_every_machine() {
    let within = "purse.gold >= 0 && purse.gold <= 999999 && purse.debt >= -3 && purse.debt <= 1
        && purse.key >= 40000 && purse.key <= 60000 && purse.lean >= -1.5 && purse.lean <= 1.5
        && purse.ripe as u8 <= 2 && purse.steps[0] >= 0 && purse.steps[0] <= 300
        && purse.steps[2] >= 0 && purse.steps[2] <= 300";
    let peeked = within.replace("purse.gold", "save.peek(purse.gold)");
    let peeked = peeked.replace("purse.debt", "save.peek(purse.debt)");
    let source = format!(
        "{MARKED} on start {{ check(0, save.kept(0)); check(1, {peeked}); check(2, save.load(0)); check(3, {within}); }}"
    );
    let memory = kept(MARKED);
    for bytes in [
        &[0][..],
        &[255],
        &[255, 127],
        &[127, 255],
        &[0, 128],
        &[128, 0],
    ] {
        holds_everywhere(&source, 4, Some(&forged(memory.clone(), bytes)));
    }
}

/// A value that the game itself has out of its range is saved in it, too.
#[test]
fn what_is_kept_is_in_range() {
    let source = "@saved(2..=3) let mut size: i16 = 0; @saved(1..=2000) let mut far: i16 = 0;
        on start { save.keep(0); log(size as i32); far = 9999; save.keep(0); save.load(0);
            log(size as i32); log(far as i32); }";
    assert_eq!(told(source, None).0, [2, 2, 2000]);
}

const TWO: &str = "enum Fruit { Fig, Pear }
    @saved(0..=99) let mut a: i16 = 1; @saved let mut b: Fruit = Fruit::Pear;
    @saved let mut c: [bool; Fruit] = [true; Fruit];";
const TELL: &str =
    "log(save.kept(0) as i32); log(save.load(0) as i32); log(a as i32); log(b as i32);";

/// Nobody has to think of a new version: each of these is one.
#[test]
fn a_changed_layout_does_not_read_older_games() {
    let memory = kept(TWO);
    assert_eq!(found(&memory, TWO, TELL), [1, 1, 1, 1]);
    for (from, to) in [
        // Something more, something less, and another name.
        ("@saved(0..=99)", "@saved let mut d: u8 = 0; @saved(0..=99)"),
        ("@saved let mut c", "let mut c"),
        ("let mut c", "let mut e"),
        // Another start, size, type and length.
        ("0..=99", "1..=99"),
        ("0..=99", "0..=999"),
        ("a: i16", "a: u8"),
        ("[bool; Fruit]", "[bool; 2]"),
        ("[bool; Fruit]", "[u8; Fruit]"),
        // Names that mean others, for a value and for the index of an array.
        ("Fig, Pear", "Pear, Fig"),
        ("Fig, Pear", "Fig, Pear, Plum"),
        ("0..=99", "0..=99, since 2"),
    ] {
        let changed = TWO
            .replacen(from, to, 1)
            .replace("[true; Fruit]", "[_: 1 > 0]");
        let changed = match to {
            "[bool; 2]" => changed.replace("[_: 1 > 0]", "[true; 2]"),
            "[u8; Fruit]" => changed.replace("[_: 1 > 0]", "[1; Fruit]"),
            _ => changed,
        };
        let told = found(&memory, &changed, TELL);
        assert_eq!(told[..2], [0, 0], "{to}");
    }
    // Moving a declaration, other values at the start and a wider range change nothing.
    let same = "@saved let mut c: [bool; Fruit] = [false; Fruit]; enum Fruit { Fig, Pear }
        @saved let mut b: Fruit = Fruit::Fig; let mut z: i16 = 0; @saved(0..=200) let mut a: i16 = 5;";
    assert_eq!(found(&memory, same, TELL), [1, 1, 1, 1]);
}

/// What came later is at the end, whatever its name, and an older game leaves it as it is.
#[test]
fn a_game_goes_on_with_what_was_kept_before_something_was_added() {
    let later =
        "@saved(0..=10, since 2) let mut aa: i16 = 8; @saved(since 2) let mut ab: bool = true;";
    let last = "@saved(since 7) let mut ac: u8 = 5;";
    let first = kept(TWO);
    let tell = format!(
        "{TELL} log(aa as i32); log(ab as i32); log(save.peek(aa) as i32); log(save.peek(ab) as i32);"
    );
    let second = format!("{TWO} {later}");
    assert_eq!(found(&first, &second, &tell), [1, 1, 1, 1, 8, 1, 8, 1]);
    let third = format!("{second} {last}");
    assert_eq!(found(&first, &third, &tell), [1, 1, 1, 1, 8, 1, 8, 1]);
    let middle = kept(&second.replace("aa: i16 = 8", "aa: i16 = 3"));
    assert_eq!(found(&middle, &third, &tell), [1, 1, 1, 1, 3, 1, 3, 1]);
    // An older game does not read what a newer one kept.
    assert_eq!(found(&kept(&third), &second, &tell)[..2], [0, 0]);
}

/// Without a game that was found, `save.peek` gives what the value is now.
#[test]
fn nothing_is_peeked_from_nowhere() {
    let body = "log(save.peek(a) as i32); a = 7; save.keep(0); a = 9; log(save.peek(a) as i32);
        log(save.kept(0) as i32); log(save.peek(a) as i32); log(save.kept(1) as i32); log(save.peek(a) as i32);";
    let (log, _) = told(&format!("{TWO} on start {{ {body} }}"), None);
    assert_eq!(log, [1, 9, 1, 7, 0, 9]);
}

/// Peeking at what an older game does not have ends nothing: it is not read from beyond that
/// game, however often it is asked for, and the values before it are still found.
#[test]
fn a_value_that_a_game_lacks_is_never_read_from_behind_it() {
    let later = "@saved(since 2) let mut z: [u8; 4] = [5; 4];";
    let both = format!("{TWO} {later}");
    // The same place held a longer game before, of which the end is still there.
    let source = format!("{both} on start {{ z[1] = 99; z[3] = 99; save.keep(0); save.keep(0); }}");
    let longer = told(&source, None).1.expect("it saved");
    let source = format!("{TWO} on start {{ save.keep(0); }}");
    let memory = told(&source, Some(&longer)).1.expect("it saved");
    let body = "log(save.kept(0) as i32); a = 50;
        log(save.peek(z[1]) as i32); log(save.peek(z[3]) as i32); log(save.peek(z[1]) as i32);
        log(save.peek(a) as i32); save.begin(1, 3); save.byte(7); save.end(); log(save.peek(a) as i32);";
    assert_eq!(found(&memory, &both, body), [1, 5, 5, 5, 1, 50]);
}

/// A slot takes 1348 bytes and the mark.
#[test]
fn a_full_slot_comes_back() {
    let source = "@saved let mut a: [u8; 1347] = [0; 1347]; @saved let mut b: [bool; 8] = [false; 8];
        on start {
            for i in 0..1347 { a[i] = i as u8; }
            b[7] = true;
            log(save.keep(2) as i32);
            for i in 0..1347 { a[i] = 0; }
            b[7] = false;
            log(save.load(2) as i32);
            let mut wrong = 0;
            for i in 0..1347 { if a[i] != i as u8 { wrong += 1; } }
            log(wrong as i32); log(b[7] as i32); log(save.peek(a[1346]) as i32); log(save.peek(b[7]) as i32);
        }";
    let mut pc = machine(source, &Unsaved::new(), Target::Pc);
    step(pc.as_mut(), 30);
    assert_eq!(pc.take_log(), ["1", "1", "0", "1", "66", "1"]);
}
