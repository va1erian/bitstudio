//! What a tab of the editors holds.

use super::guide::{self, GuidePage};
use super::msg::Msg;
use super::sound::Faces;
use crate::model::document::Document;
use bitstudio_editors::EditorTab;
use bitstudio_sound::{Clip, WaveView};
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
    Asset(AssetPage),
    Wave(Box<WavePage>),
    Guide(GuidePage),
    Library(LibraryPage),
}

pub(super) struct TextPage {
    pub(super) document: Document,
    pub(super) editor: Handle<Editor<Msg>>,
    /// Only sound files have a Sound face.
    pub(super) faces: Option<Faces>,
}

/// A picture, map, level or mesh in its editor, or a figure that is shown.
pub(super) struct AssetPage {
    /// The file's path from the project's folder, with `/`.
    pub(super) name: String,
    pub(super) editor: Handle<EditorTab<Msg>>,
}

/// A recording, which is only looked at and heard.
pub(super) struct WavePage {
    /// The file's path from the project's folder, with `/`.
    pub(super) name: String,
    pub(super) view: WaveView<Msg>,
    pub(super) clip: Clip,
}

/// A source of the language, which is only read.
pub(super) struct LibraryPage {
    /// Its name among the open files, which no file can have.
    pub(super) name: String,
    pub(super) text: &'static str,
    pub(super) editor: Handle<Editor<Msg>>,
}

impl Tab {
    pub(super) fn name(&self) -> &str {
        match &self.page {
            Page::Text(text) => &text.document.name,
            Page::Asset(asset) => &asset.name,
            Page::Wave(wave) => &wave.name,
            Page::Guide(_) => guide::TAB,
            Page::Library(library) => &library.name,
        }
    }

    /// Whether the editor has changes the file does not have.
    pub(super) fn dirty(&self) -> bool {
        match &self.page {
            Page::Text(text) => text.document.dirty(),
            Page::Asset(asset) => asset.editor.get().has_unsaved_changes(),
            Page::Wave(_) | Page::Guide(_) | Page::Library(_) => false,
        }
    }

    /// Whether it is a picture with layers, which its file cannot keep.
    pub(super) fn layered(&self) -> bool {
        self.asset()
            .is_some_and(|asset| asset.editor.get().has_layers())
    }

    /// Takes up what is half done in the editor, so that [`dirty`](Tab::dirty) knows of it.
    pub(super) fn settle(&self) {
        if let Page::Asset(asset) = &self.page {
            asset.editor.get().settle();
        }
    }

    pub(super) fn text(&self) -> Option<&TextPage> {
        match &self.page {
            Page::Text(text) => Some(text),
            Page::Asset(_) | Page::Wave(_) | Page::Guide(_) | Page::Library(_) => None,
        }
    }

    pub(super) fn text_mut(&mut self) -> Option<&mut TextPage> {
        match &mut self.page {
            Page::Text(text) => Some(text),
            Page::Asset(_) | Page::Wave(_) | Page::Guide(_) | Page::Library(_) => None,
        }
    }

    pub(super) fn asset(&self) -> Option<&AssetPage> {
        match &self.page {
            Page::Asset(asset) => Some(asset),
            Page::Text(_) | Page::Wave(_) | Page::Guide(_) | Page::Library(_) => None,
        }
    }

    pub(super) fn guide(&self) -> Option<&GuidePage> {
        match &self.page {
            Page::Guide(guide) => Some(guide),
            Page::Text(_) | Page::Asset(_) | Page::Wave(_) | Page::Library(_) => None,
        }
    }

    pub(super) fn library(&self) -> Option<&LibraryPage> {
        match &self.page {
            Page::Library(library) => Some(library),
            Page::Text(_) | Page::Asset(_) | Page::Wave(_) | Page::Guide(_) => None,
        }
    }

    /// The editor of a text or of a source of the language.
    pub(super) fn editor(&self) -> Option<&Handle<Editor<Msg>>> {
        match &self.page {
            Page::Text(text) => Some(&text.editor),
            Page::Library(library) => Some(&library.editor),
            Page::Asset(_) | Page::Wave(_) | Page::Guide(_) => None,
        }
    }

    /// The name a renamed file is followed by. That of an asset has to be
    /// closed first, and the others are of no file.
    pub(super) fn movable_name(&mut self) -> Option<&mut String> {
        match &mut self.page {
            Page::Text(text) => Some(&mut text.document.name),
            Page::Wave(wave) => Some(&mut wave.name),
            Page::Asset(_) | Page::Guide(_) | Page::Library(_) => None,
        }
    }

    /// What the strip should show.
    pub(super) fn wanted_title(&self) -> String {
        title(self.name(), self.dirty())
    }
}

/// The strip's title for the file `name`: a dot marks unsaved changes. What is
/// not a file of the project has a name that begins with `//`, and is whole.
pub(super) fn title(name: &str, dirty: bool) -> String {
    let file = || name.rsplit('/').next().unwrap_or(name);
    let label = name.strip_prefix("//").unwrap_or_else(file);
    let dot = if dirty { "● " } else { "" };
    format!("{dot}{label}")
}
