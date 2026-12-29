//! The buttons of a pad: twelve in a 3D project, and eight in a 2D one, where the fourth
//! action of a controller is the third.

mod common;

use common::machine;
use rivet_machine::{Button, Machine, Pad};
use rivet_project::{MANIFEST, Target, Unsaved};

/// What the program sees in each turn: what both pads hold and what was just pressed.
fn telling(names: &[&str]) -> String {
    let sum = |state: &str| -> String {
        let bit = |(bit, name): (usize, &&str)| format!("({state}.{name} as i32 << {bit})");
        let bits: Vec<String> = names.iter().enumerate().map(bit).collect();
        bits.join(" | ")
    };
    let sums = ["pad", "pad.pressed", "pad2", "pad2.pressed"].map(sum);
    let logs: String = sums.iter().map(|sum| format!("log({sum});")).collect();
    format!("system tell {{ {logs} }}")
}

/// Holds these and lets go again, for as long as a console may need to see it.
fn play(machine: &mut dyn Machine, pads: [Pad; 2]) -> Vec<[i32; 4]> {
    machine.take_log();
    for held in [pads, [Pad::default(); 2]] {
        for _ in 0..6 {
            machine.step(held).expect("it runs");
        }
    }
    let log: Vec<i32> = machine
        .take_log()
        .iter()
        .map(|l| l.parse().unwrap())
        .collect();
    let turns = log.as_chunks::<4>().0.iter().copied();
    turns.filter(|turn| *turn != [0; 4]).collect()
}

#[test]
fn every_button_of_both_pads_is_held_and_pressed_in_3d() {
    let names = Button::ALL.map(Button::name);
    let files = Unsaved::from([(MANIFEST.into(), "title = \"Test\"\nkind = \"3d\"\n".into())]);
    for target in Target::SPACE {
        let mut console = machine(&telling(&names), &files, target);
        for _ in 0..90 {
            console.step([Pad::default(); 2]).expect("it runs");
        }
        for (index, button) in Button::ALL.into_iter().enumerate() {
            // The other pad holds another one, so that neither is taken for the other.
            // The core that `rivet-emu` plays a PlayStation with has a first pad only.
            let other = Button::ALL[(index + 5) % 12];
            let two = if target == Target::Ps1 {
                0
            } else {
                other as i32
            };
            let one = button as i32;
            let turns = play(console.as_mut(), [Pad(one as u32), Pad(two as u32)]);
            assert_eq!(turns[0], [one, one, two, two], "{button:?}, {target:?}");
            assert!(turns.len() > 2, "{target:?}");
            let held = turns[1..].iter();
            assert!(
                held.clone().all(|turn| *turn == [one, 0, two, 0]),
                "{button:?}, {target:?}: {turns:?}"
            );
        }
    }
}

/// On every machine, and what a 2D game has no name for does nothing in it.
#[test]
fn a_2d_game_has_the_fourth_action_as_its_third() {
    let names: Vec<&str> = Button::ALL[..8].iter().map(|b| b.name()).collect();
    let mut pc = machine(&telling(&names), &Unsaved::new(), Target::Pc);
    pc.step([Pad::default(); 2]).expect("it runs");
    let third = Button::C as i32;
    let turns = play(pc.as_mut(), [Pad(Button::Y as u32), Pad::default()]);
    assert_eq!(turns[..2], [[third, third, 0, 0], [third, 0, 0, 0]]);
    let more = Button::L as u32 | Button::R as u32 | Button::Select as u32;
    assert!(play(pc.as_mut(), [Pad(more); 2]).is_empty());

    // The consoles show it: a cell for each button that is held.
    let cells = names.iter().enumerate();
    let shown = cells.map(|(at, name)| format!("if pad.{name} {{ front.text({at}, 1, \"X\"); }}"));
    let source = format!("system show {{ {} }}", shown.collect::<String>());
    for target in Target::FLAT {
        let [third, fourth, others] = [Button::C as u32, Button::Y as u32, more].map(|held| {
            let mut machine = machine(&source, &Unsaved::new(), target);
            for _ in 0..40 {
                machine.step([Pad(held), Pad::default()]).expect("it runs");
            }
            machine.picture().to_vec()
        });
        assert!(third == fourth, "{}", target.title());
        assert!(third != others, "{}", target.title());
    }
}
