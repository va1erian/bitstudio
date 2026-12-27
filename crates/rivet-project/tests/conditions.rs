//! `a && b` and `a || b` where `b` alone decides: the PC still reports an index
//! out of range in `a`, and consoles leave `a` out.

mod common;

use common::{machine, project};
use rivet_machine::Pad;
use rivet_project::{Target, Unsaved};

/// Line 4 reads past the end of `list`, in conditions that do not depend on it.
const DECIDED: [&str; 2] = ["list[i] > 0 || true", "list[i] > 0 && false"];

fn source(condition: &str) -> String {
    format!(
        "let mut list: [u8; 4] = [0; 4];
let mut i: u8 = 9;
on start {{
if {condition} {{ log(1); }} else {{ log(2); }}
}}"
    )
}

/// The manifest of a project of the kind that `target` belongs to.
fn manifest(target: Target) -> Unsaved {
    let kind = if Target::SPACE.contains(&target) {
        "kind = \"3d\"\n"
    } else {
        ""
    };
    let text = format!("title = \"Conditions\"\n{kind}");
    Unsaved::from([("rivet.toml".to_owned(), text.into_bytes())])
}

#[test]
fn both_kinds_of_pc_report_an_index_that_decides_nothing() {
    for target in [Target::Pc, Target::Pc3d] {
        for condition in ["list[i] > 0"].into_iter().chain(DECIDED) {
            let mut pc = machine(&source(condition), &manifest(target), target);
            let error = pc.step([Pad(0); 2]).err().map(|error| error.0);
            assert_eq!(
                error.as_deref(),
                Some("src/main.rv:4: index 9 is out of range for `list` (4 elements)"),
                "{condition} for {target:?}"
            );
        }
    }
}

#[test]
fn consoles_leave_out_what_decides_nothing() {
    for target in [Target::MegaDrive, Target::Snes, Target::Ps1] {
        let reads = |condition: &str| {
            let mut files = manifest(target);
            files.insert("src/main.rv".into(), source(condition).into());
            let program = project(&files)
                .check(target, &files)
                .unwrap_or_else(|problems| panic!("{problems:?}"));
            program.to_string().contains("list[")
        };
        // Where the result does depend on it, the read is there to be seen.
        assert!(reads("list[i] > 0"), "{target:?}");
        for condition in DECIDED {
            assert!(!reads(condition), "{condition} for {target:?}");
        }
    }
}
