//! `rivet sample`: a note of a SoundFont becomes a recording for a game.

use std::fmt::Write as _;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use rivet_mir::instruments::Sample;
use rivet_sample::{Cut, Font, Note, Preset};

use crate::Outcome;
use crate::args::{Args, SampleArgs};

/// The bank of the drum kits.
const DRUMS: u16 = 128;
/// How hard notes are struck unless told otherwise.
const VELOCITY: u8 = 100;
/// The longest they are, in seconds: a second takes 9 KB on the Super Nintendo.
const SECONDS: f64 = 1.5;

const LETTERS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// Lists what the font has, or makes a recording of what `args` ask for.
pub fn sample(args: &Args) -> Outcome {
    let path = args.folder.as_deref().ok_or("name the SoundFont")?;
    let failed = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let file = File::open(path).map_err(|e| failed(&e))?;
    let mut font = Font::open(BufReader::new(file)).map_err(|e| failed(&e))?;
    let presets = font.presets();
    let wanted = &args.sample;
    let Some(number) = wanted.preset else {
        print!("{}", list(&presets));
        return Ok(());
    };
    let known = |p: &&Preset| (p.bank, p.program) == number;
    let name = presets.iter().find(known).map_or("", |p| p.name.trim());
    let note = note(wanted, number)?;
    let cut = font.note(&note).map_err(|e| failed(&e))?;
    let default = || PathBuf::from(format!("{}-{}.wav", lower(name), lower(&word(note.key))));
    let out = args.out.clone().unwrap_or_else(default);
    save(&cut, &out).map_err(|e| format!("cannot write {}: {e}", out.display()))?;
    let length = cut.wave.samples.len() as f64 / f64::from(cut.wave.rate);
    let manner = match cut.wave.repeat {
        Some(_) => "goes on while it is held",
        None => "ends by itself",
    };
    eprintln!(
        "wrote {} ({name}, {length:.2} seconds, {manner})",
        out.display()
    );
    println!("{}", instrument(&note, &cut, &out));
    Ok(())
}

fn list(presets: &[Preset]) -> String {
    let mut out = String::new();
    for preset in presets {
        let number = format!("{}:{}", preset.bank, preset.program);
        let _ = writeln!(out, "{number:>8}  {}", preset.name);
    }
    out
}

fn note(wanted: &SampleArgs, preset: (u16, u16)) -> Outcome<Note> {
    let key = match &wanted.note {
        Some(text) => key(text).ok_or(format!("`{text}` is not a note such as C4, or 0 to 127"))?,
        None if preset.0 == DRUMS => {
            return Err("say with --note which drum of the kit; 36 is the bass drum".into());
        }
        None => 60,
    };
    Ok(Note {
        preset,
        key,
        velocity: wanted.velocity.unwrap_or(VELOCITY),
        seconds: wanted.seconds.unwrap_or(SECONDS),
        held: wanted.held,
    })
}

/// A note as in `notes`, or as the number that SoundFonts have for it.
fn key(text: &str) -> Option<u8> {
    let named = || Some((rivet_compiler::pitch(text)? / 16) as u8);
    let number = text.parse().ok().or_else(named);
    number.filter(|key| *key < 128)
}

fn word(key: u8) -> String {
    let letter = LETTERS[usize::from(key % 12)];
    format!("{letter}{}", i32::from(key / 12) - 1)
}

/// Letters and numbers, with `-` for all between.
fn lower(name: &str) -> String {
    let name = name.replace('#', "s").to_lowercase();
    let words = name.split(|c: char| !c.is_ascii_alphanumeric());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    match words.as_slice() {
        [] => "sample".into(),
        words => words.join("-"),
    }
}

fn save(cut: &Cut, out: &Path) -> std::io::Result<()> {
    if let Some(folder) = out.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(out, cut.wave.to_bytes())
}

/// The declaration for a sound file, with the name of the recording.
fn instrument(note: &Note, cut: &Cut, out: &Path) -> String {
    let name = out.file_stem().unwrap_or_default().to_string_lossy();
    let mut upper = lower(&name).replace('-', "_").to_uppercase();
    if upper.starts_with(|c: char| c.is_ascii_digit()) {
        upper.insert(0, 'S');
    }
    // A drum is struck by its name, at the pitch it has.
    let own = match rivet_compiler::pitch(&word(note.key)) {
        Some(_) if note.preset.0 == DRUMS => format!("    note: \"{}\",\n", word(note.key)),
        _ => String::new(),
    };
    let file = out.to_string_lossy().replace('\\', "/");
    let release = Sample::release_for(cut.release);
    format!("instrument {upper} {{\n{own}    sample {{ file: \"{file}\", release: {release} }}\n}}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_sample::Wave;

    #[test]
    fn notes_have_names_and_numbers() {
        assert_eq!(key("C4"), Some(60));
        assert_eq!(key("36"), Some(36));
        for wrong in ["128", "-1", "H2", ""] {
            assert_eq!(key(wrong), None, "{wrong}");
        }
        assert_eq!(word(61), "C#4");
    }

    #[test]
    fn names_of_presets_become_files_and_instruments() {
        assert_eq!(lower("Live! Tenor Sax #2"), "live-tenor-sax-s2");
        assert_eq!(lower("***"), "sample");
        let wave = Wave {
            rate: 32_000,
            samples: vec![1],
            root: Some(36 * 16),
            repeat: None,
        };
        let cut = Cut {
            wave,
            release: 256.0,
        };
        let preset = SampleArgs {
            note: Some("36".into()),
            ..SampleArgs::default()
        };
        let note = note(&preset, (DRUMS, 0)).expect("a note");
        let text = instrument(&note, &cut, Path::new("a/80s kick.wav"));
        assert_eq!(
            text,
            "instrument S80S_KICK {\n    note: \"C2\",\n    \
             sample { file: \"a/80s kick.wav\", release: 8 }\n}"
        );
    }

    #[test]
    fn a_kit_needs_to_know_which_drum() {
        let problem = note(&SampleArgs::default(), (DRUMS, 0)).expect_err("no drum");
        assert!(problem.to_string().contains("--note"));
    }
}
