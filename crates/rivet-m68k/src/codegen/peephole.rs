//! Leaves out loads and tests whose result the last instruction left behind.

/// What the last instruction left behind.
#[derive(Default)]
pub(super) struct Peephole {
    stored: Option<Stored>,
    tested: Option<Tested>,
}

/// A data register is also at a fixed address.
struct Stored {
    size: &'static str,
    register: String,
    address: String,
}

/// The condition codes are those of `tst` on a data register.
struct Tested {
    register: String,
    /// The size of the test, or both when the upper byte is zero.
    sizes: &'static str,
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

/// The test that `text` makes superfluous. MOVE, AND, OR and EOR set N and Z
/// from the result and clear V and C, as TST does (M68000 Programmer's
/// Reference Manual, "Condition Codes" of each instruction).
fn tested(text: &str) -> Option<Tested> {
    let (name, operands) = text.split_once(' ')?;
    let (operation, size) = name.split_once('.')?;
    let (source, target) = operands.rsplit_once(',')?;
    if !is_data_register(target)
        || !matches!(
            operation,
            "move" | "and" | "andi" | "or" | "ori" | "eor" | "eori"
        )
    {
        return None;
    }
    let sizes = match size {
        "b" => "b",
        // Bytes are only tested for zero, never for a sign.
        "w" if operation == "andi" && source == "#$ff" => "bw",
        "w" => "w",
        "l" => "l",
        _ => return None,
    };
    Some(Tested {
        register: target.to_owned(),
        sizes,
    })
}

impl Peephole {
    /// A label may be reached from elsewhere.
    pub fn forget(&mut self) {
        *self = Peephole::default();
    }

    /// The instruction to emit in place of `text`, if any is needed.
    pub fn filter(&mut self, text: String) -> Option<String> {
        if self.is_tested(&text) {
            return None;
        }
        let text = self.forward(text)?;
        self.tested = tested(&text);
        Some(text)
    }

    /// Whether `text` tests what the last instruction already did.
    fn is_tested(&self, text: &str) -> bool {
        let Some((size, register)) = text.strip_prefix("tst.").and_then(|t| t.split_once(' '))
        else {
            return false;
        };
        let known = self.tested.as_ref();
        known.is_some_and(|known| known.register == register && known.sizes.contains(size))
    }

    /// Takes a value from the register that was just stored, instead of
    /// loading it back. Both moves set the condition codes from the same
    /// value, so dropping or shortening the load changes nothing.
    fn forward(&mut self, text: String) -> Option<String> {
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
