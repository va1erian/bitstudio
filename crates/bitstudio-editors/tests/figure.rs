//! The window that shows a figure: what one does there, and what it does while another program
//! writes the figure.

mod common;

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use bitstudio_editors::{Asset, FigureMsg, FigureWindow, Pointer};
use common::{Scratch, child, snapshot_path, with_host};
use xui_canvas::snapshot::{Snapshot, SnapshotError, Stage, render_with};
use xui_core::app::{App, Ui};
use xui_core::backend::{BackendError, Event};
use xui_core::image::Image;
use xui_core::message::{Key, Modifiers, MouseButton};
use xui_core::{Dip, Theme};

const PATH: &str = "models/keeper.figure";

/// The project of the keeper, who has eleven parts.
fn keeper(name: &str) -> Scratch {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/keeper");
    let scratch = Scratch::new(name);
    fs::create_dir_all(scratch.0.join("models")).unwrap();
    for file in fs::read_dir(example.join("models")).unwrap() {
        let file = file.unwrap();
        let to = scratch.0.join("models").join(file.file_name());
        fs::copy(file.path(), to).unwrap();
    }
    scratch
}

type Window = Rc<RefCell<Option<FigureWindow>>>;

/// Lets a test ask the window what it shows.
struct Shared(Window);

impl App for Shared {
    type Msg = FigureMsg;

    fn update(&mut self, msg: FigureMsg, ui: &mut Ui<FigureMsg>) {
        if let Some(window) = self.0.borrow_mut().as_mut() {
            window.update(msg, ui);
        }
    }
}

struct Driver<'a, 'b> {
    stage: &'a Stage<'b, FigureMsg>,
    window: Window,
}

impl Driver<'_, '_> {
    fn send(&self, msg: FigureMsg) {
        self.stage.emit(msg);
    }

    fn key(&self, key: Key) {
        self.stage.inject(Event::KeyDown {
            key,
            modifiers: Modifiers::NONE,
            repeat: 1,
            system: false,
        });
    }

    /// The movement that is shown and the number of its pose.
    fn pose(&self) -> (String, usize) {
        self.window.borrow().as_ref().unwrap().pose().unwrap()
    }

    fn problem(&self) -> Option<String> {
        self.window.borrow().as_ref().unwrap().problem()
    }

    fn picture(&self) -> Vec<u8> {
        self.stage.ui().capture().unwrap().pixels().to_vec()
    }
}

/// Runs `script` against a window that shows the figure of the project at `root`.
fn drive(root: &Path, script: impl FnOnce(&Driver<'_, '_>) + 'static) -> Option<Image> {
    let window = Window::default();
    let (slot, driven) = (Rc::clone(&window), window);
    let root: PathBuf = root.to_owned();
    let outcome = render_with(
        Snapshot::new(Dip(1000.0), Dip(680.0)).theme(Theme::dark()),
        move |ui| {
            let built = FigureWindow::build(ui, &root, &root.join(PATH));
            *slot.borrow_mut() = Some(built.map_err(|e| BackendError::Other(e.to_string()))?);
            Ok(Shared(slot))
        },
        move |stage| {
            stage.ui().capture().unwrap();
            script(&Driver {
                stage,
                window: driven,
            });
        },
    );
    match outcome {
        Ok(image) => Some(image),
        Err(SnapshotError::NoFrame) => None,
        Err(error) => panic!("{error:?}"),
    }
}

#[test]
fn the_window_shows_the_poses_of_a_movement() {
    let keeper = keeper("figure-window");
    let image = drive(&keeper.0, |d| {
        assert_eq!(d.pose(), ("stand".to_owned(), 0));
        d.send(FigureMsg::Movement(1));
        d.key(Key::RIGHT);
        d.key(Key::RIGHT);
        assert_eq!(d.pose(), ("walk".to_owned(), 2));
        d.key(Key::LEFT);
        assert_eq!(d.pose(), ("walk".to_owned(), 1));
        d.key(Key::F);
        d.send(FigureMsg::Names(true));
    });
    image
        .unwrap()
        .save_png(snapshot_path("figure.png"))
        .unwrap();
}

#[test]
fn time_goes_by_only_while_it_plays() {
    let keeper = keeper("figure-time");
    drive(&keeper.0, |d| {
        // It lasts 69 ticks, and then stays as it is.
        d.send(FigureMsg::Movement(2));
        assert_eq!(d.pose(), ("raise".to_owned(), 0));
        d.key(Key::SPACE);
        std::thread::sleep(Duration::from_millis(200));
        d.send(FigureMsg::Frame);
        assert_eq!(d.pose().1, 0);
        d.key(Key::SPACE);
        std::thread::sleep(Duration::from_millis(200));
        d.send(FigureMsg::Frame);
        assert!(d.pose().1 > 0);
        d.send(FigureMsg::Place(0.0));
        assert_eq!(d.pose().1, 0);
    });
}

#[test]
fn the_arrow_keys_go_on_from_where_the_slider_was_let_go() {
    let keeper = keeper("figure-slider");
    drive(&keeper.0, |d| {
        d.send(FigureMsg::Movement(1));
        // The middle of the slider.
        d.stage.click(562, 633);
        let (name, pose) = d.pose();
        assert!(name == "walk" && (3..=4).contains(&pose), "{pose}");
        d.key(Key::RIGHT);
        assert_eq!(d.pose().1, pose + 1);
        d.key(Key::LEFT);
        assert_eq!(d.pose().1, pose);
    });
}

#[test]
fn the_keyboard_stays_on_what_one_went_to_with_it() {
    let keeper = keeper("figure-keyboard");
    drive(&keeper.0, |d| {
        d.send(FigureMsg::Movement(1));
        d.send(FigureMsg::Place(0.0));
        let without = d.picture();
        d.key(Key::TAB);
        // A twentieth of the slider, and the pose after this one would be another.
        d.key(Key::RIGHT);
        d.key(Key::RIGHT);
        assert_eq!(d.pose().1, 0);
        d.key(Key::END);
        let last = d.pose().1;
        assert!(last > 3, "{last}");
        d.key(Key::HOME);
        assert_eq!(d.pose().1, 0);
        // Past the speed and the movements to the names of the parts.
        for _ in 0..3 {
            d.key(Key::TAB);
        }
        let there = d.stage.ui().focus_holder();
        d.key(Key::SPACE);
        assert!(d.picture() != without);
        assert_eq!(d.stage.ui().focus_holder(), there);
        d.key(Key::SPACE);
        d.key(Key::TAB);
        assert!(d.picture() == without);
    });
}

#[test]
fn the_space_bar_plays_after_a_click_on_a_button() {
    let keeper = keeper("figure-click");
    drive(&keeper.0, |d| {
        d.send(FigureMsg::Movement(1));
        d.send(FigureMsg::Place(0.0));
        for [x, y] in [[213, 633], [16, 21], [213, 21]] {
            d.stage.click(x, y);
            let halted = d.pose().1;
            assert_eq!(halted, 1);
            d.key(Key::SPACE);
            d.send(FigureMsg::Frame);
            std::thread::sleep(Duration::from_millis(200));
            d.send(FigureMsg::Frame);
            assert!(d.pose().1 != halted, "{x}, {y}");
            d.send(FigureMsg::Place(0.0));
            d.send(FigureMsg::Step(1));
        }
    });
}

#[test]
fn the_pointer_goes_around_the_figure() {
    let keeper = keeper("figure-pointer");
    drive(&keeper.0, |d| {
        d.send(FigureMsg::Place(0.0));
        let before = d.picture();
        let at = |x, y| FigureMsg::Canvas(Pointer::Move { x, y });
        d.send(at(300, 100));
        d.send(at(200, 100));
        assert!(before == d.picture(), "nothing is held");
        d.send(FigureMsg::Canvas(Pointer::Down {
            x: 200,
            y: 100,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
        }));
        d.send(at(300, 100));
        let turned = d.picture();
        assert!(before != turned);
        d.send(FigureMsg::Canvas(Pointer::Up));
        d.send(at(100, 100));
        assert!(turned == d.picture());
    });
}

/// The files have other lengths, as two may be written in the same moment.
#[test]
fn what_another_program_writes_is_shown() {
    let keeper = keeper("figure-written");
    let root = keeper.0.clone();
    drive(&keeper.0, move |d| {
        d.send(FigureMsg::Movement(1));
        d.send(FigureMsg::Step(3));
        let text = fs::read_to_string(root.join(PATH)).unwrap();
        fs::write(
            root.join(PATH),
            text.replace("move walk", "move strange\npose 1 x=1\nmove walk"),
        )
        .unwrap();
        d.send(FigureMsg::Check);
        assert!(d.problem().unwrap().contains("keeper.figure"));
        // The last one that could be read stays.
        assert_eq!(d.pose(), ("walk".to_owned(), 3));
        fs::write(
            root.join(PATH),
            text.replace("move walk", "move wait\npose 1\nmove walk"),
        )
        .unwrap();
        d.send(FigureMsg::Check);
        assert_eq!(d.problem(), None);
        // The same movement, though it is another in the list now.
        assert_eq!(d.pose(), ("walk".to_owned(), 3));
        let before = d.picture();
        let head = root.join("models/head.mesh");
        let mesh = fs::read(&head).unwrap();
        fs::remove_file(&head).unwrap();
        d.send(FigureMsg::Check);
        assert!(d.problem().unwrap().contains("models/head.mesh"));
        fs::write(&head, mesh).unwrap();
        d.send(FigureMsg::Check);
        assert_eq!(d.problem(), None);
        assert!(before == d.picture());
        fs::copy(root.join("models/lantern.mesh"), &head).unwrap();
        d.send(FigureMsg::Check);
        assert!(before != d.picture());
    });
}

/// Other programs do not write a file at once, and what is there by then may be a figure too.
#[test]
fn a_file_that_was_cut_short_loses_nothing() {
    let keeper = keeper("figure-cut");
    let file = keeper.0.join(PATH);
    drive(&keeper.0, move |d| {
        d.send(FigureMsg::Movement(1));
        d.send(FigureMsg::Step(3));
        let halted = d.picture();
        let text = fs::read_to_string(&file).unwrap();
        let begin = text.find("move walk").unwrap();
        let second = begin + text[begin..].match_indices("\npose").nth(1).unwrap().0;
        for cut in [begin, second] {
            fs::write(&file, &text[..cut]).unwrap();
            d.send(FigureMsg::Check);
            assert_eq!(d.problem(), None);
            assert!(d.pose() != ("walk".to_owned(), 3));
            fs::write(&file, &text).unwrap();
            d.send(FigureMsg::Check);
            assert_eq!(d.pose(), ("walk".to_owned(), 3));
            assert!(d.picture() == halted);
        }
        // What one asks for meanwhile counts.
        fs::write(&file, &text[..begin]).unwrap();
        d.send(FigureMsg::Check);
        d.send(FigureMsg::Movement(0));
        fs::write(&file, &text).unwrap();
        d.send(FigureMsg::Check);
        assert_eq!(d.pose().0, "stand");
    });
}

/// The figure is not set back at each export because it was once at a place that is gone.
#[test]
fn what_plays_goes_on_through_exports() {
    let keeper = keeper("figure-exports");
    let file = keeper.0.join(PATH);
    drive(&keeper.0, move |d| {
        let text = fs::read_to_string(&file).unwrap();
        let part = |name: &str| text.find(name).unwrap();
        let write = |text: &str| {
            fs::write(&file, text).unwrap();
            d.send(FigureMsg::Check);
            assert_eq!(d.problem(), None);
        };
        let play = || {
            d.send(FigureMsg::Frame);
            std::thread::sleep(Duration::from_millis(60));
            d.send(FigureMsg::Frame);
        };
        d.send(FigureMsg::Movement(1));
        d.send(FigureMsg::Step(3));
        d.send(FigureMsg::Play);
        // Without the movement, the first one plays, and goes on after the next export.
        let first = format!(
            "{}move stand\npose 1\npose 255\n",
            &text[..part("move stand")]
        );
        write(&first);
        play();
        assert_eq!(d.pose(), ("stand".to_owned(), 1));
        write(&format!("{first}\n"));
        assert_eq!(d.pose(), ("stand".to_owned(), 1));
        // It is back, and where it was.
        write(&text);
        assert_eq!(d.pose(), ("walk".to_owned(), 3));
        // Now it has one pose only, in which it goes round.
        let walk = part("move walk");
        let second = walk + text[walk..].match_indices("\npose").nth(1).unwrap().0;
        write(&text[..second]);
        play();
        write(&text);
        assert_eq!(d.pose(), ("walk".to_owned(), 0));
    });
}

#[test]
fn a_figure_that_cannot_be_read_says_why_until_it_can() {
    let keeper = keeper("figure-broken");
    let root = keeper.0.clone();
    let hand = root.join("models/hand.mesh");
    let mesh = fs::read(&hand).unwrap();
    fs::remove_file(&hand).unwrap();
    drive(&keeper.0, move |d| {
        assert!(d.problem().unwrap().contains("models/hand.mesh"));
        // Nothing here needs a figure.
        for msg in [
            FigureMsg::Play,
            FigureMsg::Step(1),
            FigureMsg::Show,
            FigureMsg::Frame,
        ] {
            d.send(msg);
        }
        fs::write(&hand, mesh).unwrap();
        d.send(FigureMsg::Check);
        assert_eq!(d.problem(), None);
        assert_eq!(d.pose(), ("stand".to_owned(), 0));
    });
}

#[test]
fn a_figure_opens_in_a_window_of_its_own() {
    let keeper = keeper("figure-open");
    let root = keeper.0.clone();
    with_host(Theme::light(), move |backend, ui| {
        let figure = Asset::figure(&root, root.join(PATH)).unwrap();
        let window = figure.in_window(ui, Rc::new(|_| {})).unwrap();
        assert_eq!(window.path(), root.join(PATH));
        assert!(window.is_open() && !window.has_unsaved_changes());
        common::capture(backend, child(), "figure-light.png");
        window.request_close();
        backend.pump(child());
        assert!(!window.is_open());
        assert!(Asset::figure(&root, "/elsewhere/a.figure").is_err());
    });
}
