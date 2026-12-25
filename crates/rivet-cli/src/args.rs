//! The command line.

use rivet_mir::Target;
use std::path::PathBuf;

/// What `rivet help` prints.
pub const USAGE: &str = "\
rivet - build games for the Mega Drive, the Super Nintendo and the PC

  rivet new <folder> [--title <title>] [--template starter|empty]
  rivet check [folder]
  rivet build [folder] [--target pc|md|snes]... [--export] [--web]
  rivet size  [folder] [--target md|snes]...
  rivet run   [folder] [--target pc|md|snes] [--scale 1-8]
  rivet test  [folder] [--target pc|md|snes] [--frames <n>]
              [--script <file>] [--shot <frame>:<file.png>]... [--wav <file>]
  rivet emit  [folder] [--target pc|md|snes] [--mir]

`build` makes every target unless some are named; --export also makes a PC
program that runs without rivet, and --web a page that plays in a browser.
`size` tells what takes the memories of the consoles. `test` runs without a
window. `emit` prints the generated code. The folder is the current one unless
given.";

/// A parsed command line.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Args {
    /// The first word.
    pub command: String,
    /// The project's folder.
    pub folder: Option<PathBuf>,
    /// `--target`, in order.
    pub targets: Vec<Target>,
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
    /// `--frames`.
    pub frames: Option<u32>,
    /// `--script`.
    pub script: Option<PathBuf>,
    /// `--shot`.
    pub shots: Vec<(u32, PathBuf)>,
    /// `--wav`.
    pub wav: Option<PathBuf>,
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
                    return Err("there are two folders".into());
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
                "--frames" => args.frames = Some(number(&value()?)?),
                "--script" => args.script = Some(value()?.into()),
                "--wav" => args.wav = Some(value()?.into()),
                "--target" => {
                    let id = value()?;
                    let target = Target::from_id(&id);
                    let target = target.ok_or(format!("`{id}` is not one of pc, md, snes"))?;
                    args.targets.push(target);
                }
                "--shot" => {
                    let shot = value()?;
                    let (frame, path) = shot
                        .split_once(':')
                        .ok_or("--shot is written <frame>:<file.png>")?;
                    args.shots.push((number(frame)?, path.into()));
                }
                _ => return Err(format!("there is no option {word}")),
            }
        }
        let on_pc = args.targets.is_empty() || args.targets.contains(&Target::Pc);
        if (args.export || args.web) && !on_pc {
            return Err("--export and --web need the target pc".to_owned());
        }
        Ok(args)
    }

    /// The one target of commands that take one, the PC by default.
    pub fn target(&self) -> Target {
        self.targets.last().copied().unwrap_or(Target::Pc)
    }
}

fn number(text: &str) -> Result<u32, String> {
    text.parse()
        .map_err(|_| format!("`{text}` is not a whole number"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Args, String> {
        Args::parse(line.split_whitespace().map(String::from))
    }

    #[test]
    fn options_and_folders_mix() {
        let args = parse("test --target md game --frames 60 --shot 9:C:/a.png").expect("valid");
        assert_eq!(args.command, "test");
        assert_eq!(args.target(), Target::MegaDrive);
        assert_eq!(args.folder, Some("game".into()));
        assert_eq!(args.frames, Some(60));
        assert_eq!(args.shots, [(9, PathBuf::from("C:/a.png"))]);
        assert_eq!(parse("").expect("valid").command, "help");
    }

    #[test]
    fn mistakes_are_reported() {
        for (line, part) in [
            ("run a b", "two folders"),
            ("run --scale", "needs a value"),
            ("run --scale x", "not a whole number"),
            ("run --target gba", "gba"),
            ("run --shot 5", "--shot"),
            ("run --loud", "--loud"),
            ("build --web --target md", "the target pc"),
        ] {
            let problem = parse(line).expect_err(line);
            assert!(problem.contains(part), "{line}: {problem}");
        }
    }
}
