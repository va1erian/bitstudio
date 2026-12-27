//! A program written for these tests, and short ways to drive it.

use rivet_machine::Pad;
use rivet_pc::debug::{Breakpoint, Condition, Debugger, Go, Outcome, Path, Reason};
use rivet_project::{Project, TEMPLATES};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

/// The program; `//@name` marks the lines the tests speak of.
pub const PROGRAM: &str = "\
enum Mode { Idle, Busy }
struct Ball { speed: i16 = 2, hits: u8 }
struct Mark {}
struct Score { points: i32, bonus: i32 }

let mut score = Score { bonus: 5 };
let mut mode: Mode = Mode::Idle;
let mut frames: u16 = 0;
let mut cells: [u8; 4] = [1, 2, 3, 4];
let mut ratio: fix = 1.5;
let mut hero: Entity = none;

fn hit(n: i32);

on hit(n) {
    score.points += n;                              //@handler
}
                                                    //@blank-before-twice
fn twice(n: i32) -> i32 {                           //@twice-header
    let out = n * 2;                                //@twice-body
    out                                             //@twice-result
}

fn say(n: i32) {
    log(n);                                         //@say-body
}

on start {                                          //@start-header
    hero = spawn(Pos { x: 10.0, y: 20.0 }, Ball { speed: 3 });
    spawn(Pos {}, Ball {}, Mark);                   //@second-spawn
    ratio += 0.25;
}

system count {                                      //@count-header
    frames += 1;                                    //@count-first
    let a = twice(frames as i32);                   //@call
                                                    //@blank-in-count
    let a = a + 1;                                  //@shadow
    hit(a);                                         //@hit
    say(a);                                         //@count-last
}

system drift {
    for (me: Entity, at: mut Pos, ball: mut Ball, !Mark) {   //@query
        ball.hits += 1;                             //@query-body
        at.x += ball.speed as fix;                  //@query-next
    }
}

system pick {
    match mode {                                    //@match
        Mode::Idle => score.bonus += 1,             //@arm-idle
        Mode::Busy => score.bonus += 2,             //@arm-busy
    }
    if frames == 1 {                                //@if
        cells[0] = 9;
    } else if frames == 3 {                         //@else-if
        mode = Mode::Busy;                          //@else-body
    }
}

system ask if frames == 2 {                        //@ask-header
    run(slow);                                      //@ask
}

system reap if frames == 4 {
    for (marked: Entity, Mark) {
        marked.despawn();                           //@despawn
    }
}

fn slow() {
    let before = frames;                            //@slow-first
    wait(3);                                        //@wait
    log(before as i32);                             //@after-wait
}
";

/// The line marked `//@name` in `source`.
pub fn line_in(source: &str, name: &str) -> u32 {
    let mark = format!("//@{name}");
    let at = source.lines().position(|l| l.trim_end().ends_with(&mark));
    at.unwrap_or_else(|| panic!("no mark {name}")) as u32 + 1
}

pub fn line(name: &str) -> u32 {
    line_in(PROGRAM, name)
}

/// Builds a project whose only source is `source` for debugging.
pub fn debugger_of(source: &str) -> Debugger {
    debugger_in("title = \"Debugged\"\n", source)
}

/// The same with a manifest.
pub fn debugger_in(manifest: &str, source: &str) -> Debugger {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let name = format!("rivet-debugger-{}-{number}", std::process::id());
    let folder = Folder(std::env::temp_dir().join(name));
    let _ = std::fs::remove_dir_all(&folder.0);
    let template = TEMPLATES
        .iter()
        .find(|t| t.id == "empty")
        .expect("it exists");
    template.create(&folder.0, "Debugged").expect("created");
    std::fs::write(folder.0.join("src/main.rv"), source).expect("written");
    std::fs::write(folder.0.join("rivet.toml"), manifest).expect("written");
    let project = Project::open(&folder.0).expect("it opens");
    let image = project.build_debug();
    Debugger::new(image.unwrap_or_else(|problems| panic!("{problems:#?}")))
}

pub fn debugger() -> Debugger {
    debugger_of(PROGRAM)
}

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn breakpoint(line: u32) -> Breakpoint {
    Breakpoint {
        file: "src/main.rv".into(),
        line,
        condition: None,
    }
}

pub fn when(line: u32, condition: &str) -> Breakpoint {
    Breakpoint {
        condition: Some(Condition::parse(condition).expect("a condition")),
        ..breakpoint(line)
    }
}

/// Runs on over ends of frames until something stops the program; returns why
/// and how many frames ended before.
pub fn stop_after(debugger: &mut Debugger) -> (Reason, u32) {
    for frames in 0..100 {
        match debugger.run([Pad(0); 2]) {
            Outcome::Stopped(reason) => return (reason, frames),
            Outcome::Frame => {}
            Outcome::Interrupted => panic!("nobody interrupts"),
        }
    }
    panic!("nothing stops the program");
}

pub fn stop(debugger: &mut Debugger) -> Reason {
    stop_after(debugger).0
}

/// The innermost function and its line.
pub fn here(debugger: &Debugger) -> (String, u32) {
    let stack = debugger.stack();
    let frame = stack.first().expect("in a function of the program");
    (frame.name.clone(), frame.line)
}

/// The whole stack as names and lines, the innermost first.
pub fn stack(debugger: &Debugger) -> Vec<(String, u32)> {
    let frames = debugger.stack().into_iter();
    frames.map(|f| (f.name, f.line)).collect()
}

/// Where `name` is, for comparing with [`here`].
pub fn place(function: &str, name: &str) -> (String, u32) {
    (function.to_owned(), line(name))
}

pub fn step(debugger: &mut Debugger, go: Go) -> (String, u32) {
    debugger.go(go);
    assert_eq!(stop(debugger), Reason::Step);
    here(debugger)
}

/// Runs to the first stop at the line marked `name`.
pub fn run_to(debugger: &mut Debugger, name: &str) {
    debugger.set_breakpoints(&[breakpoint(line(name))]);
    assert_eq!(stop(debugger), Reason::Breakpoint(0), "{name}");
    debugger.set_breakpoints(&[]);
}

/// The value of a path in the innermost frame, or the message against it.
pub fn show(debugger: &Debugger, path: &str) -> String {
    let path = Path::parse(path).expect("a path");
    match debugger.evaluate(&path, 0) {
        Ok(variable) => variable.value,
        Err(message) => message,
    }
}
