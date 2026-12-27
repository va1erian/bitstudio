//! Numbers and sums of them.

use std::collections::HashMap;

/// The operators from the loosest to the tightest.
const LEVELS: [&[&str]; 4] = [&["|"], &["<<"], &["+", "-"], &["*"]];

/// Computes `text`: decimal numbers, `$` ones and constants with `|`, `<<`, `+`, `-`
/// and `*` between them, in 32 bits.
pub fn read(text: &str, constants: &HashMap<String, i32>) -> Result<i32, String> {
    let mut reader = Reader { text, constants };
    let number = reader.level(0)?;
    match reader.text.trim() {
        "" => Ok(number),
        rest => Err(format!("`{rest}` is in the way")),
    }
}

struct Reader<'t> {
    text: &'t str,
    constants: &'t HashMap<String, i32>,
}

impl Reader<'_> {
    fn eat(&mut self, token: &str) -> bool {
        let rest = self.text.trim_start().strip_prefix(token);
        self.text = rest.unwrap_or(self.text);
        rest.is_some()
    }

    fn level(&mut self, level: usize) -> Result<i32, String> {
        let Some(operators) = LEVELS.get(level) else {
            return self.single();
        };
        let mut left = self.level(level + 1)?;
        while let Some(operator) = operators.iter().copied().find(|o| self.eat(o)) {
            let right = self.level(level + 1)?;
            left = match operator {
                "|" => left | right,
                "<<" => left.wrapping_shl(right as u32),
                "+" => left.wrapping_add(right),
                "-" => left.wrapping_sub(right),
                _ => left.wrapping_mul(right),
            };
        }
        Ok(left)
    }

    fn single(&mut self) -> Result<i32, String> {
        if self.eat("-") {
            return Ok(self.single()?.wrapping_neg());
        }
        let radix = if self.eat("$") { 16 } else { 10 };
        let text = self.text.trim_start();
        let end = text.find(|c: char| !c.is_ascii_alphanumeric() && c != '_');
        let (word, rest) = text.split_at(end.unwrap_or(text.len()));
        self.text = rest;
        if radix == 10
            && let Some(value) = self.constants.get(word)
        {
            return Ok(*value);
        }
        let number = u32::from_str_radix(word, radix);
        number
            .map(|n| n as i32)
            .map_err(|_| format!("`{word}` is no number"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operators_bind_as_in_c() {
        let constants = HashMap::from([("WIDTH".to_string(), 320)]);
        let of = |text| read(text, &constants);
        assert_eq!(of("$E1000000 | 1 << 2+1"), Ok(0xE100_0008_u32 as i32));
        assert_eq!(of("WIDTH * 2 - 1"), Ok(639));
        assert_eq!(of("-4 - -5"), Ok(1));
        assert_eq!(of("$FFFFFFFF"), Ok(-1));
        assert_eq!(of("HEIGHT"), Err("`HEIGHT` is no number".into()));
        assert_eq!(of("1 2"), Err("`2` is in the way".into()));
        assert_eq!(of(""), Err("`` is no number".into()));
    }
}
