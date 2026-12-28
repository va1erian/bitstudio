//! What the game sees of the buttons, and of `script.running`, when a test does several
//! things in a row.

use super::super::{GAME, passes};

/// Without a frame in between, the game would take two presses for one.
#[test]
fn a_press_is_seen_after_any_other() {
    passes(
        GAME,
        "test \"after a hold\" { hold(a); wait(3); release(a); press(a); expect(presses == 2); }
        test \"after a mash\" { mash(a); wait(1); release(a); press(a); expect(presses == 2); }
        test \"after the second pad\" {
            hold(pad2.a); wait(1); release(pad2.a); press(pad2.a);
            expect(presses2 == 2);
        }
        test \"a mash after a hold\" {
            hold(a); wait(2); release(a); mash(a); wait(4);
            expect(presses == 3);
        }
        test \"another button needs no frame\" {
            hold(b); wait(2); release(b); press(a);
            expect(presses == 1 && frames == 4);
        }",
    );
}

#[test]
fn a_press_ends_neither_a_hold_nor_a_mash() {
    passes(
        GAME,
        "test \"hold\" { hold(up); wait(2); press(up); wait(3); expect(held == 6); }
        test \"mash\" { mash(a); press(a); wait(6); expect(presses == 4); }
        test \"release ends them after it\" {
            hold(up); mash(a); press(a); release(up, a); wait(5);
            expect(presses == 1 && held == 2);
        }
        test \"a conversation goes on\" { mash(a); press(a); three_lines(); }",
    );
}

/// A function that waits finds the same as if it ran as a script.
#[test]
fn a_called_function_is_like_a_script() {
    let game = "let mut first: bool = false; let mut last: bool = false;
        let mut free: u16 = 0;
        fn talk() { first = script.running; wait(2); last = script.running; }
        fn look() { first = script.running; }
        fn calls() -> i16 { talk(); 3 }
        fn long() { wait(9); }
        fn queue() { wait(1); run(long); }
        system idle if !script.running { free += 1; }";
    passes(
        game,
        "test \"called\" { talk(); expect(first && last && free == 0 && !script.running); }
        test \"as a script\" { run(talk); wait(4); expect(first && last && !script.running); }
        test \"with a value\" { for i in 0..2 { if calls() == 3 { expect(last); } } expect(!script.running); }
        test \"through a function of the tests\" { helper(); expect(last && !script.running); }
        fn helper() { talk(); }
        test \"one that does not wait is no script\" { look(); expect(!first); }
        test \"frames after it are free\" { talk(); wait(3); expect(free == 3); }
        test \"beside a script\" { run(long); wait(1); talk(); expect(script.running); wait(9); expect(!script.running); }
        test \"after one that ends meanwhile\" { run(talk); wait(1); long(); expect(!script.running); }
        test \"with one in the queue\" { queue(); expect(script.running); wait(12); expect(!script.running); }",
    );
}
