//! Forwards a value just stored to memory, instead of loading it back.

/// The last instruction, if it stored a data register to a fixed address.
#[derive(Default)]
pub(super) struct Peephole {
    stored: Option<Stored>,
}

struct Stored {
    size: &'static str,
    register: String,
    address: String,
}

/// Splits `move.S source,target`.
fn as_move(text: &str) -> Option<(&'static str, &str, &str)> {
    let (size, rest) = if let Some(rest) = text.strip_prefix("move.w ") {
        ("w", rest)
    } else {
        ("l", text.strip_prefix("move.l ")?)
    };
    let (source, target) = rest.split_once(',')?;
    Some((size, source, target))
}

fn is_data_register(text: &str) -> bool {
    text.len() == 2 && text.starts_with('d')
}

impl Peephole {
    /// A label may be reached from elsewhere.
    pub fn forget(&mut self) {
        self.stored = None;
    }

    /// The instruction to emit in place of `text`, if any is needed. Both
    /// moves set the condition codes from the same value, so dropping or
    /// shortening the load changes nothing.
    pub fn filter(&mut self, text: String) -> Option<String> {
        let stored = self.stored.take();
        let Some((size, source, target)) = as_move(&text) else {
            return Some(text);
        };
        if let Some(stored) = stored
            && stored.size == size
            && stored.address == source
            && is_data_register(target)
        {
            return (stored.register != target)
                .then(|| format!("move.{size} {},{target}", stored.register));
        }
        if is_data_register(source) && target.starts_with("($") {
            self.stored = Some(Stored {
                size,
                register: source.to_string(),
                address: target.to_string(),
            });
        }
        Some(text)
    }
}
