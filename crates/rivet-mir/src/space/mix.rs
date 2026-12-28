//! Ways to look through something.

/// How something is mixed with what is behind it, which is what was drawn before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Mix {
    /// Half of it, and half of what is behind.
    Half,
    /// All of it, added to what is behind.
    Add,
}

impl Mix {
    /// All of them.
    pub const ALL: [Mix; 2] = [Mix::Half, Mix::Add];

    /// What it is called in files and programs.
    pub const fn name(self) -> &'static str {
        match self {
            Mix::Half => "half",
            Mix::Add => "add",
        }
    }

    /// The one with this name.
    pub fn named(name: &str) -> Option<Mix> {
        Mix::ALL.into_iter().find(|mix| mix.name() == name)
    }

    /// Its number in [`HalOp::Picture`](crate::HalOp::Picture): 0 stands for none.
    pub fn number(mix: Option<Mix>) -> u8 {
        mix.map_or(0, |mix| mix as u8 + 1)
    }

    /// What such a number stands for, if anything.
    pub fn numbered(number: u8) -> Option<Option<Mix>> {
        match number {
            0 => Some(None),
            _ => Mix::ALL.get(usize::from(number) - 1).copied().map(Some),
        }
    }
}
