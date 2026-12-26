//! The guide in a window of its own, clicked in both windows.

use crate::common::{Fixture, save};
use bitstudio::report::{Report, State};
use bitstudio::ui::{Cmd, GuideMsg, Msg, Studio};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use xui::app::run_app;
use xui::backend::{Event, PlatformSpec, WindowId};
use xui::image::Image;
use xui::message::{Key, Modifiers, MouseButton};
use xui::xui_canvas::OffscreenBackend;
use xui::{Dip, Theme, Ui};

const MAIN: u64 = 1;
/// The buttons of the guide's window, and "Detach" in the tab when neither the
/// explorer nor anything else moves it.
const BACK: (i32, i32) = (36, 19);
const AS_A_TAB: (i32, i32) = (110, 19);
const DETACH: (i32, i32) = (325, 120);

struct Windows {
    backend: Rc<OffscreenBackend>,
    ui: Ui<Msg>,
    report: Report,
}

impl Windows {
    fn state(&self) -> State {
        self.report.borrow().clone()
    }

    fn send(&self, message: Msg) {
        self.ui.emit(message);
        self.pump();
    }

    /// What one window does can be a message for another.
    fn pump(&self) {
        for _ in 0..2 {
            for window in 1..=6 {
                self.backend.pump(WindowId::from_raw(window));
            }
        }
    }

    fn click(&self, window: u64, (x, y): (i32, i32)) {
        let (button, modifiers) = (MouseButton::Left, Modifiers::NONE);
        let down = Event::MouseDown {
            x,
            y,
            button,
            modifiers,
        };
        let up = Event::MouseUp {
            x,
            y,
            button,
            modifiers,
        };
        for event in [down, up] {
            self.backend.inject(WindowId::from_raw(window), event);
        }
        self.pump();
    }

    fn picture(&self, window: u64) -> Image {
        let render = || self.backend.render(WindowId::from_raw(window)).unwrap();
        // A page finds its place once it was drawn.
        render();
        self.pump();
        let image = render();
        Image::from_rgba(image.width, image.height, image.pixels).unwrap()
    }

    fn follow(&self, link: &str) {
        self.send(Msg::Guide(GuideMsg::Link(link.to_owned())));
    }
}

/// Runs `body` with the main window of the program, which is window 1; those it
/// opens are 2, 3 and so on.
fn with_windows(fixture: &Fixture, project: bool, body: impl FnOnce(&Windows) + 'static) {
    let root = project.then(|| fixture.starter());
    let config = fixture.config(root.as_deref());
    let backend = Rc::new(OffscreenBackend::new());
    let (weak, report) = (Rc::downgrade(&backend), Report::default());
    let main: Rc<RefCell<Option<Ui<Msg>>>> = Rc::default();
    let (slot, inner, ran) = (main.clone(), report.clone(), Rc::new(Cell::new(false)));
    let done = ran.clone();
    backend.set_run_hook(move || {
        let windows = Windows {
            backend: weak.upgrade().unwrap(),
            ui: slot.borrow_mut().take().unwrap(),
            report,
        };
        windows.pump();
        body(&windows);
        done.set(true);
    });
    let spec = PlatformSpec::new("BitStudio").size(Dip(1440.0), Dip(900.0));
    run_app(backend, spec, move |ui| {
        ui.set_theme(Theme::light());
        *main.borrow_mut() = Some(ui.clone());
        Studio::build(ui, config, inner).unwrap()
    })
    .unwrap();
    assert!(ran.get(), "the body ran");
}

#[test]
fn the_guide_goes_to_a_window_and_back_to_its_tab() {
    let fixture = Fixture::new("detach");
    with_windows(&fixture, true, |w| {
        w.send(Msg::Do(Cmd::Guide));
        w.follow("../cookbook/scripts.md");
        w.follow("../language.md#scripts");
        let shown = w.picture(MAIN);
        save(&shown, "guide-tab-before-detaching");
        w.click(MAIN, DETACH);
        assert!(w.state().guide_detached);
        assert_eq!(w.state().tabs.len(), 1, "only the source is left");
        assert_eq!(w.state().guide.as_deref(), Some("The Rivet language"));
        let window = w.picture(2);
        save(&window, "guide-window-light");
        assert!(w.backend.window_count() == 2);

        // Its own buttons, and the theme of the main window.
        w.click(2, BACK);
        // The report is written when the main window hears something.
        w.send(Msg::Tick);
        assert_eq!(w.state().guide.as_deref(), Some("Dialogue and scenes"));
        w.send(Msg::Do(Cmd::Dark));
        save(&w.picture(2), "guide-window-dark");
        w.click(2, AS_A_TAB);
        assert!(!w.state().guide_detached);
        assert_eq!(w.backend.window_count(), 1);
        assert_eq!(w.state().tabs.len(), 2);
        assert_eq!(w.state().current.as_deref(), Some("//Guide"));
        assert_eq!(w.state().guide.as_deref(), Some("Dialogue and scenes"));
    });
}

#[test]
fn the_page_stays_where_it_was_scrolled_to() {
    let fixture = Fixture::new("detach-scroll");
    with_windows(&fixture, true, |w| {
        w.send(Msg::Do(Cmd::Guide));
        w.follow("../language.md");
        w.send(Msg::TabPulled(1));
        let top = w.picture(2);
        w.click(2, AS_A_TAB);
        w.follow("#sound");
        w.picture(MAIN);
        w.send(Msg::Do(Cmd::DetachTab));
        let far = w.picture(3);
        save(&far, "guide-window-scrolled");
        assert!(far.pixels() != top.pixels(), "not at the top again");
        // F1 brings up a new window at the same place.
        w.send(Msg::Do(Cmd::Guide));
        assert_eq!(w.backend.window_count(), 2);
        assert!(w.picture(4).pixels() == far.pixels());
        // Scrolled down from there, to a tab and to a window again.
        let wheel = Event::MouseWheel {
            x: 500,
            y: 400,
            delta: -120,
            horizontal: false,
            modifiers: Modifiers::NONE,
        };
        w.backend.inject(WindowId::from_raw(4), wheel);
        let further = w.picture(4);
        save(&further, "guide-window-further");
        assert!(further.pixels() != far.pixels());
        w.send(Msg::Do(Cmd::Guide));
        assert!(w.picture(5).pixels() == further.pixels());
        w.click(5, AS_A_TAB);
        let tab = w.picture(MAIN);
        save(&tab, "guide-tab-further");
        w.send(Msg::Do(Cmd::CloseTab));
        w.send(Msg::Do(Cmd::Guide));
        assert!(w.picture(MAIN).pixels() == tab.pixels());
    });
}

#[test]
fn without_a_project_the_start_page_comes_back_behind_the_window() {
    let fixture = Fixture::new("detach-start");
    with_windows(&fixture, false, |w| {
        w.send(Msg::Do(Cmd::Guide));
        w.send(Msg::Do(Cmd::DetachTab));
        assert!(w.state().guide_detached && w.state().tabs.is_empty());
        save(&w.picture(MAIN), "guide-detached-start");
        // Ctrl+W closes the window; the guide then opens in a tab again.
        w.backend.inject(
            WindowId::from_raw(2),
            Event::KeyDown {
                key: Key::W,
                modifiers: Modifiers {
                    ctrl: true,
                    ..Modifiers::NONE
                },
                repeat: 1,
                system: false,
            },
        );
        w.pump();
        assert_eq!(w.backend.window_count(), 1);
        w.send(Msg::Do(Cmd::Guide));
        assert!(!w.state().guide_detached);
        assert_eq!(w.state().tabs.len(), 1);
    });
}

#[test]
fn a_form_stays_above_the_guide_that_comes_back() {
    for project in [true, false] {
        let fixture = Fixture::new("detach-form");
        with_windows(&fixture, project, move |w| {
            w.send(Msg::Do(Cmd::Guide));
            w.send(Msg::Guide(GuideMsg::Move));
            w.send(Msg::Do(Cmd::ShowExplorer));
            w.send(Msg::Do(Cmd::NewProject));
            let before = w.picture(MAIN);
            w.click(2, AS_A_TAB);
            assert!(!w.state().guide_detached);
            let after = w.picture(MAIN);
            save(&after, &format!("guide-under-form-{project}"));
            // The form, without its rounded corners.
            for y in 330..620 {
                let row = (y * 1440 + 490) * 4..(y * 1440 + 950) * 4;
                assert!(
                    before.pixels()[row.clone()] == after.pixels()[row],
                    "row {y}"
                );
            }
        });
    }
}

#[test]
fn a_keyword_is_shown_in_the_window_of_the_guide() {
    let fixture = Fixture::new("detach-keyword");
    with_windows(&fixture, true, |w| {
        w.send(Msg::Do(Cmd::Guide));
        w.send(Msg::Do(Cmd::DetachTab));
        assert!(w.state().guide_detached);
        for letter in "loop".chars() {
            w.backend
                .inject(WindowId::from_raw(MAIN), Event::Char(letter));
        }
        w.pump();
        w.send(Msg::Do(Cmd::Definition));
        w.send(Msg::Tick);
        assert_eq!(w.state().guide.as_deref(), Some("Keywords"));
        // Still one window, in front as it is new, and no tab.
        assert_eq!((w.backend.window_count(), w.state().tabs.len()), (2, 1));
        save(&w.picture(3), "jump-keyword-window");
    });
}
