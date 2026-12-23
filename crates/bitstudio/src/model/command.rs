//! The command lines that open a ROM in another emulator. They are split here
//! and started directly, without a shell.

use std::path::Path;

/// Where the ROM's path goes; without it the path is the last argument.
const PLACEHOLDER: &str = "{rom}";

/// Splits a command line into words. A part in double quotes is one word;
/// there are no escapes, so a Windows path is written as it is.
///
/// # Errors
///
/// When a quote is left open or there is no program.
pub fn split(line: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quoted = false;
    for c in line.chars() {
        if c == '"' {
            quoted = !quoted;
            word.get_or_insert_default();
        } else if c.is_whitespace() && !quoted {
            words.extend(word.take());
        } else {
            word.get_or_insert_default().push(c);
        }
    }
    words.extend(word);
    if quoted {
        return Err("a quote is not closed".into());
    }
    match words.first() {
        Some(program) if !program.is_empty() => Ok(words),
        _ => Err("name the emulator program first".into()),
    }
}

/// The program and arguments that open `rom` with the command line `line`.
///
/// # Errors
///
/// When the line cannot be split.
pub fn with_rom(line: &str, rom: &Path) -> Result<Vec<String>, String> {
    let mut words = split(line)?;
    let rom = rom.display().to_string();
    if words.iter().skip(1).any(|w| w.contains(PLACEHOLDER)) {
        for word in words.iter_mut().skip(1) {
            *word = word.replace(PLACEHOLDER, &rom);
        }
    } else {
        words.push(rom);
    }
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_keep_spaces_and_backslashes() {
        let words = split(r#""C:\Program Files\emu.exe"  -f --title="a b" """#).unwrap();
        assert_eq!(
            words,
            [r"C:\Program Files\emu.exe", "-f", "--title=a b", ""]
        );
        assert!(split("  ").is_err());
        assert!(split("\"open").is_err());
    }

    #[test]
    fn the_rom_goes_where_asked_or_last() {
        let rom = Path::new("a b.md");
        assert_eq!(with_rom("emu -x", rom).unwrap(), ["emu", "-x", "a b.md"]);
        assert_eq!(
            with_rom("emu --rom={rom} -f", rom).unwrap(),
            ["emu", "--rom=a b.md", "-f"]
        );
    }
}
