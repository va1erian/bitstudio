//! The guide, in a tab or in a window of its own.

mod reader;
mod window;

pub use reader::GuideMsg;
pub use window::GuideNews;

use super::msg::Msg;
use super::state::Studio;
use super::tab::{Page, title};
use crate::model::guide;
use reader::{Place, Reader};
use std::cell::RefCell;
use std::rc::Rc;
use window::WindowMsg;
use xui::Theme;
use xui::app::WindowHandle;

/// The guide's name among the open files, which no file can have.
pub(super) const TAB: &str = "//Guide";

/// The guide of a tab.
pub(super) type GuidePage = Reader<Msg>;

/// Where the guide was left, and its window if it has one.
#[derive(Default)]
pub(super) struct Guide {
    place: Rc<RefCell<Place>>,
    window: Option<WindowHandle<WindowMsg>>,
}

impl Guide {
    fn window(&self) -> Option<&WindowHandle<WindowMsg>> {
        self.window.as_ref().filter(|window| window.is_open())
    }

    /// The window has a theme of its own, which follows the main one's.
    pub(super) fn set_theme(&self, theme: Theme) {
        if let Some(window) = self.window() {
            window.send(WindowMsg::Theme(theme));
        }
    }
}

impl Studio {
    /// Shows the guide where it was left, also without a project.
    pub(super) fn open_guide(&mut self) {
        if let Some(index) = self.guide_tab() {
            self.select_tab(index);
        } else if let Some(window) = self.guide.window() {
            // Nothing can bring a window to the front, but a new one is there.
            window.send(WindowMsg::Reopen);
        } else {
            self.show_guide_tab();
        }
    }

    /// Shows a heading of a page of the guide, wherever the guide is.
    pub(super) fn open_guide_at(&mut self, page: &'static guide::Page, heading: String) {
        let message = GuideMsg::Open(page, heading);
        if self.guide_tab().is_none()
            && let Some(window) = self.guide.window()
        {
            // The new window opens where this one is then.
            window.send(WindowMsg::Reader(message));
            window.send(WindowMsg::Reopen);
            return;
        }
        self.open_guide();
        self.guide_message(message);
    }

    fn guide_tab(&self) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.guide().is_some())
    }

    fn show_guide_tab(&mut self) {
        if self.project.is_none() {
            self.show_workbench(true);
        }
        let page = GuidePage::new(Rc::clone(&self.guide.place));
        let layout = page.layout("Detach", Msg::Guide);
        let id = self.new_tab_id();
        let added = self.add_tab(id, title(TAB, false), layout, || {
            page.fill();
            Page::Guide(page)
        });
        if let Err(error) = added {
            self.log(format!("cannot show the guide: {error}"));
        }
    }

    fn show_guide_window(&mut self) {
        match window::open(&self.ui, Rc::clone(&self.guide.place)) {
            Ok(window) => self.guide.window = Some(window),
            Err(error) => self.log(format!("cannot open a window for the guide: {error}")),
        }
    }

    /// Moves the guide from its tab at `index` to a window.
    pub(super) fn detach_guide(&mut self, index: usize) {
        let Some(page) = self.tabs.get(index).and_then(|tab| tab.guide()) else {
            return;
        };
        page.remember();
        self.show_guide_window();
        if self.guide.window().is_some() {
            self.close_tab(index);
        } else if let Some(page) = self.tabs[index].guide() {
            page.fill();
        }
    }

    pub(super) fn guide_message(&mut self, message: GuideMsg) {
        let Some(index) = self.guide_tab() else {
            return;
        };
        if message == GuideMsg::Move {
            self.detach_guide(index);
        } else if let Some(Err(problem)) = self.tabs[index].guide().map(|g| g.update(message)) {
            self.say(&problem);
        }
    }

    pub(super) fn guide_news(&mut self, news: GuideNews) {
        match news {
            GuideNews::Attach => {
                self.guide.window = None;
                self.open_guide();
            }
            GuideNews::Reopen => self.show_guide_window(),
            GuideNews::Problem(problem) => self.say(&problem),
        }
    }

    /// The title of the guide's page, while the guide is open.
    pub(super) fn guide_shown(&self) -> Option<String> {
        let open = self.guide_tab().is_some() || self.guide.window().is_some();
        open.then(|| self.guide.place.borrow().title().to_owned())
    }

    /// Whether the guide has a window of its own.
    pub(super) fn guide_detached(&self) -> bool {
        self.guide.window().is_some()
    }
}
