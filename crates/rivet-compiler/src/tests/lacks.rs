//! What a program asks for and does not get is told: by the compiler where it can know it,
//! and otherwise by the program to a machine that listens.

use rivet_mir::space::Lack;
use rivet_mir::{HalOp, Target};

use super::figures::Figures;
use super::levels::calls;
use super::{options, run};
use crate::{Files, Source, compile, warnings};

const FIGURES: &str =
    "let WALKER = figure(\"walker.figure\"); let GUARD = figure(\"guard.figure\");
    let mut hero: Entity = none;";

fn source(text: &str) -> [Source; 1] {
    let name = "main.rv".into();
    let text = format!("{FIGURES}\n{text}");
    [Source { name, text }]
}

/// What the compiler says of the figures in a program, with the code that it says it of.
fn warned(text: &str) -> Vec<(String, String)> {
    let sources = source(text);
    let mut said = Target::SPACE.map(|target| {
        let found = warnings(&sources, 1, &Figures, &options(target));
        let found = found.unwrap_or_else(|problems| panic!("{problems:#?}"));
        let at = |span: rivet_syntax::Span| {
            sources[0].text[span.start as usize..span.end as usize].to_owned()
        };
        let found = found.unable.into_iter();
        let said = found.map(|one| (at(one.at.span().expect("in the source")), one.message));
        said.collect::<Vec<_>>()
    });
    assert_eq!(said[0], said[1], "the machines have the same figures");
    std::mem::take(&mut said[0])
}

/// Which lacks a program tells in so many rounds.
fn told(text: &str, target: Target, rounds: u32) -> Vec<Option<Lack>> {
    let program = compile(&source(text), &Figures, &options(target));
    let program = program.unwrap_or_else(|problems| panic!("{problems:#?}"));
    let recorder = run(&program, rounds, &[]);
    let told = calls(&recorder, HalOp::Lack);
    told.iter().map(|of| Lack::numbered(of[0] as u8)).collect()
}

#[test]
fn a_new_figure_that_cannot_do_what_it_is_to_do_is_a_warning() {
    let said = "`WALKER` has no movement `guard`, so it does its first one, `stand`";
    let wanted = [("movement(\"guard\")".to_owned(), said.to_owned())];
    for code in [
        "hero = spawn(Pos { }, Figure { figure: WALKER, plays: movement(\"guard\") });",
        "hero = spawn(Figure { plays: movement(\"guard\"), tick: 3, figure: WALKER });",
        "hero = spawn(Pos { }); hero.add(Figure { figure: WALKER, plays: movement(\"guard\") });",
        // The first figure of a program is the one that a `Figure` has without another.
        "hero = spawn(Figure { plays: movement(\"guard\") });",
    ] {
        assert_eq!(warned(&format!("on start {{ {code} }}")), wanted, "{code}");
    }
    // A constant is as good as what it stands for.
    let code = "let WHO = WALKER; let DOES = movement(\"guard\");
        on start { hero = spawn(Figure { figure: WHO, plays: DOES }); }";
    assert_eq!(warned(code), [("DOES".to_owned(), said.to_owned())]);
    // Each place is told, and in order.
    let code = "fn late() { spawn(Figure { figure: WALKER, plays: movement(\"strike\") }); }
        on start { late(); spawn(Figure { figure: WALKER, plays: movement(\"guard\") }); }";
    let places: Vec<String> = warned(code).into_iter().map(|(at, _)| at).collect();
    assert_eq!(places, ["movement(\"strike\")", "movement(\"guard\")"]);
}

#[test]
fn nothing_is_said_of_what_a_figure_has_or_nobody_knows() {
    for code in [
        "hero = spawn(Figure { figure: WALKER, plays: movement(\"fall\") });",
        // Those of another figure that it takes are its own.
        "hero = spawn(Figure { figure: GUARD, plays: movement(\"walk\") });",
        "hero = spawn(Figure { figure: WALKER });",
        "let mut who = WALKER; if pad.a { who = GUARD; }
         hero = spawn(Figure { figure: who, plays: movement(\"guard\") });",
        "hero = spawn(Figure { figure: WALKER }); hero[Figure].plays = movement(\"guard\");",
    ] {
        assert_eq!(warned(&format!("on start {{ {code} }}")), [], "{code}");
    }
    // What a game keeps for itself plays nothing.
    let code = "struct Wish { figure: figure, plays: movement }
        on start { hero = spawn(Wish { figure: WALKER, plays: movement(\"guard\") }); }";
    assert_eq!(warned(code), []);
}

#[test]
fn the_pc_is_told_as_long_as_a_figure_does_something_else() {
    let code = "on start { hero = spawn(Pos { }, Figure { figure: WALKER }); }
        let mut round: i32 = 0;
        system each {
            round += 1;
            if round == 2 { hero[Figure].plays = movement(\"guard\"); }
            if round == 5 { hero[Figure].plays = movement(\"walk\"); }
        }";
    // Rounds 2, 3 and 4.
    assert_eq!(told(code, Target::Pc3d, 7), [Some(Lack::Movement); 3]);
    // A console has nobody to tell, and pays nothing for it.
    assert_eq!(told(code, Target::Ps1, 7), []);
}

#[test]
fn the_pc_is_told_of_a_fifth_lamp() {
    let lamps = |count: usize, reach: &str| {
        let lamp = format!("space.lamp(vec(0.0, 1.0, 5.0), {reach}, color(255, 0, 0));");
        format!("system shine {{ {} }}", lamp.repeat(count))
    };
    assert_eq!(told(&lamps(4, "5.0"), Target::Pc3d, 3), []);
    assert_eq!(told(&lamps(5, "5.0"), Target::Pc3d, 1), [Some(Lack::Lamp)]);
    assert_eq!(told(&lamps(6, "5.0"), Target::Ps1, 1), []);
    // One without a reach is none, however many there are.
    let none = lamps(4, "5.0").replace('}', "space.lamp(hero[Pos].at, 0.0, color(1, 1, 1)); }");
    let none = format!("on start {{ hero = spawn(Pos {{ }}); }} {none}");
    assert_eq!(told(&none, Target::Pc3d, 1), []);
}

/// A figure in 16 parts with so many movements of 128 poses, all of them different. Half of
/// the parts are off, which counts as much.
struct Crowd(usize);

impl Files for Crowd {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        if !path.ends_with(".figure") {
            return Figures.read(path);
        }
        let mut text = String::new();
        for part in 0..16 {
            text += &format!("part p{part} 0 0 0\n");
        }
        for pose in 0..self.0 * 128 {
            if pose % 128 == 0 {
                text += &format!("move m{}\n", pose / 128);
            }
            text += &format!("pose 1 p0={},{},0", pose % 360, pose / 360);
            text += &(8..16)
                .map(|part| format!(" p{part}=off"))
                .collect::<String>();
            text += "\n";
        }
        Ok(text.into())
    }
}

#[test]
fn as_many_parts_of_poses_fit_as_a_number_counts() {
    let text = "let MANY = figure(\"many.figure\");\non start { spawn(Figure { figure: MANY }); }";
    let build = |moves| {
        let source = Source {
            name: "main.rv".into(),
            text: text.into(),
        };
        compile(&[source], &Crowd(moves), &options(Target::Pc3d))
    };
    // 31 movements in 16 parts are 63,488 of them.
    assert!(build(31).is_ok());
    let problems = build(32).expect_err("65,536 are one too many");
    let said: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
    let wanted = "the poses of the figures take more than 65535 numbers in a table";
    assert_eq!(said, [wanted]);
}
