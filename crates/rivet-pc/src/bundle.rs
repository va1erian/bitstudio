//! Games as one executable file: the player program with an image behind it.
//!
//! Operating systems ignore what follows a program in its file, so the player
//! finds its game by reading its own file from the end: the image, its length
//! as a little-endian `u64`, then a marker.

const MARKER: &[u8; 8] = b"RVXGAME1";

/// The player program followed by a game.
pub fn attach(player: &[u8], image: &[u8]) -> Vec<u8> {
    let mut file = Vec::with_capacity(player.len() + image.len() + 16);
    // Exporting with an already exported game as player replaces its game.
    let player = split(player).map_or(player, |(player, _)| player);
    file.extend(player);
    file.extend(image);
    file.extend((image.len() as u64).to_le_bytes());
    file.extend(MARKER);
    file
}

/// The game behind a player program, if there is one.
pub fn attached(file: &[u8]) -> Option<&[u8]> {
    split(file).map(|(_, image)| image)
}

fn split(file: &[u8]) -> Option<(&[u8], &[u8])> {
    let file = file.strip_suffix(MARKER)?;
    let (rest, length) = file.split_last_chunk::<8>()?;
    let length = usize::try_from(u64::from_le_bytes(*length)).ok()?;
    let start = rest.len().checked_sub(length)?;
    Some(rest.split_at(start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_is_found_and_replaced() {
        let game = attach(b"player", b"one");
        assert_eq!(attached(&game), Some(&b"one"[..]));
        assert_eq!(attach(&game, b"two"), attach(b"player", b"two"));
        assert_eq!(attached(b"player"), None);
    }

    #[test]
    fn damaged_files_have_no_game() {
        let mut lies = vec![0xFF; 8];
        lies.extend(MARKER);
        assert_eq!(attached(&lies), None);
        assert_eq!(attached(MARKER), None);
    }
}
