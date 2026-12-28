//! Assembler expressions: numbers, symbols and integer operators.

/// An expression tree. Values are computed in `i64` and truncated on emission.
#[derive(Clone, Debug)]
pub(crate) enum Ex {
    Num(i64),
    Sym(String),
    Unary(char, Box<Ex>),
    Binary(&'static str, Box<Ex>, Box<Ex>),
}

/// Binary operators, loosest binding first.
const LEVELS: [&[&str]; 6] = [
    &["|"],
    &["^"],
    &["&"],
    &["<<", ">>"],
    &["+", "-"],
    &["*", "/"],
];

struct Parser<'a> {
    rest: &'a str,
    scope: &'a str,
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

/// Parses a whole expression. `scope` qualifies `@local` names.
pub(crate) fn parse(text: &str, scope: &str) -> Result<Ex, String> {
    if let Some(value) = literal(text) {
        return Ok(Ex::Num(value));
    }
    let mut parser = Parser { rest: text, scope };
    let expr = parser.level(0)?;
    parser.skip_space();
    if parser.rest.is_empty() {
        Ok(expr)
    } else {
        Err(format!("unexpected `{}` in expression", parser.rest))
    }
}

/// The full name of a symbol: `@local` names belong to the last global label.
pub(crate) fn qualify(name: &str, scope: &str) -> String {
    if name.starts_with('@') {
        format!("{scope}{name}")
    } else {
        name.to_string()
    }
}

/// Whether `c` may appear in a symbol.
pub(crate) fn is_symbol_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '@' || c == '.'
}

impl Parser<'_> {
    fn skip_space(&mut self) {
        self.rest = self.rest.trim_start();
    }

    fn eat(&mut self, token: &str) -> bool {
        self.skip_space();
        match self.rest.strip_prefix(token) {
            Some(rest) => {
                self.rest = rest;
                true
            }
            None => false,
        }
    }

    fn level(&mut self, level: usize) -> Result<Ex, String> {
        let Some(ops) = LEVELS.get(level) else {
            return self.unary();
        };
        let mut left = self.level(level + 1)?;
        while let Some(op) = ops.iter().find(|op| self.eat(op)) {
            let right = self.level(level + 1)?;
            left = Ex::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Ex, String> {
        for (token, op) in [("-", '-'), ("~", '~'), ("<", '<'), (">", '>'), ("^", '^')] {
            if self.eat(token) {
                return Ok(Ex::Unary(op, Box::new(self.unary()?)));
            }
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Ex, String> {
        if self.eat("(") {
            let inner = self.level(0)?;
            return if self.eat(")") {
                Ok(inner)
            } else {
                Err("missing `)`".into())
            };
        }
        self.skip_space();
        for (prefix, radix) in [("$", 16), ("%", 2)] {
            if self.eat(prefix) {
                return self.number(radix);
            }
        }
        match self.rest.chars().next() {
            Some(c) if c.is_ascii_digit() => self.number(10),
            Some(c) if is_symbol_char(c) => {
                let end = self.rest.find(|c| !is_symbol_char(c));
                let (name, rest) = self.rest.split_at(end.unwrap_or(self.rest.len()));
                self.rest = rest;
                Ok(Ex::Sym(qualify(name, self.scope)))
            }
            _ => Err("expected a value".into()),
        }
    }

    fn number(&mut self, radix: u32) -> Result<Ex, String> {
        let end = self.rest.find(|c: char| !c.is_digit(radix));
        let (digits, rest) = self.rest.split_at(end.unwrap_or(self.rest.len()));
        self.rest = rest;
        i64::from_str_radix(digits, radix)
            .map(Ex::Num)
            .map_err(|_| format!("bad number `{digits}`"))
    }
}

impl Ex {
    /// Evaluates the tree; `lookup` resolves symbols.
    pub(crate) fn eval(&self, lookup: &dyn Fn(&str) -> Result<i64, String>) -> Result<i64, String> {
        Ok(match self {
            Ex::Num(value) => *value,
            Ex::Sym(name) => lookup(name)?,
            Ex::Unary(op, a) => {
                let a = a.eval(lookup)?;
                match op {
                    '-' => -a,
                    '~' => !a,
                    '<' => a & 0xFF,
                    '>' => (a >> 8) & 0xFF,
                    _ => (a >> 16) & 0xFF,
                }
            }
            Ex::Binary(op, a, b) => {
                let (a, b) = (a.eval(lookup)?, b.eval(lookup)?);
                match *op {
                    "|" => a | b,
                    "^" => a ^ b,
                    "&" => a & b,
                    "<<" => a.checked_shl(b as u32).unwrap_or(0),
                    ">>" => a.checked_shr(b as u32).unwrap_or(0),
                    "+" => a.wrapping_add(b),
                    "-" => a.wrapping_sub(b),
                    "*" => a.wrapping_mul(b),
                    _ => a.checked_div(b).ok_or("division by zero")?,
                }
            }
        })
    }
}
