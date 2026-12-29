//! Writing down what the pads hold while somebody plays, as a list that
//! [`Script`](crate::script::Script) plays again.
//!
//! What the program logs goes into the list as comments, with the frame and
//! the time, so a game that logs when a level begins and ends is timed by it.

use crate::script::entry;
use crate::{Machine, MachineError, Pad, Stick};
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Frames in a second, as [`Machine`] counts them.
const RATE: u32 = 60;

/// A machine that writes a list of the buttons it is given.
///
/// A list counts from power on. So a reset ends it, and the next frame begins
/// another in a file of its own: after `run.keys` come `run-2.keys` and so on, and a
/// file that is there already is left alone. A reset also takes away what the program
/// saved, because whoever plays a list again starts without it.
pub struct Recorder {
    machine: Box<dyn Machine>,
    path: PathBuf,
    take: Option<Take>,
    /// Lines of the program that nobody has taken yet.
    log: Vec<String>,
    /// Whether the game knows of sticks.
    sticks: bool,
}

impl Recorder {
    /// Writes what `machine`, which has not run yet, is given to `path`. The
    /// file is made by the first frame, which fails if it cannot be.
    pub fn new(machine: Box<dyn Machine>, path: &Path) -> Recorder {
        Recorder {
            machine,
            path: path.to_owned(),
            take: None,
            log: Vec::new(),
            sticks: true,
        }
    }

    /// Leaves out where the sticks are, for a game that does not ask. Their directions are in
    /// the list as buttons.
    #[must_use]
    pub fn without_sticks(mut self) -> Recorder {
        self.sticks = false;
        self
    }

    /// Notes the end of the list, if one was begun, and says where it is.
    fn finish(&mut self) {
        let Some(mut take) = self.take.take() else {
            return;
        };
        let length = format!("{} frames, {}", take.frame, time(take.frame));
        match writeln!(take.file, "# {length}") {
            Ok(()) => println!("{}: {length}", take.path.display()),
            Err(error) => eprintln!("{}", failed(&take.path, &error)),
        }
    }
}

impl Machine for Recorder {
    fn size(&self) -> (u32, u32) {
        self.machine.size()
    }

    /// Also fails when the list cannot be written: the game would go on for nothing.
    fn step(&mut self, mut pads: [Pad; 2]) -> Result<(), MachineError> {
        if !self.sticks {
            pads = pads.map(|pad| pad.with_stick(Stick::default()));
        }
        let take = match &mut self.take {
            Some(take) => take,
            None => self.take.insert(Take::begin(&self.path)?),
        };
        // Before the step, so that a frame that fails is in the list.
        take.hold(pads).map_err(|e| failed(&take.path, &e))?;
        let outcome = self.machine.step(pads);
        let lines = self.machine.take_log();
        let noted = take.note(&lines);
        self.log.extend(lines);
        take.frame += 1;
        outcome?;
        noted.map_err(|e| failed(&take.path, &e))
    }

    fn picture(&self) -> &[u8] {
        self.machine.picture()
    }

    fn take_audio(&mut self, out: &mut Vec<[f32; 2]>) {
        self.machine.take_audio(out);
    }

    fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.log)
    }

    fn reset(&mut self) {
        self.finish();
        self.machine.reset();
        self.machine.insert_save(&[]);
    }
}

/// One list, from power on.
struct Take {
    file: File,
    path: PathBuf,
    /// The frame that comes next.
    frame: u32,
    held: [Pad; 2],
}

impl Take {
    /// A list in the first file of its name that is not there yet.
    fn begin(wanted: &Path) -> Result<Take, MachineError> {
        let mut path = wanted.to_owned();
        let mut number = 1;
        loop {
            match File::create_new(&path) {
                Ok(file) => {
                    return Ok(Take {
                        file,
                        path,
                        frame: 0,
                        held: [Pad::default(); 2],
                    });
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    number += 1;
                    path = numbered(wanted, number);
                }
                Err(error) => return Err(failed(&path, &error)),
            }
        }
    }

    /// Writes what changes on the pads in this frame.
    fn hold(&mut self, pads: [Pad; 2]) -> io::Result<()> {
        for (index, (&pad, held)) in pads.iter().zip(&mut self.held).enumerate() {
            if pad != *held {
                writeln!(self.file, "{}", entry(self.frame, index + 1, pad))?;
                *held = pad;
            }
        }
        Ok(())
    }

    /// Writes what the program logged in this frame.
    fn note(&mut self, lines: &[String]) -> io::Result<()> {
        for line in lines.iter().flat_map(|text| text.lines()) {
            let frame = self.frame;
            writeln!(self.file, "# {frame}, {}: {line}", time(frame))?;
        }
        Ok(())
    }
}

/// `run.keys` as `run-2.keys`.
fn numbered(path: &Path, number: u32) -> PathBuf {
    let mut name = path.file_stem().unwrap_or_default().to_owned();
    name.push(format!("-{number}"));
    if let Some(extension) = path.extension() {
        name.push(".");
        name.push(extension);
    }
    path.with_file_name(name)
}

/// Frames as minutes, seconds and tenths.
fn time(frames: u32) -> String {
    let seconds = frames / RATE;
    let tenths = frames % RATE * 10 / RATE;
    format!("{}:{:02}.{tenths}", seconds / 60, seconds % 60)
}

fn failed(path: &Path, error: &io::Error) -> MachineError {
    MachineError(format!("cannot write {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Button;
    use crate::script::Script;

    const A: Pad = Pad(Button::A as u32);
    const NONE: Pad = Pad(0);

    /// Logs the frames in which A is held, saves, and fails on Start.
    #[derive(Default)]
    struct Fake {
        frame: u32,
        saved: Vec<u8>,
        log: Vec<String>,
    }

    impl Machine for Fake {
        fn size(&self) -> (u32, u32) {
            (0, 0)
        }

        fn step(&mut self, pads: [Pad; 2]) -> Result<(), MachineError> {
            if pads[0].held(Button::Start) {
                return Err(MachineError("boom".into()));
            }
            if pads[0].held(Button::A) {
                let saved = self.saved.len();
                self.log.push(format!("a at {}, {saved} saved", self.frame));
                self.saved.push(1);
            }
            self.frame += 1;
            Ok(())
        }

        fn picture(&self) -> &[u8] {
            &[]
        }

        fn take_audio(&mut self, _: &mut Vec<[f32; 2]>) {}

        fn take_log(&mut self) -> Vec<String> {
            std::mem::take(&mut self.log)
        }

        fn reset(&mut self) {
            self.frame = 0;
        }

        fn insert_save(&mut self, bytes: &[u8]) {
            self.saved = bytes.to_vec();
            self.reset();
        }
    }

    /// An empty folder of this test process.
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("rivet-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn changes_and_log_are_written_down() {
        let folder = folder("record");
        let path = folder.join("run.keys");
        let mut recorder = Recorder::new(Box::new(Fake::default()), &path);
        let played = [[NONE, NONE], [A, NONE], [NONE, A], [NONE, A]];
        for pads in played {
            recorder.step(pads).unwrap();
        }
        assert_eq!(recorder.take_log(), ["a at 1, 0 saved"]);
        assert!(recorder.take_log().is_empty());
        recorder.reset();
        let list = std::fs::read_to_string(&path).unwrap();
        let expected = "1 1 a\n# 1, 0:00.0: a at 1, 0 saved\n2 1 none\n2 2 a\n# 4 frames, 0:00.0\n";
        assert_eq!(list, expected);
        let script = Script::parse(&list).unwrap();
        assert_eq!([0, 1, 2, 3].map(|frame| script.pads(frame)), played);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn sticks_are_in_the_list_of_a_game_that_knows_them() {
        let folder = folder("sticks");
        let path = folder.join("run.keys");
        let list = |mut recorder: Recorder| {
            for x in [30, -127] {
                let pad = A.with_stick(Stick { x, up: 1 });
                recorder.step([pad, NONE]).unwrap();
            }
            drop(recorder);
            let list = std::fs::read_to_string(&path).unwrap();
            std::fs::remove_file(&path).unwrap();
            list
        };
        let recorder = || Recorder::new(Box::new(Fake::default()), &path);
        let shown = |line: &&str| !line.starts_with('#');
        let written = |list: &str| list.lines().filter(shown).collect::<Vec<_>>().join("\n");
        let with = list(recorder());
        assert_eq!(written(&with), "0 1 a+stick:30,1\n1 1 a+stick:-127,1");
        assert_eq!(written(&list(recorder().without_sticks())), "0 1 a");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_reset_begins_a_new_list_without_a_saved_game() {
        let folder = folder("takes");
        let path = folder.join("run.keys");
        std::fs::write(&path, "precious").unwrap();
        let mut recorder = Recorder::new(Box::new(Fake::default()), &path);
        for _ in 0..2 {
            recorder.step([A, NONE]).unwrap();
            // The second is that of the window, which closes.
            recorder.reset();
            recorder.reset();
        }
        assert_eq!(std::fs::read(&path).unwrap(), b"precious");
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
        assert!(read("run-2.keys").contains("a at 0, 0 saved"));
        assert_eq!(read("run-2.keys"), read("run-3.keys"));
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 3);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_frame_that_fails_is_in_the_list() {
        let folder = folder("failing");
        let path = folder.join("run");
        let mut recorder = Recorder::new(Box::new(Fake::default()), &path);
        let start = Pad(Button::Start as u32);
        let error = recorder.step([start, NONE]).unwrap_err();
        assert_eq!(error.0, "boom");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "0 1 start\n");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_list_that_cannot_be_written_stops_the_game() {
        let folder = folder("nowhere");
        let path = folder.join("none/run.keys");
        let mut recorder = Recorder::new(Box::new(Fake::default()), &path);
        let error = recorder.step([NONE, NONE]).unwrap_err();
        assert!(error.0.starts_with("cannot write "), "{error}");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn names_and_times() {
        assert_eq!(numbered(Path::new("a/run"), 2), Path::new("a/run-2"));
        assert_eq!(numbered(Path::new("a.b.c"), 10), Path::new("a.b-10.c"));
        assert_eq!(time(3599), "0:59.9");
        assert_eq!(time(3600 + 330), "1:05.5");
    }
}
