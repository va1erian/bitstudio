//! The command line.

use rivet_project::{Target, Targets};
use std::path::PathBuf;
use std::str::FromStr;

/// What `rivet help` prints.
pub const USAGE: &str = "\
rivet - build games for the Mega Drive, the Super Nintendo, the PlayStation and the PC

  rivet new <folder> [--title <title>] [--template starter|empty|walk]
  rivet check [folder]
  rivet build [folder] [--target <id>]... [--export] [--web]
  rivet size  [folder] [--target <id>]...
  rivet run   [folder] [--target <id>] [--scale 1-8] [--record <file>]
  rivet test  [folder] [--target <id>] [--frames <n>]
              [--script <file>] [--shot <frame>:<file.png>]... [--wav <file>]
  rivet emit  [folder] [--target <id>] [--mir]
  rivet sample <font.sf2> [--preset <bank>:<number>] [--note <C4 or 0-127>]
              [--seconds <0.1-20>] [--velocity <1-127>] [--held | --once]
              [--out <file.wav>]

A target is pc, md or snes, and in a 3D project pc or ps1. `build` makes every
target of the project unless some are named; --export also makes a PC
program that runs without rivet, and --web a page that plays in a browser.
`size` tells what takes the memories of the consoles. `run --record` starts
without saved games and writes the buttons down, for the --script of `test`; F5
begins another list, in a file of its own. `test` runs without a window. `emit`
prints the generated code. The folder is the current one unless given. `sample`
lists the presets of a SoundFont, or makes a recording of a note of one and
prints the instrument that plays it.";

/// The options of `rivet sample`.
#[derive(Debug, Default, PartialEq)]
pub struct SampleArgs {
    /// `--preset`: the bank and the number.
    pub preset: Option<(u16, u16)>,
    /// `--note`.
    pub note: Option<String>,
    /// `--velocity`.
    pub velocity: Option<u8>,
    /// `--seconds`.
    pub seconds: Option<f64>,
    /// `--held` or `--once`.
    pub held: Option<bool>,
    /// `--out`.
    pub out: Option<PathBuf>,
}

/// A parsed command line.
#[derive(Debug, Default, PartialEq)]
pub struct Args {
    /// The first word.
    pub command: String,
    /// The project's folder, or the SoundFont.
    pub folder: Option<PathBuf>,
    /// `--target`, in order. The project decides which there are.
    pub targets: Vec<String>,
    /// `--title`.
    pub title: Option<String>,
    /// `--template`.
    pub template: Option<String>,
    /// `--export`.
    pub export: bool,
    /// `--web`.
    pub web: bool,
    /// `--mir`.
    pub mir: bool,
    /// `--scale`.
    pub scale: Option<u32>,
    /// `--record`.
    pub record: Option<PathBuf>,
    /// `--frames`.
    pub frames: Option<u32>,
    /// `--script`.
    pub script: Option<PathBuf>,
    /// `--shot`.
    pub shots: Vec<(u32, PathBuf)>,
    /// `--wav`.
    pub wav: Option<PathBuf>,
    /// Those of `sample`.
    pub sample: SampleArgs,
}

impl Args {
    /// Reads the words after the program's name.
    pub fn parse(words: impl IntoIterator<Item = String>) -> Result<Args, String> {
        let mut words = words.into_iter();
        let mut args = Args {
            command: words.next().unwrap_or_else(|| "help".into()),
            ..Args::default()
        };
        while let Some(word) = words.next() {
            if !word.starts_with("--") {
                if args.folder.replace(word.into()).is_some() {
                    return Err("there are two folders or files".into());
                }
                continue;
            }
            let mut value = || words.next().ok_or(format!("{word} needs a value"));
            match word.as_str() {
                "--export" => args.export = true,
                "--web" => args.web = true,
                "--mir" => args.mir = true,
                "--title" => args.title = Some(value()?),
                "--template" => args.template = Some(value()?),
                "--scale" => args.scale = Some(number(&value()?)?),
                "--record" => args.record = Some(value()?.into()),
                "--frames" => args.frames = Some(number(&value()?)?),
                "--script" => args.script = Some(value()?.into()),
                "--wav" => args.wav = Some(value()?.into()),
                "--target" => args.targets.push(value()?),
                "--shot" => {
                    let shot = value()?;
                    let (frame, path) = shot
                        .split_once(':')
                        .ok_or("--shot is written <frame>:<file.png>")?;
                    args.shots.push((number(frame)?, path.into()));
                }
                "--held" => args.sample.held = Some(true),
                "--once" => args.sample.held = Some(false),
                "--note" => args.sample.note = Some(value()?),
                "--out" => args.sample.out = Some(value()?.into()),
                "--velocity" => args.sample.velocity = Some(number(&value()?)?),
                "--seconds" => args.sample.seconds = Some(number(&value()?)?),
                "--preset" => {
                    let preset = value()?;
                    let (bank, program) = preset
                        .split_once(':')
                        .ok_or("--preset is written <bank>:<number>")?;
                    args.sample.preset = Some((number(bank)?, number(program)?));
                }
                _ => return Err(format!("there is no option {word}")),
            }
        }
        let on_pc = args.targets.is_empty() || args.targets.iter().any(|id| id == "pc");
        if (args.export || args.web) && !on_pc {
            return Err("--export and --web need the target pc".to_owned());
        }
        Ok(args)
    }

    /// The targets that are named, which must be among those of a project.
    pub fn targets(&self, all: &Targets) -> Result<Vec<Target>, String> {
        self.targets.iter().map(|id| all.named(id)).collect()
    }

    /// The one target of commands that take one: without a name, the first of the project.
    pub fn target(&self, all: &Targets) -> Result<Target, String> {
        Ok(self.targets(all)?.pop().unwrap_or(all.first()))
    }
}

fn number<T: FromStr>(text: &str) -> Result<T, String> {
    text.parse()
        .map_err(|_| format!("`{text}` is not a number, or not one that fits"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_project::Kind;

    fn parse(line: &str) -> Result<Args, String> {
        Args::parse(line.split_whitespace().map(String::from))
    }

    #[test]
    fn options_and_folders_mix() {
        let args = parse("test --target md game --frames 60 --shot 9:C:/a.png").expect("valid");
        assert_eq!(args.command, "test");
        assert_eq!(args.targets, ["md"]);
        assert_eq!(args.folder, Some("game".into()));
        assert_eq!(args.frames, Some(60));
        assert_eq!(args.shots, [(9, PathBuf::from("C:/a.png"))]);
        assert_eq!(parse("").expect("valid").command, "help");
    }

    #[test]
    fn the_project_decides_what_targets_there_are() {
        let (flat, space) = (Targets::all(Kind::Flat), Targets::all(Kind::Space));
        let args = parse("run --target ps1").expect("valid");
        assert_eq!(args.target(&space), Ok(Target::Ps1));
        assert!(args.target(&flat).expect_err("2D").contains("`ps1`"));
        let args = parse("run").expect("valid");
        assert_eq!(args.target(&flat), Ok(Target::Pc));
        assert_eq!(args.target(&space), Ok(Target::Pc3d));
    }

    #[test]
    fn a_note_of_a_font_is_described() {
        let args = parse("sample a.sf2 --preset 0:56 --note C#4 --seconds 0.8 --once");
        let sample = args.expect("valid").sample;
        assert_eq!(sample.preset, Some((0, 56)));
        assert_eq!(sample.note.as_deref(), Some("C#4"));
        assert_eq!((sample.seconds, sample.held), (Some(0.8), Some(false)));
    }

    #[test]
    fn mistakes_are_reported() {
        for (line, part) in [
            ("run a b", "two folders"),
            ("run --scale", "needs a value"),
            ("run --scale x", "not a number"),
            ("run --record", "needs a value"),
            ("run --shot 5", "--shot"),
            ("run --loud", "--loud"),
            ("sample a.sf2 --preset 56", "<bank>:<number>"),
            ("sample a.sf2 --velocity 300", "300"),
            ("build --web --target md", "the target pc"),
        ] {
            let problem = parse(line).expect_err(line);
            assert!(problem.contains(part), "{line}: {problem}");
        }
    }
}
