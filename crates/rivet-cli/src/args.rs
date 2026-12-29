//! The command line.

use rivet_pc::debug::Path as ValuePath;
use rivet_project::{Target, Targets};
use std::path::PathBuf;
use std::str::FromStr;

/// What `rivet help` prints.
pub const USAGE: &str = "\
rivet - build games for the Mega Drive, the Super Nintendo, the PlayStation and the PC

  rivet new <folder> [--title <title>] [--template starter|empty|walk]
  rivet check [folder] [--json]
  rivet models [folder] [--most <percent>]
  rivet build [folder] [--target <id>]... [--export] [--web]
  rivet size  [folder] [--target <id>]...
  rivet run   [folder] [--target <id>] [--scale 1-8] [--record <file>]
  rivet test  [folder] [--filter <text>] [--watch <value>]...
  rivet test  [folder] [--target <id>] [--frames <n>] [--script <file>]
              [--shot <frame>:<file.png>]... [--wav <file>] [--watch <value>]...
  rivet map   [folder] [--filter <text>] [--out <folder>]
  rivet emit  [folder] [--target <id>] [--mir]
  rivet sample <font.sf2> [--preset <bank>:<number>] [--note <C4 or 0-127>]
              [--seconds <0.1-20>] [--velocity <1-127>] [--held | --once]
              [--out <file.wav>]

`check` tells what is wrong; with --json each problem is a line of JSON, for
programs. `models` looks at the meshes and figures of a 3D project: open edges, faces
that go through each other, and how much is drawn in the wrong order; with --most
it fails if that is more of a figure. A target is pc, md or snes, and in a 3D project pc, ps1 or n64. `build` makes every
target of the project unless some are named; --export also makes a PC
program that runs without rivet, and --web a page that plays in a browser.
`size` tells what takes the memories of the consoles. `run --record` starts
without saved games and writes the buttons down, for the --script of `test`; F5
begins another list, in a file of its own. `test` runs the tests in the folder
`tests` of the project on the PC, or those whose names contain the text of
--filter. With any of the options in its second line, it plays the game instead,
without a window. --watch prints a value, such as party.gold or crates[2].x, in
each frame that changes it. `map` plays the tours in the folder `tours` of the
project, and makes a picture of all that each has seen, in build/maps or the
folder of --out. `emit` prints the generated code. The folder is the current one unless given. `sample`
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
    /// `--json`.
    pub json: bool,
    /// `--most`.
    pub most: Option<f64>,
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
    /// `--filter`.
    pub filter: Option<String>,
    /// `--watch`, in order.
    pub watch: Vec<ValuePath>,
    /// `--out`: the file of `sample`, or the folder of `map`.
    pub out: Option<PathBuf>,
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
                "--json" => args.json = true,
                "--title" => args.title = Some(value()?),
                "--template" => args.template = Some(value()?),
                "--most" => args.most = Some(number(&value()?)?),
                "--scale" => args.scale = Some(number(&value()?)?),
                "--record" => args.record = Some(value()?.into()),
                "--frames" => args.frames = Some(number(&value()?)?),
                "--script" => args.script = Some(value()?.into()),
                "--wav" => args.wav = Some(value()?.into()),
                "--filter" => args.filter = Some(value()?),
                "--watch" => {
                    let value = value()?;
                    let path = ValuePath::parse(&value);
                    args.watch
                        .push(path.map_err(|e| format!("--watch {value}: {e}"))?);
                }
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
                "--out" => args.out = Some(value()?.into()),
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
        if args.json && args.command != "check" {
            return Err("--json is an option of `rivet check`".to_owned());
        }
        if args.filter.is_some() && args.plays() {
            let message = "--filter chooses tests, but the other options play the game";
            return Err(message.to_owned());
        }
        Ok(args)
    }

    /// Whether `test` plays the game instead of running its tests.
    pub fn plays(&self) -> bool {
        let files = self.script.is_some() || self.wav.is_some() || !self.shots.is_empty();
        files || self.frames.is_some() || !self.targets.is_empty()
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
    fn tests_run_unless_an_option_plays_the_game() {
        let args = parse("test game --filter gold --watch party.gold --watch crates[2].x");
        let args = args.expect("valid");
        assert!(!args.plays());
        assert_eq!(args.filter.as_deref(), Some("gold"));
        let watched: Vec<String> = args.watch.iter().map(ToString::to_string).collect();
        assert_eq!(watched, ["party.gold", "crates[2].x"]);
        for line in [
            "--frames 9",
            "--script a.txt",
            "--shot 1:a.png",
            "--wav a.wav",
            "--target pc",
        ] {
            assert!(
                parse(&format!("test {line}")).expect(line).plays(),
                "{line}"
            );
        }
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
            ("test --watch", "needs a value"),
            ("build --json", "`rivet check`"),
            ("test --watch party.", "--watch party."),
            ("test --filter gold --frames 9", "--filter chooses tests"),
        ] {
            let problem = parse(line).expect_err(line);
            assert!(problem.contains(part), "{line}: {problem}");
        }
    }
}
