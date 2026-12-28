//! The stages of 3D projects: which meshes and textures come and go together.

use rivet_mir::{HalOp, Program, Target};
use rivet_syntax::Diagnostic;

use super::{Project, levels, options, run};
use crate::{Files, Source, compile};

/// Two levels that share a crate, and the files of the other tests.
struct Both;

impl Files for Both {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let hall = "mesh room room.mesh\nmesh crate crate.mesh\n";
        let yard = "mesh ramp ramp.mesh\nmesh crate crate.mesh\n";
        match path {
            "hall.level" => Ok(hall.into()),
            "yard.level" => Ok(yard.into()),
            _ => (Project.read(path)).or_else(|_| levels::Project("").read(path)),
        }
    }
}

fn try_compile(source: &str) -> Result<Program, Vec<Diagnostic>> {
    let sources = [Source {
        name: "main.rv".into(),
        text: source.into(),
    }];
    compile(&sources, &Both, &options(Target::Ps1))
}

#[track_caller]
fn compiled(source: &str) -> Program {
    let program = try_compile(source).unwrap_or_else(|problems| panic!("{problems:#?}"));
    assert!(program.assets.space.is_valid());
    program
}

fn messages(source: &str) -> Vec<String> {
    let problems = try_compile(source).expect_err("it has a problem");
    problems.into_iter().map(|p| p.message).collect()
}

/// Meshes 0 and 1 are the hall's, 2 and 1 the yard's, and 3 is the picture's.
const LEVELS: &str = "let HALL = level(\"hall.level\"); let YARD = level(\"yard.level\");
    let FIRE = texture(\"a.png\");";

#[test]
fn a_stage_has_what_its_assets_have() {
    let source = format!("{LEVELS} let IN = stage(HALL); let OUT: stage = stage(FIRE, YARD);");
    let space = compiled(&source).assets.space;
    assert_eq!(space.stages, [vec![0, 1], vec![1, 2, 3]]);
    assert_eq!(space.textures_there(&space.there_in(0)), [false]);
    assert_eq!(space.textures_there(&space.there_in(1)), [true]);
}

#[test]
fn what_an_asset_of_no_stage_has_is_always_there() {
    let source = format!("{LEVELS} let IN = stage(HALL); let CRATE = mesh(\"crate.mesh\");");
    let space = compiled(&source).assets.space;
    assert_eq!(space.stages, [vec![0]]);
    assert_eq!(space.always_there(), [false, true, true, true]);
}

/// By whatever way: directly, over another one, and written before or behind it.
#[test]
fn a_stage_has_what_the_stages_in_it_have() {
    let source = format!(
        "{LEVELS} let ALL = stage(MORE, FIRE); let MORE = stage(YARD, IN); let IN = stage(HALL);"
    );
    let space = compiled(&source).assets.space;
    assert_eq!(space.stages, [vec![0, 1, 2, 3], vec![0, 1, 2], vec![0, 1]]);
}

#[test]
fn no_stage_is_in_itself() {
    let circles = [
        "let A = stage(HALL, A);",
        "let A = stage(HALL, B); let B = stage(C); let C = stage(A);",
        // Those that lead into a circle are not in it.
        "let IN = stage(A); let A = stage(B); let B = stage(HALL, A);",
    ];
    for circle in circles {
        let found = messages(&format!("{LEVELS} {circle}"));
        assert_eq!(found, ["this stage would be in itself"], "{circle}");
    }
    // What is wrong in one is said once, however many have it.
    let found = messages(&format!(
        "{LEVELS} let IN = stage(OUT); let ON = stage(OUT); let OUT = stage(NONE);"
    ));
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn stages_can_come_before_what_they_name() {
    let source = format!("let IN = stage(HALL); {LEVELS}");
    assert_eq!(compiled(&source).assets.space.stages, [vec![0]]);
}

#[test]
fn a_program_asks_for_a_stage_by_its_number() {
    let source = format!(
        "{LEVELS} let IN = stage(HALL); let OUT = stage(YARD); let ALL: [stage; 2] = [OUT, IN];
        on start {{ screen.stage(OUT); screen.stage(ALL[1]); }}"
    );
    let calls = run(&compiled(&source), 0, &[]).calls;
    let asked = calls.iter().filter(|(op, _)| *op == HalOp::Stage);
    let asked: Vec<i32> = asked.map(|(_, args)| args[0]).collect();
    assert_eq!(asked, [1, 0]);
}

#[test]
fn mistakes_are_reported_once() {
    let names =
        "`stage` takes the names of levels, figures, meshes and textures, and of other stages";
    let missing = "there is no `level`, `figure`, `mesh`, `texture` or `stage` `NONE`";
    for (stage, message) in [("stage(1)", names), ("stage(NONE)", missing)] {
        let found = messages(&format!("{LEVELS} let IN = {stage};"));
        assert_eq!(found, [message], "{stage}");
    }
    // A file with a problem is not reported again by the stage that names it.
    let found = messages("let BAD = mesh(\"bad.mesh\"); let IN = stage(BAD);");
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn there_are_not_more_stages_than_a_number_has_room_for() {
    let stages = |count: usize| {
        let stages = (0..count).map(|n| format!("let S{n} = stage(HALL);\n"));
        format!("{LEVELS} {}", stages.collect::<String>())
    };
    assert_eq!(compiled(&stages(128)).assets.space.stages.len(), 128);
    let found = messages(&stages(129));
    assert_eq!(found, ["a program has at most 128 stages"]);
}
