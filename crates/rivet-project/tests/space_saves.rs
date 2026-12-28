//! Saved games of 3D projects: in a file on a PC, and on the memory card of a PlayStation,
//! which has files of other games too.

mod common;

use common::machine;
use rivet_machine::{Machine, Pad};
use rivet_project::{MANIFEST, Target, Unsaved};

const SECTOR: usize = 128;
const BLOCK: usize = 64 * SECTOR;

/// What a slot holds: a number, and as many others as fit, which follow from it.
const RECORD: &str = "
    let VERSION: u8 = 7;
    let mut mark: i16 = 0;
    let mut wrong: i16 = 0;
    fn record(words: i16) {
        mark = save.word(mark);
        for i in 0..words { if save.word(mark + i) != mark + i { wrong += 1; } }
    }
    fn keep(slot: u8, what: i16, words: i16) -> bool {
        mark = what;
        save.begin(slot, VERSION);
        record(words);
        save.end()
    }
    fn recall(slot: u8, words: i16) -> i16 {
        wrong = 0;
        if !save.open(slot, VERSION) { return -1; }
        record(words);
        if wrong == 0 { mark } else { -2 }
    }
    fn tell(slot: u8) { log(recall(slot, 635) as i32); }
    fn say(fine: bool) { log(fine as i32); }";

fn game(code: &str, target: Target) -> Box<dyn Machine> {
    let manifest = "title = \"Lamp & Cellar\"\nkind = \"3d\"\n";
    let files = Unsaved::from([(MANIFEST.into(), manifest.into())]);
    machine(&format!("{RECORD}\n{code}"), &files, target)
}

fn step(machine: &mut dyn Machine, frames: u32) {
    for _ in 0..frames {
        machine.step([Pad(0); 2]).expect("it runs");
    }
}

/// Runs until the program has logged so many numbers.
fn numbers(machine: &mut dyn Machine, count: usize) -> Vec<i32> {
    let mut found = Vec::new();
    for _ in 0..240 {
        step(machine, 1);
        found.extend(machine.take_log().iter().map(|l| l.parse::<i32>().unwrap()));
        if found.len() >= count {
            return found;
        }
    }
    panic!("only {found:?}");
}

/// What a PlayStation logs with this card, and the card afterwards if it has changed.
fn with_card(code: &str, card: &[u8], count: usize) -> (Vec<i32>, Option<Vec<u8>>) {
    let mut console = game(code, Target::Ps1);
    console.insert_save(card);
    let found = numbers(console.as_mut(), count);
    step(console.as_mut(), 1);
    (found, console.take_save())
}

/// A card with 11 and then 22 in slot 1 and 5 in slot 2, whole slots each.
fn saved_card() -> Vec<u8> {
    let code = "on start { say(keep(1, 11, 635)); say(keep(2, 5, 635)); say(keep(1, 22, 635)); }";
    let mut console = game(code, Target::Ps1);
    assert_eq!(numbers(console.as_mut(), 3), [1, 1, 1]);
    step(console.as_mut(), 1);
    console.take_save().expect("it saved")
}

/// The directory's entry of a block, which has to add up.
fn entry(card: &[u8], block: usize) -> &[u8] {
    let entry = &card[block * SECTOR..(block + 1) * SECTOR];
    assert_eq!(
        entry.iter().fold(0, |sum, b| sum ^ b),
        0,
        "the entry {block}"
    );
    entry
}

/// `card` with another state of a block.
fn with_state(card: &[u8], block: usize, state: u8) -> Vec<u8> {
    let mut card = card.to_vec();
    let entry = &mut card[block * SECTOR..(block + 1) * SECTOR];
    let old = std::mem::replace(&mut entry[0], state);
    entry[SECTOR - 1] ^= old ^ state;
    card
}

/// A card as new as it can be: a game that saves makes one.
fn new_card() -> Vec<u8> {
    let mut card = with_state(&saved_card(), 1, 0xA0);
    card[BLOCK..].fill(0);
    card[SECTOR + 4..SECTOR + 8].fill(0);
    card[SECTOR + 10..2 * SECTOR - 1].fill(0);
    let entry = &mut card[SECTOR..2 * SECTOR];
    entry[SECTOR - 1] = 0xA0;
    card
}

/// The first program saves in one run, and tells in the next what it finds.
#[test]
fn a_reset_and_a_new_machine_leave_the_saves() {
    let code = "on start {
        if !save.found(1, 7) {
            say(keep(1, 1234, 635)); say(keep(1, 4321, 635));
        } else {
            say(recall(1, 635) == 4321);
            say(!save.found(1, 6));
            say(!save.found(0, 7) && recall(0, 1) == -1);
            say(!save.found(2, 7));
            say(!save.found(3, 7) && !keep(3, 1, 1));
            say(keep(2, 99, 1) && recall(2, 1) == 99 && recall(1, 635) == 4321);
        }
    }";
    for target in Target::SPACE {
        let mut first = game(code, target);
        assert_eq!(first.take_save(), None);
        assert_eq!(numbers(first.as_mut(), 2), [1, 1], "{target:?}");
        first.reset();
        let saved = first.take_save().expect("it saved");
        assert_eq!(numbers(first.as_mut(), 6), [1; 6], "{target:?}");
        step(first.as_mut(), 1);
        first.take_save();
        step(first.as_mut(), 60);
        assert_eq!(first.take_save(), None, "idle on {target:?}");
        let mut second = game(code, target);
        second.insert_save(&saved);
        assert_eq!(numbers(second.as_mut(), 6), [1; 6], "{target:?}");
    }
}

/// 1272 bytes on both machines, and not one more.
#[test]
fn a_slot_has_the_same_room_everywhere() {
    let code = "fn fill(bytes: i16) -> bool {
            save.begin(0, VERSION);
            for i in 0..bytes { save.byte(i as u8); }
            save.end()
        }
        on start {
            say(keep(0, 8, 1)); say(fill(1273)); say(recall(0, 1) == 8);
            say(fill(1272)); say(save.open(0, VERSION));
            let mut wrong = 0;
            for i in 0..1272 { if save.byte(0) != i as u8 { wrong += 1; } }
            say(wrong == 0); log(save.long(-9)); say(save.end());
        }";
    for target in Target::SPACE {
        let found = numbers(game(code, target).as_mut(), 8);
        assert_eq!(found, [1, 0, 1, 1, 1, 1, -9, 0], "{target:?}");
    }
}

/// What the console's own menu needs of the file.
#[test]
fn a_card_has_one_file_with_a_title_and_an_icon() {
    let card = saved_card();
    let file = entry(&card, 1);
    assert_eq!(
        file[..10],
        [0x51, 0, 0, 0, 0, 0x20, 0, 0, 0xFF, 0xFF],
        "one block of 8 KiB"
    );
    assert!(file[10..].starts_with(b"BARIVT-") && file[30] == 0);
    for block in 2..16 {
        assert_eq!(entry(&card, block)[0], 0xA0);
    }
    let front = &card[BLOCK..];
    assert_eq!(&front[..4], b"SC\x11\x01");
    let title = b"\x82\x6b\x82\x81\x82\x8d\x82\x90\x81\x40\x81\x95\x81\x40\x82\x62";
    assert_eq!(&front[4..4 + title.len()], title);
    let icon = &front[SECTOR..2 * SECTOR];
    assert!(icon.iter().any(|two| *two != 0) && icon[..8] == icon[8..16]);
    assert!(card[2 * BLOCK..].iter().all(|byte| *byte == 0));
}

const TELL: &str = "on start { for slot in 0..save.slots { tell(slot); } }";

#[test]
fn looking_at_a_card_changes_nothing() {
    let card = saved_card();
    assert_eq!(with_card(TELL, &card, 3), (vec![-1, 22, 5], None));
    let new = new_card();
    assert_eq!(with_card(TELL, &new, 3), (vec![-1; 3], None));
}

/// The other files stay as they are, and the game takes the first block that nobody has.
#[test]
fn other_games_keep_their_files() {
    let mut card = new_card();
    for block in 1..16 {
        let state = if block == 6 { 0xA2 } else { 0x51 };
        card = with_state(&card, block, state);
        card[block * BLOCK..(block + 1) * BLOCK].fill(block as u8);
    }
    let code = "on start { say(save.found(0, 7)); say(keep(0, 9, 635)); tell(0); }";
    let (found, after) = with_card(code, &card, 3);
    assert_eq!(found, [0, 1, 9]);
    let after = after.expect("it saved");
    assert_eq!(entry(&after, 6)[0], 0x51);
    let ours = 6 * BLOCK..7 * BLOCK;
    let same = |at: usize| ours.contains(&at) || (6 * SECTOR..7 * SECTOR).contains(&at);
    let changed = (0..card.len()).find(|at| card[*at] != after[*at] && !same(*at));
    assert_eq!(changed, None);
    // And finds it there again, also behind a block that has become free.
    let after = with_state(&after, 2, 0xA1);
    assert_eq!(with_card(TELL, &after, 3).0, [9, -1, -1]);
}

#[test]
fn a_full_card_and_one_that_is_not_formatted_take_nothing() {
    let code =
        "on start { say(save.found(0, 7)); say(keep(0, 9, 5)); tell(0); say(keep(1, 1, 1)); }";
    for card in [full_card(), vec![0; full_size()], vec![0xFF; full_size()]] {
        assert_eq!(with_card(code, &card, 4), (vec![0, 0, -1, 0], None));
    }
}

fn full_size() -> usize {
    16 * BLOCK
}

/// The block still has the saves of the file that was there.
#[test]
fn a_deleted_file_does_not_come_back() {
    let deleted = with_state(&saved_card(), 1, 0xA1);
    assert_eq!(with_card(TELL, &deleted, 3), (vec![-1; 3], None));
    let code = "on start { say(keep(0, 3, 1)); say(recall(0, 1) == 3); }";
    let (found, card) = with_card(code, &deleted, 2);
    assert_eq!(found, [1, 1]);
    let tell = "on start { say(recall(0, 1) == 3); tell(1); tell(2); }";
    assert_eq!(with_card(tell, &card.expect("it saved"), 3).0, [1, -1, -1]);
}

/// Takes the card out after each frame of many saves: the game that was there before is
/// always whole, or the new one is.
#[test]
fn a_save_that_is_cut_off_leaves_the_one_before() {
    let code = "on start { for i in 23..43 { keep(1, i, 635); } log(0); }";
    let mut console = game(code, Target::Ps1);
    console.insert_save(&saved_card());
    let mut cards = Vec::new();
    while console.take_log().is_empty() {
        step(console.as_mut(), 1);
        cards.extend(console.take_save());
    }
    assert!(cards.len() > 40, "only {} frames", cards.len());
    let mut teller = game(TELL, Target::Ps1);
    let mut last = 22;
    let mut between = 0;
    for card in &cards {
        teller.insert_save(card);
        let found = numbers(teller.as_mut(), 3);
        assert_eq!([found[0], found[2]], [-1, 5]);
        let expected = last..=last + 1;
        assert!(expected.contains(&found[1]), "{} after {last}", found[1]);
        between += i32::from(found[1] == last);
        last = found[1];
    }
    assert_eq!(last, 42);
    assert!(between > 15, "only {between} cards in the middle of a save");
}

/// Damage is found, and costs no more than the copy where it is.
#[test]
fn a_changed_byte_gives_the_older_copy() {
    let good = saved_card();
    let mut teller = game(TELL, Target::Ps1);
    // Slot 1 has its two copies in the sectors 20 to 39 behind the title and the icon, and
    // the older one, 11, came first.
    let newer = BLOCK + (2 + 30) * SECTOR;
    for at in [0, 3, 7, 8, 700, 1279] {
        let mut card = good.clone();
        card[newer + at] ^= 0x10;
        teller.insert_save(&card);
        assert_eq!(
            numbers(teller.as_mut(), 3),
            [-1, 11, 5],
            "byte {at} of the copy"
        );
    }
}

/// A card with other games' files in all blocks.
fn full_card() -> Vec<u8> {
    (1..16).fold(new_card(), |card, block| with_state(&card, block, 0x51))
}

/// A menu may ask in every frame which slots are used, whatever is on the card.
#[test]
fn asking_costs_no_frames_once_a_card_is_known() {
    let code = "let mut last: u16 = 0;
        system menu {
            for slot in 0..3 { if save.found(slot as u8, 7) { screen.text(8, 8, \"USED\"); } }
            log((screen.ticks - last) as i32);
            last = screen.ticks;
        }";
    for card in [saved_card(), new_card(), full_card()] {
        let (frames, after) = with_card(code, &card, 40);
        assert_eq!(frames[20..], [1; 20][..], "{frames:?}");
        assert_eq!(after, None, "asking changes nothing");
    }
}

/// What is marked is kept by itself, and seen before it is loaded.
#[test]
fn marked_values_come_back_on_both_machines() {
    let marked = "enum Lamp { Porch, Cellar }
        struct Purse { @saved(0..=999999) oil: i32, @saved(-1.5..=1.5) lean: fix }
        let mut purse = Purse {};
        @saved let mut lit: [bool; Lamp] = [false; Lamp];
        @saved let mut all: [i16; 620] = [0; 620];
        fn tell_all() {
            log(purse.oil); log((purse.lean * 4.0) as i32); log(lit[Lamp::Cellar] as i32); log(all[619] as i32);
        }";
    let first = "on start {
            say(save.kept(1)); say(save.keep(3));
            purse.oil = 70001; purse.lean = -0.75; lit[Lamp::Cellar] = true; all[619] = -9;
            say(save.keep(1));
        }";
    let second = "on start {
            say(save.kept(0)); say(save.kept(1)); log(save.peek(purse.oil));
            log(save.peek(all[619]) as i32); tell_all(); say(save.load(1)); tell_all();
        }";
    for target in Target::SPACE {
        let mut console = game(&format!("{marked} {first}"), target);
        assert_eq!(numbers(console.as_mut(), 3), [0, 0, 1], "{target:?}");
        let saved = console.take_save().expect("it saved");
        let mut console = game(&format!("{marked} {second}"), target);
        console.insert_save(&saved);
        let wanted = [0, 1, 70001, -9, 0, 0, 0, 0, 1, 70001, -3, 1, -9];
        assert_eq!(
            numbers(console.as_mut(), wanted.len()),
            wanted,
            "{target:?}"
        );
    }
    // Without room on the card nothing is kept, and the game can say so.
    let code = format!("{marked} on start {{ say(save.keep(0)); say(save.kept(0)); }}");
    assert_eq!(with_card(&code, &full_card(), 2), (vec![0, 0], None));
}
