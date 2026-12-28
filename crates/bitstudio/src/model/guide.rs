//! The guide: Markdown files of the repository's `docs` folder, built into the
//! program, and where the links between them lead.

/// The files on the project's site that are not part of the guide.
const SOURCES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/main/");

/// One page.
#[derive(Debug, PartialEq, Eq)]
pub struct Page {
    /// Its name in the contents.
    pub title: &'static str,
    /// Its file, from the repository's root.
    pub path: &'static str,
    /// The Markdown.
    pub text: &'static str,
}

/// Pages under one heading of the contents.
#[derive(Debug)]
pub struct Section {
    /// The heading.
    pub title: &'static str,
    /// The pages, in reading order.
    pub pages: &'static [Page],
}

macro_rules! pages {
    ($($path:literal: $title:literal),* $(,)?) => {
        &[$(Page {
            title: $title,
            path: concat!("docs/", $path),
            text: include_str!(concat!("../../../../docs/", $path)),
        }),*]
    };
}

/// The contents. The first page is the one the guide opens with.
pub const SECTIONS: &[Section] = &[
    Section {
        title: "Guide",
        pages: pages![
            "guide/index.md": "Welcome",
            "guide/first-game.md": "Your first game",
            "guide/first-3d-game.md": "Your first 3D game",
            "guide/figures.md": "Figures from Blender",
            "guide/entities.md": "Entities and systems",
            "guide/events-and-scripts.md": "Events and scripts",
            "guide/pictures.md": "Pictures and maps",
            "guide/effects.md": "Effects",
            "guide/sound.md": "Sound and music",
            "guide/machines.md": "Three machines",
            "guide/ide.md": "Working in BitStudio",
            "guide/checking.md": "Checking",
            "guide/debugging.md": "Debugging",
            "guide/testing.md": "Testing",
        ],
    },
    Section {
        title: "Cookbook",
        pages: pages![
            "cookbook/index.md": "About the recipes",
            "cookbook/collisions.md": "Collisions",
            "cookbook/platformer.md": "Walls and jumping",
            "cookbook/events.md": "Events",
            "cookbook/scripts.md": "Dialogue and scenes",
            "cookbook/modes.md": "Game modes",
            "cookbook/saving.md": "Saving a game",
            "cookbook/shooting.md": "Shooting and waves",
            "cookbook/camera.md": "Camera and scrolling",
        ],
    },
    Section {
        title: "Reference",
        pages: pages![
            "language.md": "The Rivet language",
            "keywords.md": "Keywords",
        ],
    },
];

/// Every page, in reading order.
pub fn pages() -> impl Iterator<Item = &'static Page> {
    SECTIONS.iter().flat_map(|section| section.pages)
}

/// Where a link leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Destination {
    /// A page of the guide, and the heading on it.
    Page(&'static Page, Option<String>),
    /// An address for the web browser.
    Web(String),
}

/// Where the link `href` on `page` leads.
pub fn follow(page: &Page, href: &str) -> Destination {
    if href.starts_with("https://") {
        return Destination::Web(href.to_owned());
    }
    let (file, heading) = match href.split_once('#') {
        Some((file, heading)) => (file, Some(heading.to_owned())),
        None => (href, None),
    };
    let path = beside(page.path, file);
    match pages().find(|page| page.path == path) {
        Some(page) => Destination::Page(page, heading),
        None => Destination::Web(format!("{SOURCES}{path}")),
    }
}

/// The path `file` means in the file at `from`.
fn beside(from: &str, file: &str) -> String {
    if file.is_empty() {
        return from.to_owned();
    }
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in file.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            name => parts.push(name),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use xui_markdown::Document;

    /// Every link destination of `text`, code left out.
    fn links(text: &str) -> Vec<String> {
        let mut found = Vec::new();
        for (index, part) in text.split("```").enumerate() {
            if index % 2 == 0 {
                let starts = part.split("](").skip(1);
                found.extend(starts.filter_map(|s| Some(s.split_once(')')?.0.to_owned())));
            }
        }
        found
    }

    #[test]
    fn every_link_leads_somewhere() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for page in pages() {
            for href in links(page.text) {
                match follow(page, &href) {
                    Destination::Page(to, Some(heading)) => assert!(
                        Document::parse(to.text).anchor(&heading).is_some(),
                        "{}: no heading for {href}",
                        page.path
                    ),
                    Destination::Page(_, None) => {}
                    Destination::Web(address) => {
                        if let Some(file) = address.strip_prefix(SOURCES) {
                            assert!(root.join(file).exists(), "{}: no {file}", page.path);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_page_of_the_guide_is_listed_and_starts_with_a_heading() {
        let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
        for folder in ["guide", "cookbook"] {
            for file in std::fs::read_dir(docs.join(folder)).unwrap() {
                let name = file.unwrap().file_name().into_string().unwrap();
                let path = format!("docs/{folder}/{name}");
                assert!(pages().any(|page| page.path == path), "{path}");
            }
        }
        for page in pages() {
            assert!(page.text.starts_with("# "), "{}", page.path);
            assert!(!page.text.contains("!["), "{}: no pictures", page.path);
        }
    }

    #[test]
    fn links_are_relative_to_their_page() {
        let page = pages().find(|p| p.path == "docs/guide/index.md").unwrap();
        let path = |href: &str| match follow(page, href) {
            Destination::Page(page, heading) => (page.path.to_owned(), heading),
            Destination::Web(address) => (address, None),
        };
        assert_eq!(
            path("../language.md#assets"),
            ("docs/language.md".to_owned(), Some("assets".to_owned()))
        );
        assert_eq!(path("ide.md").0, "docs/guide/ide.md");
        let example = path("../../examples/bricks").0;
        assert_eq!(example, format!("{SOURCES}examples/bricks"));
        assert_eq!(path("https://example.org/").0, "https://example.org/");
    }
}
