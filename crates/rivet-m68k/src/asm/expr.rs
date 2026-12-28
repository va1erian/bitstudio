//! Constant expressions: numbers, symbols, `*` (here) and C-like operators.

use super::Context;

struct Parser<'a, 'c> {
    text: &'a [u8],
    at: usize,
    context: &'a Context<'c>,
    undefined: Option<String>,
}

/// The value of a number that stands alone, as nearly all of a table do: those need no
/// walk down the levels of operators, which took a third of the time to build a large game.
fn literal(text: &str) -> Option<i64> {
    let (digits, radix) = match text.strip_prefix('$') {
        Some(digits) => (digits, 16),
        None => (text, 10),
    };
    // `from_str_radix` takes a sign too, which is an operator here.
    let plain = digits.bytes().all(|c| c.is_ascii_hexdigit());
    plain.then(|| i64::from_str_radix(digits, radix).ok())?
}

/// Evaluates `text`. `None` when it names a symbol that is not defined yet,
/// which is an error in the last pass.
pub(super) fn value(text: &str, context: &Context<'_>) -> Result<Option<i64>, String> {
    if let Some(value) = literal(text) {
        return Ok(Some(value));
    }
    let mut parser = Parser {
        text: text.as_bytes(),
        at: 0,
        context,
        undefined: None,
    };
    let value = parser.binary(0)?;
    parser.skip();
    if parser.at != parser.text.len() {
        return Err(format!("unexpected text in `{text}`"));
    }
    match parser.undefined {
        Some(name) if context.strict => Err(format!("`{name}` is not defined")),
        Some(_) => Ok(None),
        None => Ok(Some(value)),
    }
}

/// Like [`value`], for places that need it at once (sizes).
pub(super) fn required(text: &str, context: &Context<'_>) -> Result<i64, String> {
    value(text, context)?.ok_or_else(|| format!("`{text}` must be defined before use"))
}

/// Binary operators from loosest to tightest.
const LEVELS: [&[&str]; 6] = [
    &["|"],
    &["^"],
    &["&"],
    &["<<", ">>"],
    &["+", "-"],
    &["*", "/"],
];

impl Parser<'_, '_> {
    fn skip(&mut self) {
        while self.text.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }

    fn eat(&mut self, token: &str) -> bool {
        self.skip();
        let found = self.text[self.at..].starts_with(token.as_bytes());
        if found {
            self.at += token.len();
        }
        found
    }

    fn binary(&mut self, level: usize) -> Result<i64, String> {
        let Some(operators) = LEVELS.get(level) else {
            return self.primary();
        };
        let mut left = self.binary(level + 1)?;
        'more: loop {
            for operator in *operators {
                if self.eat(operator) {
                    let right = self.binary(level + 1)?;
                    left = self.apply(operator, left, right)?;
                    continue 'more;
                }
            }
            return Ok(left);
        }
    }

    fn apply(&self, operator: &str, a: i64, b: i64) -> Result<i64, String> {
        Ok(match operator {
            "|" => a | b,
            "^" => a ^ b,
            "&" => a & b,
            "<<" => a.wrapping_shl(b as u32),
            ">>" => a.wrapping_shr(b as u32),
            "+" => a.wrapping_add(b),
            "-" => a.wrapping_sub(b),
            "*" => a.wrapping_mul(b),
            _ if b == 0 && self.undefined.is_some() => 0,
            _ => a.checked_div(b).ok_or("division by zero")?,
        })
    }

    fn primary(&mut self) -> Result<i64, String> {
        if self.eat("-") {
            return Ok(self.primary()?.wrapping_neg());
        }
        if self.eat("~") {
            return Ok(!self.primary()?);
        }
        if self.eat("(") {
            let value = self.binary(0)?;
            if !self.eat(")") {
                return Err("missing `)`".into());
            }
            return Ok(value);
        }
        if self.eat("*") {
            return Ok(i64::from(self.context.pc));
        }
        if self.eat("$") {
            return self.number(16);
        }
        if self.eat("%") {
            return self.number(2);
        }
        self.skip();
        match self.text.get(self.at) {
            Some(b'0'..=b'9') => self.number(10),
            Some(b'\'') if self.text.get(self.at + 2) == Some(&b'\'') => {
                let value = i64::from(self.text[self.at + 1]);
                self.at += 3;
                Ok(value)
            }
            _ => self.symbol(),
        }
    }

    fn word(&mut self) -> &str {
        let start = self.at;
        while self
            .text
            .get(self.at)
            .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_' || *c == b'.')
        {
            self.at += 1;
        }
        std::str::from_utf8(&self.text[start..self.at]).unwrap_or("")
    }

    fn number(&mut self, radix: u32) -> Result<i64, String> {
        let digits = self.word();
        i64::from_str_radix(digits, radix).map_err(|_| format!("bad number `{digits}`"))
    }

    fn symbol(&mut self) -> Result<i64, String> {
        let name = self.word().to_string();
        if name.is_empty() {
            return Err("expected a value".into());
        }
        Ok(self.context.lookup(&name).unwrap_or_else(|| {
            self.undefined = Some(name);
            0
        }))
    }
}
