//! Random programs, run compiled on strict processors and by the reference interpreter:
//! every global must end up the same.

mod common;
// The programs know no machine, so those for the 68000 will do.
#[path = "../../rivet-m68k/tests/common/generate.rs"]
mod generate;

use common::{BASE, Cpu};
use rivet_mips::{Item, Linked, MATH, Processor, Section, generate as compile, link, parse};
use rivet_mir::interp::{Interp, NoHal};
use rivet_mir::{BinOp, Expr, Func, FuncId, Global, GlobalId, LocalId, Program, Stmt, Ty};

const PROCESSORS: [Processor; 2] = [Processor::R3000, Processor::Vr4300];

fn build(program: &Program, processor: Processor) -> Linked {
    let mut items = compile(program).expect("it compiles");
    items.push(Item::Section(Section::Text));
    items.extend(parse(MATH).expect("the division is right"));
    link(items, BASE, processor).unwrap_or_else(|e| panic!("{e}\n{program}"))
}

fn global(cpu: &Cpu, linked: &Linked, program: &Program, index: usize) -> Vec<i32> {
    let global = &program.globals[index];
    let (at, bytes) = (linked.symbols[&format!("g{index}")], global.ty.bytes());
    let all = 0..u32::from(global.len.unwrap_or(1));
    let value = |i| cpu.read(at + i * bytes, bytes);
    all.map(|i| match global.ty {
        Ty::I16 => i32::from(value(i) as i16),
        _ => value(i) as i32,
    })
    .collect()
}

fn check(program: &Program, what: &str) {
    let mut interp = Interp::new(program, NoHal);
    interp.call(program.entry, &[]);
    for processor in PROCESSORS {
        check_on(processor, program, &interp.globals, what);
    }
}

fn check_on(processor: Processor, program: &Program, globals: &[Vec<i32>], what: &str) {
    let linked = build(program, processor);
    let mut cpu = Cpu::new(&linked.bytes, processor);
    for word in (linked.bss..linked.end).step_by(4) {
        cpu.write(word, 4, 0);
    }
    cpu.call(&linked.symbols, "game_entry", &[]);
    for (i, expected) in globals.iter().enumerate() {
        let actual = global(&cpu, &linked, program, i);
        assert!(
            actual == *expected,
            "{what} on {processor:?}: global {i} is {actual:?} and not {expected:?}\n{program}\n{}",
            linked.listing
        );
    }
}

/// `RIVET_SEEDS=from..to` runs other or more programs.
#[test]
fn random_programs_match_the_interpreter() {
    let range = std::env::var("RIVET_SEEDS").ok().and_then(|s| {
        let (from, to) = s.split_once("..")?;
        Some(from.parse().ok()?..to.parse().ok()?)
    });
    for seed in range.unwrap_or(0..1500u64) {
        check(&generate::program(seed), &format!("seed {seed}"));
    }
}

/// The assembly routine against the definition, where its ways through part.
#[test]
fn fixed_point_division_is_exact() {
    let source = format!(
        "run: move t8, a0\n move t9, a1\n move a2, ra\n jal __fix_div\n move v0, t8\n jr a2\n{MATH}"
    );
    let linked =
        link(parse(&source).expect("it parses"), BASE, Processor::R3000).expect("it links");
    let mut cpu = Cpu::new(&linked.bytes, Processor::R3000);
    let edges = [
        0,
        1,
        2,
        3,
        0x7FFF,
        0xFFFF,
        0x1_0000,
        0x1_0001,
        0x2_8000,
        0x1234_5678,
    ];
    let edges = edges
        .into_iter()
        .chain([0x4000_0001, 0x7FFF_FFFF, i32::MIN]);
    let values: Vec<i32> = edges.flat_map(|n| [n, n.wrapping_neg()]).collect();
    for &a in &values {
        for &b in &values {
            let expected = rivet_mir::interp::binary(BinOp::FixDiv, Ty::I32, a, b);
            let found = cpu.call(&linked.symbols, "run", &[a as u32, b as u32]);
            assert_eq!(found as i32, expected, "{a} / {b}");
        }
    }
}

/// Arrays that the global pointer does not reach, on both sides of it.
#[test]
fn large_arrays_are_reached_too() {
    let array = |name: &str, init| Global {
        name: name.into(),
        ty: Ty::I32,
        len: Some(20_000),
        init,
    };
    let number = |n| Expr::Const(n, Ty::I32);
    let at = |n| Expr::Const(n, Ty::U16);
    let element = |id, n| Expr::Elem(GlobalId(id), Box::new(at(n)));
    let later = Expr::Binary(
        BinOp::Add,
        Ty::U16,
        Box::new(Expr::Local(LocalId(0))),
        Box::new(at(9000)),
    );
    let read = Expr::Elem(GlobalId(0), Box::new(later.clone()));
    let mut program = generate::program(1);
    program.globals = vec![array("filled", vec![7; 20_000]), array("empty", Vec::new())];
    program.funcs = vec![Func {
        name: "main".into(),
        params: 0,
        locals: vec![Ty::U16],
        ret: None,
        body: vec![
            Stmt::SetLocal(LocalId(0), at(9999)),
            Stmt::SetElem(GlobalId(0), later.clone(), number(-5)),
            Stmt::SetElem(GlobalId(1), at(19_999), element(0, 19_999)),
            Stmt::SetElem(GlobalId(1), later, read),
        ],
    }];
    program.entry = FuncId(0);
    check(&program, "large arrays");
}
