//! `rivet map` writes the picture of every tour that has one, whatever is wrong with others.

use std::fs;
use std::process::Command;

const TOURS: &str = "test \"first\" { wait(2); shot(0, 0); }
    test \"blind\" { wait(2); }
    test \"wrong\" { expect(1 == 2); }
    test \"FIRST\" { shot(0, 0); }
    test \"last\" { shot(0, 0); shot(320, 0); }";

#[test]
fn a_bad_tour_does_not_stop_the_others() {
    let folder = std::env::temp_dir().join(format!("rivet-map-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    let files = [
        ("rivet.toml", "title = \"T\"\ntargets = [\"pc\"]"),
        ("src/main.rv", "system s {}"),
        ("tours/main.rv", TOURS),
    ];
    for (file, text) in files {
        let path = folder.join(file);
        fs::create_dir_all(path.parent().expect("a folder")).expect("created");
        fs::write(path, text).expect("written");
    }
    let mut command = Command::new(env!("CARGO_BIN_EXE_rivet"));
    let out = command.arg("map").arg(&folder).output().expect("it runs");
    let written = fs::read_dir(folder.join("build/maps")).map(|files| {
        let names = files.map(|file| file.expect("a file").file_name().into_string());
        let mut names: Vec<_> = names.map(|name| name.expect("text")).collect();
        names.sort();
        names
    });
    fs::remove_dir_all(&folder).expect("removed");
    let told = String::from_utf8_lossy(&out.stdout);
    assert_eq!(written.expect(&told), ["first.png", "last.png"]);
    assert!(told.contains("last.png (640x224)"), "{told}");
    for name in ["blind", "wrong", "FIRST"] {
        assert!(told.contains(&format!("FAILED {name}")), "{told}");
    }
    assert!(!out.status.success());
    let end = String::from_utf8_lossy(&out.stderr);
    assert!(end.contains("3 of 5 tours failed"), "{end}");
}
