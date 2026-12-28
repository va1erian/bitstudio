use super::*;
use crate::text::{Edit, edited};
use rivet_compiler::Source;
use xui_core::message::Key;

const AREA: Area = Area {
    width: 400,
    height: 250,
    dpi: 96,
};

fn piece(text: &str) -> Arc<Piece> {
    let source = Source {
        name: "a.snd".into(),
        text: text.into(),
    };
    crate::Book::read(
        rivet_project::Kind::Flat,
        &[source],
        &crate::Recordings::default(),
    )
    .pieces("a.snd")[0]
        .clone()
}

/// A roll and the text it shows, changed as the host would.
struct Desk {
    roll: RollFace,
    text: String,
    heard: Vec<super::super::Struck>,
}

impl Desk {
    fn new(text: &str) -> Desk {
        let mut desk = Desk {
            roll: RollFace::default(),
            text: text.to_owned(),
            heard: Vec::new(),
        };
        desk.show(text);
        desk.roll.grid.resize((AREA.width, AREA.height), AREA.dpi);
        desk.roll.grid.show_rows(&[59, 60]);
        desk
    }

    fn show(&mut self, text: &str) {
        let band = crate::model::builtin();
        self.roll.show(Some(piece(text)), self.roll.track, band);
    }

    fn send(&mut self, event: Event) {
        match self.roll.handle(&event, AREA).say {
            Some(SoundMsg::Edit { edits, done, note }) => {
                self.heard.extend(note);
                let new = self.after(&edits);
                self.show(&new);
                if done {
                    self.text = new;
                }
            }
            Some(SoundMsg::Revert) => self.show(&self.text.clone()),
            Some(SoundMsg::Strike(note)) => self.heard.push(note),
            Some(SoundMsg::Look(Look::Track(track))) => {
                self.roll.track = track;
                self.show(&self.text.clone());
            }
            Some(SoundMsg::Key(Some(key))) => {
                let edits = self.roll.enter(key);
                self.text = self.after(&edits);
                self.show(&self.text.clone());
            }
            _ => {}
        }
    }

    fn after(&self, edits: &[Edit]) -> String {
        edited(&self.text, edits).expect("it is there")
    }

    /// The middle of a step of 6 frames in the row of a pitch.
    fn at(&self, step: u32, pitch: u8) -> (i32, i32) {
        let grid = &self.roll.grid;
        (
            grid.x(step * 6 + 3),
            grid.y(grid.row(Lane::Pitch(pitch))) + 5,
        )
    }

    fn drag(&mut self, from: (i32, i32), to: (i32, i32), modifiers: Modifiers) {
        let button = MouseButton::Left;
        let ((x, y), (to_x, to_y)) = (from, to);
        self.send(Event::MouseDown {
            x,
            y,
            button,
            modifiers,
        });
        let (x, y) = (to_x, to_y);
        self.send(Event::MouseMove { x, y, modifiers });
        self.send(Event::MouseUp {
            x,
            y,
            button,
            modifiers,
        });
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) {
        self.send(Event::KeyDown {
            key,
            modifiers,
            repeat: 1,
            system: false,
        });
    }

    /// The notes of a track.
    fn notes(&self, track: usize) -> String {
        piece(&self.text).tracks[track].notes.clone()
    }
}

const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::NONE
};
const CTRL: Modifiers = Modifiers {
    ctrl: true,
    ..Modifiers::NONE
};

fn wheel(delta: i16, modifiers: Modifiers) -> Event {
    Event::MouseWheel {
        delta,
        horizontal: false,
        x: 100,
        y: 100,
        modifiers,
    }
}

fn offsets(roll: &RollFace) -> (i32, i32) {
    let offset = |orientation| roll.grid.scroll(orientation).offset;
    (
        offset(Orientation::Horizontal),
        offset(Orientation::Vertical),
    )
}

#[test]
fn the_wheel_scrolls_and_zooms() {
    let mut desk = Desk::new(&format!(
        "music M {{ track {{ notes: \"{}\" }} }}",
        "C2 D7 ".repeat(300)
    ));
    let (_, y) = offsets(&desk.roll);
    desk.send(wheel(-1, Modifiers::NONE));
    assert_eq!(offsets(&desk.roll), (0, y + 48));
    desk.send(wheel(-1, SHIFT));
    assert_eq!(offsets(&desk.roll), (48, y + 48));
    let width = |desk: &Desk| desk.roll.grid.width(3600);
    let before = width(&desk);
    desk.send(wheel(1, CTRL));
    assert_eq!(width(&desk), 2 * before);
}

#[test]
fn a_scroll_bar_is_dragged_until_it_is_let_go() {
    let mut desk = Desk::new(&format!(
        "music M {{ track {{ notes: \"{}\" }} }}",
        "C2 D7 ".repeat(300)
    ));
    let track = desk.roll.grid.bar(Orientation::Horizontal);
    let (x, y) = (track.left + 3, track.top + 3);
    desk.drag((x, y), (x + 50, y), Modifiers::NONE);
    let dragged = offsets(&desk.roll).0;
    assert!(dragged > 0);
    desk.send(Event::MouseMove {
        x,
        y,
        modifiers: Modifiers::NONE,
    });
    assert_eq!(offsets(&desk.roll).0, dragged);
    // Beside the thumb, a press turns a page.
    let beside = (track.right - 2, y);
    desk.drag(beside, beside, Modifiers::NONE);
    assert_eq!(offsets(&desk.roll).0, dragged + track.width());
}

#[test]
fn notes_are_drawn_moved_stretched_and_erased() {
    let mut desk = Desk::new("music M { track { notes: \". . . . | Bb3 - . .\" } }");
    // Drawn over two steps, but not over the note after it.
    let (from, to) = (desk.at(1, 60), desk.at(2, 60));
    desk.drag(from, to, Modifiers::NONE);
    assert_eq!(desk.notes(0), ". C4 - . | Bb3 - . .");
    // Moved sideways, a note is still written as it was.
    let (from, to) = (desk.at(4, 58), desk.at(6, 58));
    desk.drag(from, to, Modifiers::NONE);
    assert_eq!(desk.notes(0), ". C4 - . | . . Bb3 -");
    let (from, to) = (desk.at(6, 58), desk.at(6, 61));
    desk.drag(from, to, Modifiers::NONE);
    assert_eq!(desk.notes(0), ". C4 - . | . . C#4 -");
    // By its end, it is made longer or shorter.
    let end = desk.roll.grid.x(18) - 2;
    let (from, to) = ((end, desk.at(0, 60).1), desk.at(4, 60));
    desk.drag(from, to, Modifiers::NONE);
    assert_eq!(desk.notes(0), ". C4 - - | - . C#4 -");
    let (x, y) = desk.at(3, 60);
    desk.send(Event::MouseDown {
        x,
        y,
        button: MouseButton::Right,
        modifiers: Modifiers::NONE,
    });
    assert_eq!(desk.notes(0), ". . . . | . . C#4 -");
    let heard = desk.heard.iter().filter_map(|n| match n {
        super::super::Struck::Key(key) => Some(key + 24),
        _ => None,
    });
    assert_eq!(heard.collect::<Vec<_>>(), [60, 58, 58, 61, 60]);
}

#[test]
fn a_drag_that_is_given_up_changes_nothing() {
    let text = "music M { track { notes: \"C4 . . .\" } }";
    let mut desk = Desk::new(text);
    let ((x, y), modifiers) = (desk.at(0, 60), Modifiers::NONE);
    let button = MouseButton::Left;
    desk.send(Event::MouseDown {
        x,
        y,
        button,
        modifiers,
    });
    let (x, y) = desk.at(2, 64);
    desk.send(Event::MouseMove { x, y, modifiers });
    assert_eq!(desk.roll.sheet.notes.text(), ". . E4 .");
    desk.key(Key::ESCAPE, Modifiers::NONE);
    desk.send(Event::MouseUp {
        x,
        y,
        button,
        modifiers,
    });
    assert_eq!(
        (desk.text.as_str(), desk.roll.sheet.notes.text().as_str()),
        (text, "C4 . . .")
    );
}

#[test]
fn a_track_that_goes_round_is_edited_wherever_it_is_seen() {
    let mut desk =
        Desk::new("music M { track { notes: \"C4 . . . . . . .\" } track { notes: \". . E4\" } }");
    // A press on a note of another track goes there.
    let at = desk.at(2, 64);
    desk.drag(at, at, Modifiers::NONE);
    assert_eq!(desk.roll.track, 1);
    let at = desk.at(4, 62);
    desk.drag(at, at, Modifiers::NONE);
    assert_eq!(desk.notes(1), ". D4 E4");
    // Its second time round is as good, also while a later round is shown.
    desk.roll.play(Some(8 * 6 + 1));
    let at = desk.at(0, 64);
    desk.drag(at, desk.at(1, 64), Modifiers::NONE);
    assert_eq!(desk.notes(1), "E4 D4 .");
    // After the end of the longest track, that one goes on.
    desk.roll.play(None);
    desk.roll.track = 0;
    desk.show(&desk.text.clone());
    let at = desk.at(8, 60);
    desk.drag(at, at, Modifiers::NONE);
    assert_eq!(desk.notes(0), "C4 . . . . . . . C4");
}

#[test]
fn everything_can_be_done_with_the_keyboard() {
    let mut desk = Desk::new("music M { track { notes: \". . . . | . . . .\" } }");
    let none = Modifiers::NONE;
    // Without step entry, letters only play.
    desk.key(Key::Q, none);
    assert_eq!(desk.notes(0), ". . . . | . . . .");
    desk.roll.entry = true;
    desk.key(Key::Q, none);
    desk.key(Key::W, none);
    desk.send(Event::Char('-'));
    desk.send(Event::Char('.'));
    assert_eq!(desk.notes(0), "C4 D4 - . | . . . .");
    desk.key(Key::HOME, none);
    desk.key(Key::UP, SHIFT);
    desk.key(Key::RIGHT, none);
    desk.send(Event::Char('>'));
    assert_eq!(desk.notes(0), "C5 D4 - - | . . . .");
    desk.key(Key::HOME, none);
    desk.key(Key::RIGHT, SHIFT);
    desk.key(
        Key::RIGHT,
        Modifiers {
            shift: true,
            ..CTRL
        },
    );
    assert_eq!(desk.roll.sheet.selection(), Some(0..5));
    desk.key(Key::LEFT, SHIFT);
    desk.key(Key::D, CTRL);
    assert_eq!(desk.notes(0), "C5 D4 - - | C5 D4 - -");
    desk.key(Key::DELETE, none);
    desk.key(Key::RETURN, none);
    assert_eq!(desk.notes(0), "C5 D4 - - | . . . . | D4 - -");
    desk.key(Key::BACK, none);
    assert_eq!(desk.notes(0), "C5 D4 - - | . . . . | . . .");
}

/// A note that was moved and put back is as the text says, not as it was tried.
#[test]
fn a_note_that_is_put_back_is_not_written() {
    let text = "music M { track { notes: \"C4 . . .\" } }";
    let mut desk = Desk::new(text);
    let (home, away) = (desk.at(0, 60), desk.at(2, 64));
    let (button, modifiers) = (MouseButton::Left, Modifiers::NONE);
    let ((x, y), (to_x, to_y)) = (home, away);
    desk.send(Event::MouseDown {
        x,
        y,
        button,
        modifiers,
    });
    desk.send(Event::MouseMove {
        x: to_x,
        y: to_y,
        modifiers,
    });
    desk.send(Event::MouseMove { x, y, modifiers });
    let up = Event::MouseUp {
        x,
        y,
        button,
        modifiers,
    };
    assert_eq!(desk.roll.handle(&up, AREA).say, Some(SoundMsg::Revert));
    assert_eq!(desk.text, text);
}

#[test]
fn a_key_that_is_held_is_let_go_whatever_happens() {
    let mut desk = Desk::new("music M { track { notes: \"C4 . . .\" } }");
    let modifiers = Modifiers::NONE;
    let down = |key| Event::KeyDown {
        key,
        modifiers,
        repeat: 1,
        system: false,
    };
    let up = |key| Event::KeyUp {
        key,
        modifiers,
        system: false,
    };
    let mut say = |event: Event| desk.roll.handle(&event, AREA).say;
    // The window loses the keyboard, once.
    assert!(matches!(say(down(Key::Z)), Some(SoundMsg::Key(Some(_)))));
    assert_eq!(say(Event::KillFocus), Some(SoundMsg::LetGo));
    assert_eq!(say(Event::KillFocus), None);
    assert_eq!(say(up(Key::Z)), None);
    // The octave changes until the key is beyond the piano.
    assert!(matches!(say(down(Key::P)), Some(SoundMsg::Key(Some(_)))));
    for _ in 0..9 {
        say(down(Key::PAGE_UP));
    }
    assert_eq!(say(up(Key::P)), Some(SoundMsg::Key(None)));
    for _ in 0..9 {
        say(down(Key::PAGE_DOWN));
    }
    // Only the last of two keys is heard.
    say(down(Key::Z));
    say(down(Key::X));
    assert_eq!(say(up(Key::Z)), None);
    assert_eq!(say(up(Key::X)), Some(SoundMsg::Key(None)));
}
