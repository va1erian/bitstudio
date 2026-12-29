//! The words that `.mesh` and `.level` files share.

use rivet_mir::space::UNIT;

/// The result of reading a part of a line. Whoever reads the line adds its number.
pub type Read<T> = Result<T, String>;

pub const WHITE: [u8; 3] = [255; 3];

/// What stands before the comment of a line, and the comment with the space ahead of it. A
/// comment is a `#` at the beginning, or between spaces, as colours have one too; there is
/// none inside a `"text"`.
pub fn split_comment(line: &str) -> (&str, &str) {
    let begins = |(at, _): &(usize, &str)| {
        let before = line[..*at].chars().next_back();
        let after = line[at + 1..].chars().next();
        let quoted = line[..*at].matches('"').count() % 2 == 1;
        line[..*at].trim().is_empty()
            || (before.is_some_and(char::is_whitespace)
                && after.is_none_or(char::is_whitespace)
                && !quoted)
    };
    let comment = line.match_indices('#').find(begins);
    let content = line[..comment.map_or(line.len(), |(at, _)| at)].trim_end();
    let rest = comment.map_or("", |_| &line[content.len()..]);
    (content.trim_start(), rest)
}

/// The name of a point, a texture or a mesh.
pub fn name(word: &str) -> Read<String> {
    if is_name(word) {
        return Ok(word.to_owned());
    }
    Err(format!("`{word}` is no name of letters, digits and `_`"))
}

/// Whether a file can call something so: with letters, digits and `_`.
pub fn is_name(word: &str) -> bool {
    let known = |c: char| c.is_ascii_alphanumeric() || c == '_';
    !word.is_empty() && word.chars().all(known)
}

/// A number of units in a mesh.
pub fn length(word: &str) -> Read<i16> {
    let most = f64::from(i16::MAX) / f64::from(UNIT);
    let value = number(word)?;
    if value.abs() <= most {
        return Ok((value * f64::from(UNIT)).round() as i16);
    }
    Err(format!("`{word}` is too far; a mesh goes from -127 to 127"))
}

pub fn number(word: &str) -> Read<f64> {
    word.parse()
        .map_err(|_| format!("`{word}` is not a number"))
}

pub fn color(word: &str) -> Read<[u8; 3]> {
    let digits = word.strip_prefix('#').filter(|digits| digits.len() == 6);
    let value = digits.filter(|digits| digits.bytes().all(|b| b.is_ascii_hexdigit()));
    let value = value.and_then(|digits| u32::from_str_radix(digits, 16).ok());
    let [_, r, g, b] = value
        .ok_or_else(|| format!("a colour is written `#rrggbb`, not `{word}`"))?
        .to_be_bytes();
    Ok([r, g, b])
}

/// A colour as [`color`] reads it.
pub fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// A number without the digits behind its dot that say nothing, and without the dot if it
/// needs none.
pub fn short(number: &str) -> String {
    let digits = number.trim_end_matches('0').trim_end_matches('.');
    if digits == "-0" { "0" } else { digits }.to_owned()
}

/// A free name like that of the file at `path`, or `other` if that has none.
pub fn free_name(path: &str, other: &str, is_free: impl Fn(&str) -> bool) -> String {
    let file = path.rsplit('/').next().unwrap_or(path);
    let stem = file.split('.').next().unwrap_or(file);
    let letter = |c: char| if c.is_ascii_alphanumeric() { c } else { '_' };
    let mut name: String = stem.chars().map(letter).collect();
    if name.is_empty() {
        name.push_str(other);
    }
    let mut tries = (2..).map(|number| format!("{name}_{number}"));
    if is_free(&name) {
        return name;
    }
    tries.find(|name| is_free(name)).unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::split_comment;

    #[test]
    fn a_comment_is_no_colour_and_no_text() {
        for (line, content, comment) in [
            ("", "", ""),
            ("# all", "", "# all"),
            ("  #all", "", "  #all"),
            (" face a #ff0000  # red", "face a #ff0000", "  # red"),
            ("face a:#ff0000 #", "face a:#ff0000", " #"),
            ("a says=\"go # on\" # it", "a says=\"go # on\"", " # it"),
        ] {
            assert_eq!(split_comment(line), (content, comment), "{line}");
        }
    }
}
