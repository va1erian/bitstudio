//! Entities that do nothing cost next to nothing, on the consoles.
//!
//! `cargo test -p rivet-project --test emberfall idle -- --nocapture` prints what was
//! measured.

use rivet_machine::Pad;
use rivet_project::Target;

use super::opens_with;
use super::saves::HEAD;

/// What a saved game begins with: `__SAVE_MARK` in `prelude/save.rv`.
const MARK: [u8; 2] = 0x5652_u16.to_le_bytes();

/// The turns of an empty loop that fit into a frame in each situation of `idle.rv`.
fn free_turns(target: Target) -> [i32; 5] {
    let opening = "enter_area(Area::Castle, 14, 9, Dir::Down); lights_on(); stop_music();";
    let mut machine = opens_with(target, opening, include_str!("idle.rv"));
    // A Super Nintendo hands its new memory over first.
    for _ in 0..200 {
        for _ in 0..30 {
            machine.step_unseen([Pad(0); 2]).expect("it runs");
        }
        let saved = machine.take_save();
        let Some(saved) = saved.filter(|saved| saved.starts_with(&MARK)) else {
            continue;
        };
        let word = |i: usize| i16::from_le_bytes([saved[HEAD + 2 * i], saved[HEAD + 2 * i + 1]]);
        return std::array::from_fn(|i| i32::from(word(i)));
    }
    panic!("{}: nothing told", target.title());
}

/// 56 entities with a component that nothing asks for take less than a tenth of a frame,
/// and whoever stands in Castle leaves at least a third of it.
fn idle_entities_are_cheap(target: Target) {
    let [castle, alone, idle, again, whole] = free_turns(target);
    let name = target.title();
    println!(
        "{name}: Castle {castle}, the leader alone {alone}, and 56 idle {idle}, \
        without them {again}, no area {whole}"
    );
    assert!(castle * 3 >= whole, "{name}: {castle} of {whole}");
    assert!(alone < whole && (alone - again).abs() < 20, "{name}");
    assert!(
        (alone - idle) * 10 < whole,
        "{name}: {} of {whole}",
        alone - idle
    );
}

#[test]
fn idle_entities_are_cheap_on_the_mega_drive() {
    idle_entities_are_cheap(Target::MegaDrive);
}

#[test]
fn idle_entities_are_cheap_on_the_super_nintendo() {
    idle_entities_are_cheap(Target::Snes);
}
