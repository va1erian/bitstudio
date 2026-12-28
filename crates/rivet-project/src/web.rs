//! Games as one web page: the player page with the game inside.

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use std::io;
use std::path::{Path, PathBuf};

/// The file name of the page that exported web games are made of.
pub const WEB_PLAYER: &str = "rivet-player.html";

/// Where the game goes in the page.
const PLACE: &str = r#"id="game"></script>"#;
const TITLE: &str = "<title>Rivet</title>";

/// Makes a web page out of the `.rvx` game saved at `game`: the page at
/// `player` with the game inside, next to the game. It needs no other files
/// and no server. Returns its path.
///
/// # Errors
///
/// When a file cannot be read or written, or `player` is not the player page.
pub fn export_page(player: &Path, game: &Path, title: &str) -> io::Result<PathBuf> {
    let page = rivet_files::fs::read_to_string(player)?;
    let page = fill(&page, &rivet_files::fs::read(game)?, title)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "it is not the player page"))?;
    let path = game.with_extension("html");
    rivet_files::fs::write(&path, page)?;
    Ok(path)
}

fn fill(page: &str, game: &[u8], title: &str) -> Option<String> {
    let (start, end) = page.split_once(PLACE)?;
    let (head, body) = start.split_once(TITLE)?;
    let title = escape(title);
    let game = BASE64_STANDARD.encode(game);
    Some(format!(
        "{head}<title>{title}</title>{body}id=\"game\">{game}</script>{end}"
    ))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_and_its_title_go_into_the_page() {
        let page = include_str!("../../rivet-web/page/index.html");
        let filled = fill(page, b"\x01game", "Cats & <Dogs>").expect("a page");
        assert!(filled.contains("<title>Cats &amp; &lt;Dogs></title>"));
        assert!(filled.contains(r#"id="game">AWdhbWU=</script>"#));
        assert_eq!(filled.lines().count(), page.lines().count());
    }

    #[test]
    fn other_pages_are_refused() {
        assert_eq!(fill("<html>", b"", ""), None);
    }
}
