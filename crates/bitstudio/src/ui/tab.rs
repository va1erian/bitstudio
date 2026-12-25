//! What a tab of the editors holds.

use super::guide::{self, GuidePage};
use super::msg::Msg;
use super::sound::Faces;
use crate::model::document::Document;
use bitstudio_editors::PictureTab;
use xui::arrange::Handle;
use xui_code_editor::Editor;

/// An open file.
pub struct Tab {
    pub(super) id: u64,
    pub(super) page: Page,
    /// The title the strip shows.
    pub(super) title: String,
}

/// The file of a tab and its editor.
pub(super) enum Page {
    Text(Box<TextPage>),
    Picture(PicturePage),
    Guide(GuidePage),
}

pub(super) struct TextPage {
    pub(super) document: Document,
    pub(super) editor: Handle<Editor<Msg>>,
    /// Only sound files have a Sound face.
    pub(super) faces: Option<Faces>,
}

pub(super) struct PicturePage {
    /// The file's path from the project's folder, with `/`.
    pub(super) name: String,
    pub(super) editor: Handle<PictureTab<Msg>>,
}

impl Tab {
    pub(super) fn name(&self) -> &str {
        match &self.page {
            Page::Text(text) => &text.document.name,
            Page::Picture(picture) => &picture.name,
            Page::Guide(_) => guide::TAB,
        }
    }

    /// Whether the editor has changes the file does not have.
    pub(super) fn dirty(&self) -> bool {
        match &self.page {
            Page::Text(text) => text.document.dirty(),
            Page::Picture(picture) => picture.editor.get().has_unsaved_changes(),
            Page::Guide(_) => false,
        }
    }

    pub(super) fn text(&self) -> Option<&TextPage> {
        match &self.page {
            Page::Text(text) => Some(text),
            Page::Picture(_) | Page::Guide(_) => None,
        }
    }

    pub(super) fn text_mut(&mut self) -> Option<&mut TextPage> {
        match &mut self.page {
            Page::Text(text) => Some(text),
            Page::Picture(_) | Page::Guide(_) => None,
        }
    }

    pub(super) fn picture(&self) -> Option<&PicturePage> {
        match &self.page {
            Page::Picture(picture) => Some(picture),
            Page::Text(_) | Page::Guide(_) => None,
        }
    }

    pub(super) fn guide(&self) -> Option<&GuidePage> {
        match &self.page {
            Page::Guide(guide) => Some(guide),
            Page::Text(_) | Page::Picture(_) => None,
        }
    }

    /// What the strip should show.
    pub(super) fn wanted_title(&self) -> String {
        title(self.name(), self.dirty())
    }
}

/// The strip's title for the file `name`: a dot marks unsaved changes.
pub(super) fn title(name: &str, dirty: bool) -> String {
    let label = name.rsplit('/').next().unwrap_or(name);
    let dot = if dirty { "● " } else { "" };
    format!("{dot}{label}")
}
