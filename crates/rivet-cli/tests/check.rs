//! `rivet check --json` writes what the guide says, one problem on each line.

use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

/// A project in a folder of its own, which is removed again.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Folder {
        let folder =
            std::env::temp_dir().join(format!("rivet-check-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        for (file, text) in files {
            let path = folder.join(file);
            fs::create_dir_all(path.parent().expect("a folder")).expect("created");
            fs::write(path, text).expect("written");
        }
        Folder(folder)
    }

    fn check(&self, options: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_rivet"));
        command.arg("check").arg(&self.0).args(options);
        command.output().expect("it runs")
    }

    /// What `--json` writes; the exit code has to be the one without it, too.
    fn lines(&self) -> Vec<Value> {
        let found = self.check(&["--json"]);
        assert_eq!(found.status.code(), self.check(&[]).status.code());
        assert_eq!(String::from_utf8_lossy(&found.stderr), "");
        let text = String::from_utf8(found.stdout).expect("text");
        let lines: Vec<Value> = text
            .lines()
            .map(|line| serde_json::from_str(line).expect(line))
            .collect();
        let fails = lines.iter().any(|line| line["severity"] == "error");
        assert_eq!(found.status.success(), !fails);
        lines
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const TITLE: (&str, &str) = ("rivet.toml", "title = 'A'\n");

#[test]
fn each_problem_of_a_source_is_a_line() {
    let source = "let mut gold: i16 = 0;
on start {
    /* éé */ log(gol);
    let a: u8 = 300;
}
";
    let folder = Folder::new("source", &[TITLE, ("src/main.rv", source)]);
    let lines = folder.lines();
    assert_eq!(
        lines[0],
        json!({
            "severity": "error",
            "target": "pc",
            "file": "src/main.rv",
            "line": 3,
            "column": 18,
            "end_line": 3,
            "end_column": 21,
            "message": "there is no `gol` here",
            "help": "did you mean `gold`?",
        })
    );
    // Without help there is none.
    assert_eq!(lines.last().expect("some").get("help"), None);
    // They are those that people see, in the same order.
    let shown = String::from_utf8(folder.check(&[]).stderr).expect("text");
    let mut rest = shown.as_str();
    for line in &lines {
        let place = format!(
            "{}:{}:{}: ",
            line["file"].as_str().expect("a file"),
            line["line"],
            line["column"]
        );
        let text = place + line["message"].as_str().expect("a message");
        rest = rest
            .split_once(&text)
            .unwrap_or_else(|| panic!("{text} is not in {shown}"))
            .1;
        if let Some(help) = line.get("help") {
            assert!(rest.starts_with(&format!("\n    {}", help.as_str().expect("text"))));
        }
    }
    let count = shown
        .lines()
        .filter(|line| !line.starts_with("    "))
        .count();
    assert_eq!(count, lines.len());
}

#[test]
fn maps_and_settings_have_places_too() {
    let main = "let M = map(\"a.map\"); on start { things.open(M); }";
    let map = "map 2 1\n1 2\nthing go 1 1\n";
    let folder = Folder::new("map", &[TITLE, ("src/main.rv", main), ("a.map", map)]);
    assert_eq!(
        folder.lines(),
        [json!({
            "severity": "error",
            "target": "pc",
            "file": "a.map",
            "line": 3,
            "column": 1,
            "end_line": 3,
            "end_column": 13,
            "message": "there is no thing `go`",
        })]
    );
    let settings = "title = 'A'\ntargets = ['pc', 'ps1']\n";
    let folder = Folder::new("settings", &[("rivet.toml", settings), ("src/main.rv", "")]);
    assert_eq!(
        folder.lines(),
        [json!({
            "severity": "error",
            "file": "rivet.toml",
            "line": 2,
            "column": 18,
            "end_line": 2,
            "end_column": 23,
            "message": "`ps1` is no target of a 2d project; there are `pc`, `md`, `snes`",
        })]
    );
    let font = "title = 'A'\n[font]\nfile = 'none.png'\n";
    let folder = Folder::new("font", &[("rivet.toml", font), ("src/main.rv", "")]);
    let lines = folder.lines();
    let message = lines[0]["message"].as_str().expect("a message");
    assert!(message.starts_with("rivet.toml: `[font]`"), "{message}");
    assert_eq!(lines[0].get("file"), None);
}

#[test]
fn a_mistake_that_only_one_machine_or_the_tests_have_says_so() {
    let wide = "let A: [u8; (screen.width - 300) as u16] = [1; 20]; on start { log(A[0] as i32); }";
    let folder = Folder::new("one", &[TITLE, ("src/main.rv", wide)]);
    assert_eq!(folder.lines()[0]["target"], "snes");
    let tests = [
        TITLE,
        ("src/main.rv", ""),
        ("tests/a.rv", "test \"a\" { expect(1); }"),
    ];
    let lines = Folder::new("tests", &tests).lines();
    assert_eq!(
        (&lines[0]["file"], &lines[0]["target"]),
        (&json!("tests/a.rv"), &json!("pc"))
    );
}

#[test]
fn warnings_are_shown_and_nothing_fails() {
    let source = "fn idle() { }\nfn tested() { }\non start { }\n";
    let test = "test \"a\" { tested(); }";
    let files = [TITLE, ("src/main.rv", source), ("tests/a.rv", test)];
    let folder = Folder::new("warning", &files);
    assert_eq!(
        folder.lines(),
        [json!({
            "severity": "warning",
            "file": "src/main.rv",
            "line": 1,
            "column": 4,
            "end_line": 1,
            "end_column": 8,
            "message": "nothing uses the function `idle`",
            "help": "remove it, or call it `_idle` to keep it",
        })]
    );
    let shown = String::from_utf8(folder.check(&[]).stdout).expect("text");
    let begin = "src/main.rv:1:4: warning: nothing uses the function `idle`\n    remove it";
    assert!(
        shown.starts_with(begin) && shown.ends_with("\n1 warning\n"),
        "{shown}"
    );
}

#[test]
fn no_problems_are_no_lines() {
    let folder = Folder::new("none", &[TITLE, ("src/main.rv", "on start { log(1); }")]);
    assert_eq!(folder.lines(), Vec::<Value>::new());
    assert_eq!(folder.check(&[]).stdout, b"no problems\n");
}
