//! The memory card of a PlayStation, as a file: its 128 KiB as they are, which other
//! emulators read too (psx-spx `controllersandmemorycards.md`, "Raw Memory Card Images").

/// What a card holds.
const BYTES: usize = 0x2_0000;
/// The sectors of a card.
const SECTOR: usize = 128;

/// A card, and whether it has changed since it was last taken.
pub(crate) struct Card {
    bytes: Vec<u8>,
    changed: bool,
}

impl Default for Card {
    fn default() -> Card {
        Card {
            bytes: formatted(),
            changed: false,
        }
    }
}

impl Card {
    /// A card with `bytes` on it; a new one if they are not as many as a card has.
    pub fn holding(bytes: &[u8]) -> Card {
        let mut card = Card::default();
        if bytes.len() == BYTES {
            card.bytes.copy_from_slice(bytes);
        }
        card
    }

    /// What the core needs of it.
    pub fn image(&self) -> Box<[u8; BYTES]> {
        let mut image = Box::new([0; BYTES]);
        image.copy_from_slice(&self.bytes);
        image
    }

    /// Takes over what is on the card now. Games write to one that they only look at, but
    /// what was there before, and that is no change.
    pub fn write(&mut self, bytes: &[u8]) {
        if self.bytes != bytes {
            self.bytes.clear();
            self.bytes.extend_from_slice(bytes);
            self.changed = true;
        }
    }

    /// The bytes, if they changed since the last call.
    pub fn take(&mut self) -> Option<Vec<u8>> {
        std::mem::take(&mut self.changed).then(|| self.bytes.clone())
    }
}

/// A card without files, as the menu of the console leaves it (the same document, "Memory
/// Card Data Format").
fn formatted() -> Vec<u8> {
    let mut bytes = vec![0; BYTES];
    let sectors = bytes.as_chunks_mut::<SECTOR>().0;
    for (number, sector) in sectors.iter_mut().enumerate().take(64) {
        match number {
            0 | 63 => sector[..2].copy_from_slice(b"MC"),
            1..=15 => {
                sector[0] = 0xA0;
                sector[8..10].fill(0xFF);
            }
            // Where the numbers of broken sectors would be.
            16..=35 => sector[..4].fill(0xFF),
            _ => {
                sector.fill(0xFF);
                continue;
            }
        }
        sector[SECTOR - 1] = sector.iter().fold(0, |sum, byte| sum ^ byte);
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_card_is_formatted() {
        let card = Card::holding(b"too short").image();
        assert_eq!((card[0], card[1], card[127]), (b'M', b'C', 0x0E));
        assert_eq!((card[128], card[255]), (0xA0, 0xA0));
        assert_eq!(card[63 * 128..64 * 128], card[..128]);
    }

    #[test]
    fn only_a_change_is_taken_and_only_once() {
        let mut card = Card::default();
        let mut bytes = card.image().to_vec();
        card.write(&bytes);
        assert_eq!(card.take(), None);
        bytes[0x2000] = 1;
        card.write(&bytes);
        assert_eq!(card.take().as_deref(), Some(&bytes[..]));
        assert_eq!(card.take(), None);
        assert_eq!(Card::holding(&bytes).image()[..], bytes);
    }
}
