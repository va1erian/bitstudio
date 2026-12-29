//! What games do without a memory card, and with one that is changed while they run. That
//! is only possible with the core itself: a [`Machine`] starts again with another card.

use super::*;
use rivet_compiler::{Files, Font, Options, Source, compile};
use rivet_mir::Target;

/// Tells what it finds in slot 0 and saves to it when a button goes down.
const GAME: &str = "
    let mut found: i16 = -1;
    fn look() {
        found = -1;
        if save.open(0, 1) { found = save.word(0); }
        log(found as i32);
    }
    fn keep(what: i16) {
        save.begin(0, 1);
        save.word(what);
        log(save.end() as i32);
    }
    on start { look(); }
    system buttons {
        if pad.pressed.a { look(); }
        if pad.pressed.b { keep(found + 10); }
    }";

struct NoFiles;

impl Files for NoFiles {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        Err(format!("no `{path}`"))
    }
}

fn program() -> Vec<u8> {
    let source = Source {
        name: "main.rv".into(),
        text: GAME.into(),
    };
    let options = Options {
        target: Target::Ps1,
        title: "Test".into(),
        entities: 16,
        font: Font::default(),
        canvas: None,
        rate: Default::default(),
        pack_pictures: false,
    };
    let program = compile(&[source], &NoFiles, &options).expect("it compiles");
    rivet_ps1::build(&program).expect("it fits").bytes
}

/// Runs a console until the program has logged a number.
fn number(console: &mut PlayStation, button: Option<Button>) -> i32 {
    let pad = Pad(button.map_or(0, |button| button as u32));
    for _ in 0..60 {
        console.step([pad; 2]).expect("it runs");
        if let Some(line) = console.take_log().first() {
            // Lets go of the button.
            console.step([Pad(0); 2]).expect("it runs");
            return line.parse().expect("a number");
        }
    }
    panic!("it says nothing");
}

/// Changes the cards of two consoles while both run.
fn swap_cards(a: &mut PlayStation, b: &mut PlayStation) {
    let (a, b) = (a.system.as_mut(), b.system.as_mut());
    let (a, b) = (a.expect("it runs"), b.expect("it runs"));
    let (a, b) = (a.memory_card(), b.memory_card());
    std::mem::swap(a.expect("a card"), b.expect("a card"));
}

#[test]
fn without_a_card_nothing_is_found_and_nothing_saved() {
    let exe = program();
    let mut console = PlayStation::new(exe).expect("it loads");
    let empty = without_card(&console.game).expect("a console").build();
    console.system = empty.ok();
    assert_eq!(number(&mut console, None), -1);
    assert_eq!(number(&mut console, Some(Button::B)), 0);
    assert_eq!(number(&mut console, Some(Button::A)), -1);
    assert!(console.take_save().is_none());
}

#[test]
fn another_card_is_noticed_while_the_game_runs() {
    let exe = program();
    let mut one = PlayStation::new(exe.clone()).expect("it loads");
    let mut two = PlayStation::new(exe).expect("it loads");
    for console in [&mut one, &mut two] {
        assert_eq!(number(console, None), -1);
        assert_eq!(number(console, Some(Button::B)), 1);
    }
    // One has 9 on its card, and the other 19.
    assert_eq!(number(&mut two, Some(Button::A)), 9);
    assert_eq!(number(&mut two, Some(Button::B)), 1);

    // As long as it has not been asked, a card says that it was put in.
    let card = two.take_save().expect("it saved");
    two.insert_save(&card);
    swap_cards(&mut one, &mut two);
    assert_eq!(number(&mut one, Some(Button::A)), 19);
    // And one without the file has nothing, and gets what is saved then.
    two.insert_save(&[]);
    swap_cards(&mut one, &mut two);
    assert_eq!(number(&mut one, Some(Button::A)), -1);
    assert_eq!(number(&mut one, Some(Button::B)), 1);
    assert_eq!(number(&mut one, Some(Button::A)), 9);
}

/// A card without room is not searched again, until there is another one or it is back.
#[test]
fn a_full_card_is_only_that_until_it_is_changed() {
    let exe = program();
    let mut one = PlayStation::new(exe.clone()).expect("it loads");
    let mut two = PlayStation::new(exe).expect("it loads");
    for console in [&mut one, &mut two] {
        assert_eq!(number(console, None), -1);
        assert_eq!(number(console, Some(Button::B)), 1);
    }
    // Each block is the first of a file of another game, which has no name.
    let card = two.take_save().expect("it saved");
    let mut full = card.clone();
    for entry in full[128..16 * 128].as_chunks_mut::<128>().0 {
        entry.fill(0);
        (entry[0], entry[127]) = (0x51, 0x51);
    }
    two.insert_save(&full);
    swap_cards(&mut one, &mut two);
    for _ in 0..2 {
        assert_eq!(number(&mut one, Some(Button::A)), -1);
        assert_eq!(number(&mut one, Some(Button::B)), 0);
    }
    two.insert_save(&card);
    swap_cards(&mut one, &mut two);
    assert_eq!(number(&mut one, Some(Button::A)), 9);
    assert_eq!(number(&mut one, Some(Button::B)), 1);
}
