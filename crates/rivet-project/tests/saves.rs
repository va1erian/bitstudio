//! Saved games: the same on every machine, and never a wrong one.

mod common;

use common::{game, machine};
use rivet_machine::{Machine, Pad};
use rivet_pc::{Image, PcMachine};
use rivet_project::{Target, Unsaved};

/// Everything a slot can hold, at the ends of its types. `kept` logs whether a slot
/// was written; `tell` logs what is in it, or -1.
const RECORD: &str = "
    let mut yes: bool = false; let mut byte: u8 = 0;
    let mut low: i16 = 0; let mut high: i16 = 0;
    let mut least: i32 = 0; let mut most: i32 = 0; let mut mark: i16 = 0;
    fn record() {
        yes = save.flag(yes); byte = save.byte(byte);
        low = save.word(low); high = save.word(high);
        least = save.long(least); most = save.long(most); mark = save.word(mark);
    }
    fn keep(slot: u8, what: i16) -> bool {
        yes = true; byte = 255; low = -32768; high = 32767;
        least = -2147483647 - 1; most = 2147483647; mark = what;
        save.begin(slot, 7);
        record();
        save.end()
    }
    fn recall(slot: u8) -> i16 {
        yes = false; byte = 0; low = 0; high = 0; least = 0; most = 0; mark = -1;
        if !save.open(slot, 7) { return -1; }
        record();
        mark
    }
    fn whole() -> bool {
        yes && byte == 255 && low == -32768 && high == 32767
            && least == -2147483647 - 1 && most == 2147483647
    }";

fn step(machine: &mut dyn Machine, frames: u32) {
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
    }
}

/// What a program logs in its first frames on the PC, with `saved` in its memory.
fn told(source: &str, saved: Option<&[u8]>) -> (Vec<i32>, Option<Vec<u8>>) {
    let mut pc = machine(source, &Unsaved::new(), Target::Pc);
    if let Some(bytes) = saved {
        pc.insert_save(bytes);
    }
    step(pc.as_mut(), 2);
    let log = pc.take_log().iter().map(|l| l.parse().unwrap()).collect();
    (log, pc.take_save())
}

/// The memory after saving 11 and then 22 in slot 1, and 5 in slot 2.
fn two_saves() -> Vec<u8> {
    let source =
        format!("{RECORD} on start {{ keep(1, 11); keep(2, 5); log(keep(1, 22) as i32); }}");
    let (log, saved) = told(&source, None);
    assert_eq!(log, [1]);
    saved.expect("it saved")
}

fn tells() -> String {
    format!(
        "{RECORD} on start {{ for slot in 0..save.slots {{
            log(recall(slot) as i32); log(whole() as i32);
        }} }}"
    )
}

/// The first program saves in one run and shows what it finds in the next. White cells
/// say what is true, and all of them have to be.
#[test]
fn a_reset_and_a_new_console_leave_the_saves_on_every_machine() {
    let source = format!(
        "{RECORD}
        on start {{
            let before = save.found(1, 7);
            if !before {{
                keep(1, 1234);
                keep(1, 4321);
                front.text(0, 0, \"saved\");
            }} else {{
                check(0, recall(1) == 4321 && whole());
                check(1, !save.found(1, 6));
                check(2, !save.found(0, 7) && recall(0) == -1);
                check(3, !save.found(2, 7));
                check(4, !save.found(3, 7) && !keep(3, 1));
                check(5, keep(2, 99) && recall(2) == 99 && recall(1) == 4321);
            }}
        }}
        fn check(at: i16, fine: bool) {{ front.text(at, 1, if fine {{ \"Y\" }} else {{ \"N\" }}); }}"
    );
    let shown = |ones: &str| {
        let source = format!("on start {{ front.text(0, 1, \"{ones}\"); }}");
        Target::FLAT.map(|target| {
            let mut machine = machine(&source, &Unsaved::new(), target);
            step(machine.as_mut(), 60);
            machine.picture().to_vec()
        })
    };
    let wanted = shown("YYYYYY");
    for (target, wanted) in Target::FLAT.into_iter().zip(wanted) {
        let mut first = machine(&source, &Unsaved::new(), target);
        assert_eq!(first.take_save(), None);
        // A reset may come before the console has handed over anything.
        step(first.as_mut(), if target == Target::Pc { 2 } else { 55 });
        first.reset();
        let saved = first.take_save().expect("it saved");
        step(first.as_mut(), 60);
        // It saved again in the third slot; from then on there is nothing new.
        first.take_save();
        step(first.as_mut(), 60);
        assert_eq!(first.take_save(), None, "idle on {}", target.title());
        assert!(
            first.picture() == wanted,
            "after a reset on {}",
            target.title()
        );

        let mut second = machine(&source, &Unsaved::new(), target);
        second.insert_save(&saved);
        step(second.as_mut(), 60);
        assert!(second.picture() == wanted, "in a new {}", target.title());
    }
}

/// The three machines keep the same bytes.
#[test]
fn a_save_moves_from_machine_to_machine() {
    let source = format!("{RECORD} on start {{ for slot in 0..save.slots {{ keep(slot, 77); }} }}");
    let saves = Target::FLAT.map(|target| {
        let mut machine = machine(&source, &Unsaved::new(), target);
        step(machine.as_mut(), 60);
        machine.reset();
        machine.take_save().expect("it saved")
    });
    for saved in saves {
        assert_eq!(told(&tells(), Some(&saved)).0, [77, 1, 77, 1, 77, 1]);
    }
}

#[test]
fn a_changed_byte_gives_the_older_copy_and_leaves_the_other_slots() {
    let good = two_saves();
    let mut pc = machine(&tells(), &Unsaved::new(), Target::Pc);
    let used: Vec<usize> = (0..good.len()).filter(|&at| good[at] != 0).collect();
    let mut older = 0;
    for at in used {
        let mut bad = good.clone();
        bad[at] ^= 0x10;
        pc.insert_save(&bad);
        step(pc.as_mut(), 2);
        let log = pc.take_log();
        assert_eq!(log[..2], ["-1", "0"], "byte {at}");
        let whole = |part: &[String]| part[1] == "1";
        match log[2].as_str() {
            "22" => assert!(whole(&log[2..])),
            "11" => {
                assert!(whole(&log[2..]));
                older += 1;
            }
            other => panic!("byte {at} gives {other}"),
        }
        assert!(
            log[4] == "5" && whole(&log[4..]) || log[4] == "-1",
            "byte {at}"
        );
    }
    assert!(older > 15, "only {older} bytes of the newest copy matter");
}

#[test]
fn new_or_foreign_memory_has_no_saves() {
    let nothing = [-1, 0, -1, 0, -1, 0];
    for bytes in [
        vec![0; 8192],
        vec![0xFF; 8192],
        vec![0x52; 8192],
        vec![1; 9],
        vec![],
    ] {
        assert_eq!(told(&tells(), Some(&bytes)).0, nothing);
    }
}

/// A file can have any size. The game starts, finds nothing, and can save.
#[test]
fn memory_of_another_size_is_new_memory_on_every_machine() {
    let source = format!(
        "{RECORD} on start {{
            let empty = !save.found(0, 7) && !save.found(1, 7) && !save.found(2, 7);
            if empty && keep(0, 5) && recall(0) == 5 {{ front.text(0, 0, \"FINE\"); }}
        }}"
    );
    for target in Target::FLAT {
        let mut wanted = machine(
            "on start { front.text(0, 0, \"FINE\"); }",
            &Unsaved::new(),
            target,
        );
        step(wanted.as_mut(), 60);
        // Longer ones hold a good save, which must not be taken in part.
        let mut long = two_saves();
        long.resize(16384, 0);
        for bytes in [vec![], vec![1; 9], long] {
            let mut machine = machine(&source, &Unsaved::new(), target);
            machine.insert_save(&bytes);
            step(machine.as_mut(), 60);
            let fine = machine.picture() == wanted.picture();
            assert!(fine, "{} bytes on {}", bytes.len(), target.title());
        }
    }
}

/// Cuts the power after each instruction of a save.
#[test]
fn a_save_that_is_cut_off_leaves_the_one_before() {
    let before = two_saves();
    let source = format!("{RECORD} on start {{ keep(1, 33); }}");
    let saving = game(&source, &Unsaved::new(), Target::Pc);
    let mut saving = PcMachine::new(Image::from_bytes(&saving.bytes).expect("it loads"));
    let mut telling = machine(&tells(), &Unsaved::new(), Target::Pc);
    let (mut old, mut new) = (0, 0);
    for budget in 1.. {
        saving.insert_save(&before);
        saving.set_budget(budget);
        let done = saving.step([Pad(0); 2]).is_ok();
        let Some(after) = saving.take_save() else {
            continue;
        };
        telling.insert_save(&after);
        step(telling.as_mut(), 2);
        let log = telling.take_log();
        assert_eq!(log[3], "1", "after {budget} instructions");
        assert_eq!(log[4..], ["5", "1"], "after {budget} instructions");
        match log[2].as_str() {
            "22" if new == 0 => old += 1,
            "33" => new += 1,
            other => panic!("{other} after {budget} instructions"),
        }
        if done {
            break;
        }
    }
    assert!(old > 100 && new > 0, "{old} old, {new} new");
}

#[test]
fn the_count_of_saves_goes_round() {
    let source = format!(
        "{RECORD} on start {{
            for i in 0..600 {{ keep(0, i); if recall(0) != i {{ log(i as i32); }} }}
            log(-5);
        }}"
    );
    assert_eq!(told(&source, None).0, [-5]);
}

#[test]
fn too_much_is_refused_and_the_older_save_stays() {
    let source = format!(
        "{RECORD}
        fn fill(bytes: i16) -> bool {{
            save.begin(0, 7);
            for i in 0..bytes {{ save.byte(i as u8); }}
            save.end()
        }}
        on start {{
            log(keep(0, 8) as i32);
            log(fill(1353) as i32);
            log(recall(0) as i32);
            log(fill(1352) as i32);
            log(save.open(0, 7) as i32);
            let mut wrong = 0;
            for i in 0..1352 {{ if save.byte(0) != i as u8 {{ wrong += 1; }} }}
            log(wrong as i32);
            // Nothing is left: values stay as they are.
            log(save.long(-9));
            log(save.byte(3) as i32);
            // Nor is there anything to write to, or to end.
            log(save.end() as i32);
            log(save.word(4) as i32);
        }}"
    );
    assert_eq!(told(&source, None).0, [1, 0, 8, 1, 1, 0, -9, 3, 0, 4]);
}

/// A value that lies across the end of the data is not read in part.
#[test]
fn half_a_value_is_none() {
    let source = "on start {
        save.begin(0, 1); save.byte(9); save.end();
        save.open(0, 1);
        log(save.word(-2) as i32); log(save.byte(5) as i32);
    }";
    assert_eq!(told(source, None).0, [-2, 5]);
}

/// Only a game that saves asks for the memory.
#[test]
fn the_header_says_whether_there_is_save_memory() {
    let saving = "on start { log(save.found(0, 1) as i32); }";
    for (source, saves) in [(saving, true), ("on start { log(1); }", false)] {
        let md = game(source, &Unsaved::new(), Target::MegaDrive).bytes;
        let field = &md[0x1B0..0x1BC];
        let wanted: &[u8] = if saves {
            b"RA\xF8\x20\x00\x20\x00\x01\x00\x20\x3F\xFF"
        } else {
            b"            "
        };
        assert_eq!(field, wanted);
        let snes = game(source, &Unsaved::new(), Target::Snes).bytes;
        let wanted = if saves { [2, 3] } else { [0, 0] };
        assert_eq!([snes[0xFFD6], snes[0xFFD8]], wanted);
    }
}
