//! What a program asks for and does not get.

/// Something that a program asked for in a frame and does without. Whoever makes a game
/// should hear of it, as nothing else about the picture says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lack {
    /// The light of a lamp, as there were [`MOST_LAMPS`](super::MOST_LAMPS) already.
    Lamp,
    /// A movement that the figure which is to play it does not have.
    Movement,
}

impl Lack {
    /// All of them.
    pub const ALL: [Lack; 2] = [Lack::Lamp, Lack::Movement];

    /// Its number in [`HalOp::Lack`](crate::HalOp::Lack).
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// What such a number stands for, if anything.
    pub fn numbered(number: u8) -> Option<Lack> {
        Lack::ALL.get(usize::from(number)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_has_a_number_of_its_own() {
        for lack in Lack::ALL {
            assert_eq!(Lack::numbered(lack.number()), Some(lack));
        }
        assert_eq!(Lack::numbered(Lack::ALL.len() as u8), None);
    }
}
