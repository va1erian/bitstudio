//! The guide in a window of its own.

use super::reader::{GuideMsg, Place, Reader};
use crate::ui::msg::Msg;
use std::cell::RefCell;
use std::rc::Rc;
use xui::app::WindowHandle;
use xui::backend::{PlatformSpec, Result};
use xui::message::Key;
use xui::{App, Dip, Theme, Ui};

/// What the window of the guide tells the main one.
#[derive(Clone, Debug)]
pub enum GuideNews {
    /// The reader wants the guide in a tab. The window is closing.
    Attach,
    /// The guide was asked for: a new window, which will be in front. This one
    /// is closing.
    Reopen,
    /// Something did not work.
    Problem(String),
}

#[derive(Clone, Debug)]
pub(super) enum WindowMsg {
    Reader(GuideMsg),
    Theme(Theme),
    Reopen,
    Close,
}

struct GuideWindow {
    /// None if the widgets could not be made; the window is then closed.
    reader: Option<Reader<WindowMsg>>,
    main: Ui<Msg>,
}

impl App for GuideWindow {
    type Msg = WindowMsg;

    fn update(&mut self, message: WindowMsg, ui: &mut Ui<WindowMsg>) {
        let Some(reader) = &self.reader else { return };
        match message {
            WindowMsg::Theme(theme) => ui.set_theme(theme),
            WindowMsg::Close => close(reader, ui),
            WindowMsg::Reopen => {
                close(reader, ui);
                self.main.emit(Msg::GuideNews(GuideNews::Reopen));
            }
            WindowMsg::Reader(GuideMsg::Move) => {
                close(reader, ui);
                self.main.emit(Msg::GuideNews(GuideNews::Attach));
            }
            WindowMsg::Reader(message) => {
                if let Err(problem) = reader.update(message) {
                    self.main.emit(Msg::GuideNews(GuideNews::Problem(problem)));
                }
            }
        }
    }
}

fn close(reader: &Reader<WindowMsg>, ui: &Ui<WindowMsg>) {
    reader.remember();
    ui.close();
}

/// Opens the window.
pub(super) fn open(ui: &Ui<Msg>, place: Rc<RefCell<Place>>) -> Result<WindowHandle<WindowMsg>> {
    let spec = PlatformSpec::new("Guide - BitStudio").size(Dip(820.0), Dip(860.0));
    let main = ui.clone();
    let mut mounted = Ok(());
    let window = ui.open_window(spec, |child| {
        let reader = Reader::new(place);
        mounted = mount(child, &reader);
        GuideWindow {
            reader: mounted.is_ok().then_some(reader),
            main,
        }
    })?;
    if let Err(error) = mounted {
        window.close();
        return Err(error);
    }
    Ok(window)
}

fn mount(ui: &Ui<WindowMsg>, reader: &Reader<WindowMsg>) -> Result<()> {
    ui.root(reader.layout("As a tab", WindowMsg::Reader))?;
    reader.fill();
    reader.focus();
    ui.on_close(|| Some(WindowMsg::Close));
    ui.on_key(|key, modifiers| {
        (key == Key::W && modifiers.ctrl && !modifiers.alt).then_some(WindowMsg::Close)
    });
    Ok(())
}
