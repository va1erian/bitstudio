//! Splitting a source into lines, and the data directives.

use super::{AsmError, Context, encode, expr};

/// One source line.
pub(super) struct Line<'a> {
    pub number: usize,
    pub text: &'a str,
    pub label: Option<&'a str>,
    pub statement: Statement<'a>,
}

/// What a line does besides its label.
pub(super) enum Statement<'a> {
    Empty,
    /// `name equ value`.
    Equate(&'a str),
    /// `dc.b`, `dc.w` or `dc.l` with the element size in bytes.
    Data(usize, Vec<&'a str>),
    /// `ds.b` and friends: zero filled.
    Space(usize, &'a str),
    /// `even` or `align n`.
    Align(&'a str),
    /// A mnemonic without its size, the size letter, and the operands.
    Instruction(String, Option<char>, Vec<&'a str>),
}

/// Removes a `;` comment, leaving quoted text alone.
fn strip_comment(line: &str) -> &str {
    let mut quote = None;
    for (at, c) in line.char_indices() {
        match (quote, c) {
            (None, ';') => return &line[..at],
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if q == c => quote = None,
            _ => {}
        }
    }
    line
}

/// Splits operands at commas outside parentheses and quotes.
pub(super) fn split_operands(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut quote, mut start) = (0i32, None, 0);
    for (at, c) in text.char_indices() {
        match (quote, c) {
            (None, '(') => depth += 1,
            (None, ')') => depth -= 1,
            (None, '"' | '\'') => quote = Some(c),
            (None, ',') if depth == 0 => {
                parts.push(text[start..at].trim());
                start = at + 1;
            }
            (Some(q), _) if q == c => quote = None,
            _ => {}
        }
    }
    let last = text[start..].trim();
    if !last.is_empty() || !parts.is_empty() {
        parts.push(last);
    }
    parts
}

fn split_word(text: &str) -> (&str, &str) {
    match text.find(char::is_whitespace) {
        Some(at) => (&text[..at], text[at..].trim_start()),
        None => (text, ""),
    }
}

pub(super) fn parse(source: &str) -> Result<Vec<Line<'_>>, AsmError> {
    source
        .lines()
        .enumerate()
        .map(|(index, text)| parse_line(index + 1, text))
        .collect()
}

fn parse_line(number: usize, text: &str) -> Result<Line<'_>, AsmError> {
    let code = strip_comment(text).trim();
    let (mut label, mut rest) = (None, code);
    let (first, after) = split_word(code);
    if let Some(at) = first.find(':') {
        label = Some(&first[..at]);
        rest = code[at + 1..].trim_start();
    } else {
        let (second, value) = split_word(after);
        if second.eq_ignore_ascii_case("equ") || second == "=" {
            return Ok(Line {
                number,
                text,
                label: Some(first),
                statement: Statement::Equate(value),
            });
        }
    }
    let statement = parse_statement(rest).map_err(|message| AsmError {
        line: number,
        message,
    })?;
    Ok(Line {
        number,
        text,
        label,
        statement,
    })
}

fn parse_statement(code: &str) -> Result<Statement<'_>, String> {
    if code.is_empty() {
        return Ok(Statement::Empty);
    }
    let (word, rest) = split_word(code);
    let word = word.to_ascii_lowercase();
    let (name, size) = match word.split_once('.') {
        Some((name, size)) if size.len() == 1 => (name.to_string(), size.chars().next()),
        Some(_) => return Err(format!("bad size in `{word}`")),
        None => (word.clone(), None),
    };
    let width = match size {
        Some('b') => 1,
        Some('l') => 4,
        _ => 2,
    };
    Ok(match name.as_str() {
        "dc" => Statement::Data(width, split_operands(rest)),
        "ds" => Statement::Space(width, rest),
        "even" => Statement::Align("2"),
        "align" => Statement::Align(rest),
        _ => Statement::Instruction(name, size, split_operands(rest)),
    })
}

/// Appends the bytes of `statement`; returns the value of an equate.
pub(super) fn emit(
    statement: &Statement<'_>,
    context: &mut Context<'_>,
    out: &mut Vec<u8>,
) -> Result<Option<i64>, String> {
    match statement {
        Statement::Empty => {}
        Statement::Equate(value) => return expr::value(value, context),
        Statement::Data(width, items) => {
            for item in items {
                data(*width, item, context, out)?;
            }
        }
        Statement::Space(width, count) => {
            let count = expr::required(count, context)?;
            let bytes = usize::try_from(count).map_err(|_| "negative space")? * width;
            if bytes > 0x40_0000 {
                return Err("space too large".into());
            }
            out.resize(out.len() + bytes, 0);
        }
        Statement::Align(to) => {
            let to = usize::try_from(expr::required(to, context)?).map_err(|_| "bad align")?;
            if to == 0 || to > 0x1_0000 {
                return Err("bad align".into());
            }
            out.resize(out.len().next_multiple_of(to), 0);
        }
        Statement::Instruction(name, size, operands) => {
            if !out.len().is_multiple_of(2) {
                return Err("instruction at an odd address".into());
            }
            for word in encode::instruction(name, *size, operands, context)? {
                out.extend_from_slice(&word.to_be_bytes());
            }
        }
    }
    Ok(None)
}

fn data(
    width: usize,
    item: &str,
    context: &mut Context<'_>,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    if width == 1 && item.len() >= 2 && item.starts_with('"') && item.ends_with('"') {
        out.extend_from_slice(&item.as_bytes()[1..item.len() - 1]);
        return Ok(());
    }
    let value = expr::value(item, context)?.unwrap_or(0);
    let bits = 8 * width as u32;
    let range = -(1i64 << (bits - 1))..(1i64 << bits);
    if context.strict && !range.contains(&value) {
        return Err(format!("{value} does not fit in {width} bytes"));
    }
    out.extend_from_slice(&value.to_be_bytes()[8 - width..]);
    Ok(())
}
