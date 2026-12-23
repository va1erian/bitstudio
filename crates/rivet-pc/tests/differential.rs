//! The virtual machine against the reference interpreter.

mod common;
#[path = "differential/generate.rs"]
mod generate;

use common::*;
use rivet_machine::Machine;
use rivet_mir::interp::{Hal, Interp, binary, compare, unary};
use rivet_mir::{BinOp, CmpOp, HalOp, Program, Ty, UnOp};
use rivet_pc::Image;

/// Records what is logged and stops at the end of the frame.
#[derive(Default)]
struct Recorder(Vec<i32>);

impl Hal for Recorder {
    fn call(&mut self, op: HalOp, args: &[i32]) -> Option<i32> {
        match op {
            HalOp::Log => {
                self.0.push(args[0]);
                Some(0)
            }
            HalOp::EndFrame => None,
            _ => Some(0),
        }
    }
}

fn interpreted(program: &Program) -> Vec<i32> {
    let mut interp = Interp::new(program, Recorder::default());
    interp.call(program.entry, &[]);
    interp.hal.0
}

#[test]
fn random_programs_behave_like_the_interpreter() {
    for seed in 0..3000 {
        let program = generate::program(seed);
        assert_eq!(logged(&program), interpreted(&program), "seed {seed}");
    }
}

#[test]
fn random_programs_survive_a_round_trip_through_a_file() {
    for seed in 0..100 {
        let image = rivet_pc::build(&generate::program(seed)).expect("builds");
        assert_eq!(Image::from_bytes(&image.to_bytes()), Ok(image));
    }
}

/// Every operator on every pair of edge values, with variable and constant
/// operands (which use different instructions).
#[test]
fn operators_match_on_edge_values() {
    use BinOp::*;
    for ty in generate::TYPES {
        let values: Vec<i32> = [0, 1, -1, 2, 3, 7, 15, 31, i64::from(i32::MIN)]
            .into_iter()
            .chain([i64::from(i32::MAX), 127, 128, 255, 256, 32767, 32768])
            .chain([-32768, 65535, 65536, -65536])
            .map(|v| ty.wrap(v))
            .collect();
        let mut body = Vec::new();
        let mut expected = Vec::new();
        for &a in &values {
            body.push(set(0, c(a, ty)));
            for op in [UnOp::Neg, UnOp::Not, UnOp::IsZero] {
                let result = rivet_mir::Expr::Unary(op, Box::new(local(0)));
                body.push(log(cast(Ty::I32, result)));
                expected.push(unary(op, ty, a));
            }
            for to in generate::TYPES {
                body.push(log(cast(Ty::I32, cast(to, local(0)))));
                expected.push(to.wrap(i64::from(a)));
            }
            for &b in &values {
                body.push(set(1, c(b, ty)));
                let mut ops = vec![Add, Sub, Mul, Div, Rem, And, Or, Xor];
                if ty == Ty::I32 {
                    ops.extend([FixMul, FixDiv]);
                }
                for op in ops {
                    let want = binary(op, ty, a, b);
                    for expr in [
                        bin(op, ty, local(0), local(1)),
                        bin(op, ty, local(0), c(b, ty)),
                        bin(op, ty, c(a, ty), local(1)),
                    ] {
                        body.push(log(cast(Ty::I32, expr)));
                        expected.push(want);
                    }
                }
                for op in [
                    CmpOp::Eq,
                    CmpOp::Ne,
                    CmpOp::Lt,
                    CmpOp::Le,
                    CmpOp::Gt,
                    CmpOp::Ge,
                ] {
                    for right in [local(1), c(b, ty)] {
                        let test = cmp(op, ty, local(0), right);
                        body.push(log(cast(Ty::I32, test.clone())));
                        let yes = vec![log(int(1))];
                        body.push(rivet_mir::Stmt::If(test, yes, vec![log(int(0))]));
                        let want = i32::from(compare(op, a, b));
                        expected.extend([want, want]);
                    }
                }
            }
            for count in 0..ty.bytes() as i32 * 8 {
                body.push(set(2, c(count, Ty::U16)));
                for op in [Shl, Shr] {
                    for right in [local(2), c(count, Ty::U16)] {
                        body.push(log(cast(Ty::I32, bin(op, ty, local(0), right))));
                        expected.push(binary(op, ty, a, count));
                    }
                }
            }
        }
        // The log queue is bounded, so end a frame every few hundred lines.
        let mut frames = Vec::new();
        let mut since = 0;
        for stmt in body {
            since += 1;
            frames.push(stmt);
            if since == 500 {
                frames.push(end_frame());
                since = 0;
            }
        }
        frames.push(forever(vec![end_frame()]));
        let program = program(vec![func("main", 0, &[ty, ty, Ty::U16], None, frames)]);
        let mut vm = machine(&program);
        let mut got: Vec<i32> = Vec::new();
        while got.len() < expected.len() {
            step(&mut vm);
            let lines = vm.take_log();
            assert!(!lines.is_empty(), "{ty:?}: the log stopped early");
            got.extend(lines.iter().map(|l| l.parse::<i32>().expect("a number")));
        }
        for (i, (got, want)) in got.iter().zip(&expected).enumerate() {
            assert_eq!(got, want, "{ty:?}: result {i}");
        }
        assert_eq!(got.len(), expected.len());
    }
}
