//! The guide itself: its contents, the page chosen there, and turning pages.
//! It is the same in a tab and in a window, whose messages differ.

use crate::model::guide::{Destination, Page, SECTIONS, follow};
use crate::model::highlight::RivetHighlighter;
use crate::ui::msg::Cmd;
use crate::ui::projects::open_outside;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use xui::arrange::{Handle, Layout, LayoutExt, build, button, column, row, split, tree_view};
use xui::backend::WidgetId;
use xui::geometry::Rect;
use xui::widget::{TreeRow, TreeView};
use xui_markdown::{BlockKind, Document, MarkdownView};

/// What was clicked in the guide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuideMsg {
    /// A row of the contents.
    Row(usize),
    /// A link on the page, as it is written there.
    Link(String),
    /// Return to the page before.
    Back,
    /// Turn to a heading of a page.
    Open(&'static Page, String),
    /// Go from the tab to a window, or from there to a tab.
    Move,
    /// A page was drawn for the first time.
    Drawn,
}

/// A page, and how far down it the reader is: below which heading, as a tab and
/// a window have lines of different lengths, and by how many pixels.
struct Spot {
    page: &'static Page,
    heading: Option<String>,
    below: f32,
}

impl Spot {
    fn new(page: &'static Page, heading: Option<String>) -> Spot {
        Spot {
            page,
            heading,
            below: 0.0,
        }
    }
}

/// Where the reader is, and was before.
pub(super) struct Place {
    now: Spot,
    before: Vec<Spot>,
}

impl Place {
    pub(super) fn title(&self) -> &'static str {
        self.now.page.title
    }
}

impl Default for Place {
    fn default() -> Place {
        Place {
            now: Spot::new(&SECTIONS[0].pages[0], None),
            before: Vec::new(),
        }
    }
}

/// The widgets of the guide, in an app with the messages `M`.
pub(in crate::ui) struct Reader<M: 'static> {
    /// Outlives the widgets, so that a guide opened again goes on there.
    place: Rc<RefCell<Place>>,
    contents: Handle<TreeView<M>>,
    view: Handle<MarkdownView<M>>,
    /// Whether the page is where the reader left it. Lines have no height until
    /// they are drawn, so until then it is only at the heading.
    settled: Rc<Cell<bool>>,
}

impl<M: 'static> Reader<M> {
    pub(super) fn new(place: Rc<RefCell<Place>>) -> Reader<M> {
        Reader {
            place,
            contents: Handle::new(),
            view: Handle::new(),
            settled: Rc::default(),
        }
    }

    /// The widgets to mount. `mover` is what the button that sends
    /// [`GuideMsg::Move`] says. Call [`Reader::fill`] once they are there.
    pub(super) fn layout(&self, mover: &str, wrap: fn(GuideMsg) -> M) -> Layout<M> {
        let contents = column().children((
            row().padding(4).gap(4).children((
                button("Back").on_click_with(move || Some(wrap(GuideMsg::Back))),
                button(mover).on_click_with(move || Some(wrap(GuideMsg::Move))),
            )),
            tree_view()
                .on_select(move |row| wrap(GuideMsg::Row(row)))
                .bind(&self.contents)
                .fill(1),
        ));
        let settled = Rc::clone(&self.settled);
        let page = build(move |ui| {
            Ok(MarkdownView::new(ui, Rect::default())?
                .highlighter(RivetHighlighter)
                .on_painted(move || (!settled.get()).then(|| wrap(GuideMsg::Drawn)))
                .on_link(move |href| Some(wrap(GuideMsg::Link(href.to_owned())))))
        });
        let page = column().child(page.bind(&self.view).fill(1));
        column().child(split(contents, page).position(180).min(120, 200).fill(1))
    }

    /// Shows the contents and the page the reader was at.
    pub(super) fn fill(&self) {
        let rows: Vec<TreeRow> = rows()
            .map(|row| match row {
                Row::Section(title) => TreeRow::new(title, 0).expandable(true).expanded(true),
                Row::Page(page) => TreeRow::new(page.title, 1),
            })
            .collect();
        self.contents.get().refresh_rows(&rows);
        self.show();
    }

    pub(in crate::ui) fn id(&self) -> WidgetId {
        self.view.get().id()
    }

    pub(in crate::ui) fn focus(&self) {
        self.view.get().focus();
    }

    /// Does what makes sense of the Edit menu in a text that is only read.
    pub(in crate::ui) fn edit(&self, command: Cmd) {
        match command {
            Cmd::Copy => {
                self.view.get().copy();
            }
            Cmd::SelectAll => self.view.get().select_all(),
            _ => {}
        }
    }

    /// Notes how far down the page is, before it goes. The view is somewhere
    /// else afterwards, which a second call does not note.
    pub(in crate::ui) fn remember(&self) {
        if !self.settled.get() {
            return;
        }
        let view = self.view.get();
        let scroll = view.scroll();
        let mut place = self.place.borrow_mut();
        // From the last heading up: the view measures what it scrolls to, and
        // so never moves what is above the place that is looked for.
        let mut headings = headings(&view.current_document()).into_iter().rev();
        place.now.heading = headings.find(|slug| {
            view.scroll_to_anchor(slug);
            view.scroll() <= scroll
        });
        place.now.below = match place.now.heading {
            Some(_) => scroll - view.scroll(),
            None => 0.0,
        };
        self.settled.set(false);
    }

    /// Turns to a page or opens the web browser. Moving the guide is up to
    /// whoever holds it.
    ///
    /// # Errors
    ///
    /// Why there is no web browser, for people.
    pub(super) fn update(&self, message: GuideMsg) -> Result<(), String> {
        match message {
            GuideMsg::Row(row) => {
                if let Some(Row::Page(page)) = rows().nth(row) {
                    self.turn_to(page, None);
                }
            }
            GuideMsg::Link(href) => {
                let page = self.place.borrow().now.page;
                match follow(page, &href) {
                    Destination::Page(page, heading) => self.turn_to(page, heading),
                    Destination::Web(address) => open_outside(&address)?,
                }
            }
            GuideMsg::Back => {
                let before = self.place.borrow_mut().before.pop();
                if let Some(spot) = before {
                    self.place.borrow_mut().now = spot;
                    self.show();
                }
            }
            GuideMsg::Open(page, heading) => self.turn_to(page, Some(heading)),
            GuideMsg::Drawn => self.settle(),
            GuideMsg::Move => {}
        }
        Ok(())
    }

    fn turn_to(&self, page: &'static Page, heading: Option<String>) {
        if page == self.place.borrow().now.page && heading.is_none() {
            // Selecting the row of the page that is shown changes nothing.
            return;
        }
        self.remember();
        let mut place = self.place.borrow_mut();
        let left = std::mem::replace(&mut place.now, Spot::new(page, heading));
        place.before.push(left);
        drop(place);
        self.show();
    }

    fn show(&self) {
        let place = self.place.borrow();
        let Spot { page, heading, .. } = &place.now;
        let view = self.view.get();
        self.settled.set(false);
        view.set_markdown(page.text);
        if let Some(heading) = heading {
            view.scroll_to_anchor(heading);
        }
        let row = rows().position(|row| matches!(row, Row::Page(p) if p == *page));
        self.contents.get().select(row);
    }

    fn settle(&self) {
        if !self.settled.replace(true) {
            let view = self.view.get();
            view.set_scroll(view.scroll() + self.place.borrow().now.below);
        }
    }
}

/// The names that links use for the headings of a page, from top to bottom. A
/// heading with the same text as an earlier one is left out.
fn headings(document: &Document) -> Vec<String> {
    let blocks = document.blocks().iter().enumerate();
    let headings = blocks.filter(|(_, block)| matches!(block.kind, BlockKind::Heading(_)));
    headings
        .filter_map(|(index, block)| {
            let slug = slug(document.block_text(block));
            (document.anchor(&slug) == Some(index)).then_some(slug)
        })
        .collect()
}

/// GitHub's name for a heading.
fn slug(text: &str) -> String {
    let letters = text.trim().chars().filter_map(|letter| match letter {
        ' ' => Some('-'),
        '-' | '_' => Some(letter),
        _ => letter.is_alphanumeric().then_some(letter),
    });
    letters.flat_map(char::to_lowercase).collect()
}

/// A row of the contents.
enum Row {
    Section(&'static str),
    Page(&'static Page),
}

fn rows() -> impl Iterator<Item = Row> {
    SECTIONS.iter().flat_map(|section| {
        let pages = section.pages.iter().map(Row::Page);
        std::iter::once(Row::Section(section.title)).chain(pages)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::guide::pages;

    #[test]
    fn the_headings_of_every_page_are_found() {
        for page in pages() {
            let document = Document::parse(page.text);
            let blocks = document.blocks().iter();
            let all = blocks.filter(|block| matches!(block.kind, BlockKind::Heading(_)));
            assert_eq!(headings(&document).len(), all.count(), "{}", page.path);
        }
    }
}
