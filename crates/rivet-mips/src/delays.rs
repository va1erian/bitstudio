//! What the processor wants between instructions.
//!
//! It runs the instruction behind a jump before it goes there, and the one behind a
//! load before the value has come (psx-spx, `cpuspecifications.md`, "Caution - Load
//! Delay" and "jumps and branches"). The second processor of a PlayStation wants more of the same. The
//! code given to [`fill`] ignores all of it.
//!
//! The processor of a Nintendo 64 waits by itself for what is not there yet, but for the
//! slot behind a jump and for `hi` and `lo` (VR4300 user's manual, chapter 4 and "MFHI").

use crate::{Inst, Item, Processor, Reg};

/// How many instructions must stand between fetching a result of `hi` or `lo` and
/// starting the next such work, or the fetched one may be the new (MIPS R3000
/// manual, "HI and LO"; assemblers for this processor keep the same distance).
const AFTER_FETCH: usize = 2;

/// How many must stand between giving something to the second processor and using it
/// there. None of its instructions may be behind a jump (psx-spx,
/// `geometrytransformationenginegte.md`, "GTE Load Delay Slots").
const AFTER_SUPPLY: usize = 2;

/// Puts the instruction before each jump behind it where that changes nothing, and
/// `nop` wherever something has to stand.
pub(crate) fn fill(items: Vec<Item>, processor: Processor) -> Vec<Item> {
    let waits = processor == Processor::Vr4300;
    let mut out = Vec::with_capacity(items.len() * 5 / 4);
    for item in items {
        match item {
            Item::Inst(inst) if inst.jumps() => jump(&mut out, inst, waits),
            Item::Inst(inst) => push(&mut out, inst, waits),
            other => out.push(other),
        }
    }
    out
}

/// The instructions that run just before the end of `out`, the last one first.
fn before(out: &[Item]) -> impl Iterator<Item = &Inst> {
    let near = out.iter().rev().filter(|i| !matches!(i, Item::Label(_)));
    near.map_while(|item| match item {
        Item::Inst(inst) => Some(inst),
        _ => None,
    })
}

/// Whether `inst` wants what the instruction before it only just loads, on a processor that
/// does not wait for it.
fn too_soon(out: &[Item], inst: &Inst, waits: bool) -> bool {
    if waits {
        return false;
    }
    let last = before(out).next().filter(|last| last.is_late());
    let loaded = last.and_then(Inst::writes);
    loaded.is_some_and(|reg| inst.reads(reg) || inst.writes() == Some(reg))
}

fn push(out: &mut Vec<Item>, inst: Inst, waits: bool) {
    if too_soon(out, &inst, waits) {
        out.push(Item::Inst(Inst::NOP));
    }
    if matches!(inst, Inst::MulDiv(..)) {
        let fetch = |i: &Inst| matches!(i, Inst::Mfhi(_) | Inst::Mflo(_));
        keep_away(out, AFTER_FETCH, fetch);
    }
    if inst.consults() && !waits {
        keep_away(out, AFTER_SUPPLY, Inst::supplies);
    }
    out.push(Item::Inst(inst));
}

/// Makes at least `distance` instructions stand behind the last one that `is_one`.
fn keep_away(out: &mut Vec<Item>, distance: usize, is_one: impl Fn(&Inst) -> bool) {
    let found = before(out).take(distance).position(is_one);
    for _ in found.unwrap_or(distance)..distance {
        out.push(Item::Inst(Inst::NOP));
    }
}

fn jump(out: &mut Vec<Item>, jump: Inst, waits: bool) {
    let slot = if can_follow(out, &jump, waits) {
        out.pop()
    } else {
        None
    };
    push(out, jump, waits);
    out.push(slot.unwrap_or(Item::Inst(Inst::NOP)));
}

/// Whether the last instruction may as well run behind `jump`.
fn can_follow(out: &[Item], jump: &Inst, waits: bool) -> bool {
    let [rest @ .., Item::Inst(last)] = out else {
        return false;
    };
    let in_a_slot = matches!(rest.last(), Some(Item::Inst(inst)) if inst.jumps());
    let elsewhere = !waits && (last.supplies() || last.consults());
    // What a load brings, or a fetch leaves alone, is not known where the jump goes.
    let lasting = match last {
        Inst::Mfhi(_) | Inst::Mflo(_) => true,
        Inst::Memory(op, ..) => op.loads() && !waits,
        _ => false,
    };
    let needed = last.writes().is_some_and(|reg| jump.reads(reg));
    let linked = jump.writes() == Some(Reg::RA) && last.reads(Reg::RA);
    !(in_a_slot || elsewhere || lasting || needed || linked || too_soon(rest, jump, waits))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    fn filled(source: &str) -> Vec<String> {
        filled_for(source, Processor::R3000)
    }

    fn filled_for(source: &str, processor: Processor) -> Vec<String> {
        let items = fill(parse(source).expect("the source is right"), processor);
        let text = items.iter().filter_map(|item| match item {
            Item::Inst(inst) => Some(inst.to_string()),
            _ => None,
        });
        text.collect()
    }

    #[test]
    fn a_loaded_value_is_not_used_at_once() {
        let source = "lw t0, 0(sp)\n addu t1, t0, t0\n lw t2, 4(sp)\n addu t1, t1, t1";
        let expected = [
            "lw t0, 0(sp)",
            "nop",
            "addu t1, t0, t0",
            "lw t2, 4(sp)",
            "addu t1, t1, t1",
        ];
        assert_eq!(filled(source), expected);
        // Not across a label either.
        assert_eq!(filled("lw t0, 0(sp)\nx: sw t0, 4(sp)")[1], "nop");
    }

    #[test]
    fn what_a_jump_does_not_need_runs_behind_it() {
        let moved = filled("x: addiu sp, sp, 8\n jr ra");
        assert_eq!(moved, ["jr ra", "addiu sp, sp, 8"]);
        let needed = filled("x: addiu t0, t0, 1\n bne t0, t1, x");
        assert_eq!(needed, ["addiu t0, t0, 1", "bne t0, t1, x", "nop"]);
        // The instruction in the slot of one jump cannot be in that of the next.
        let twice = filled("x: addiu t0, t0, 1\n j x\n j x");
        assert_eq!(twice, ["j x", "addiu t0, t0, 1", "j x", "nop"]);
        // A label between them is a way to the jump without the instruction.
        let labelled = filled("addiu t0, t0, 1\nx: j x");
        assert_eq!(labelled, ["addiu t0, t0, 1", "j x", "nop"]);
    }

    #[test]
    fn an_interrupt_ends_behind_its_jump() {
        // What the processor was may only be back when `k0` is not needed any more.
        let source = "lw k0, 0(sp)\n addiu sp, sp, 8\n rfe\n jr k0";
        let expected = ["lw k0, 0(sp)", "addiu sp, sp, 8", "jr k0", "rfe"];
        assert_eq!(filled(source), expected);
    }

    #[test]
    fn a_jump_does_not_come_closer_to_the_load_it_needs() {
        let source = "x: lw t0, 0(sp)\n addiu t1, t1, 1\n bne t0, zero, x";
        let expected = ["lw t0, 0(sp)", "addiu t1, t1, 1", "bne t0, zero, x", "nop"];
        assert_eq!(filled(source), expected);
        // A load itself stays in front, since what the jump leads to may want it.
        assert_eq!(filled("x: lw t0, 0(sp)\n j x")[2], "nop");
    }

    #[test]
    fn the_second_processor_gets_its_time() {
        let source = "lwc2 0, 0(a0)\n rtps\n mfc2 t0, 24\n addu t0, t0, t0\n mtc2 t0, 6\n nccs";
        let expected = [
            "lwc2 0, 0(a0)",
            "nop",
            "nop",
            "rtps",
            "mfc2 t0, 24",
            "nop",
            "addu t0, t0, t0",
            "mtc2 t0, 6",
            "nop",
            "nop",
            "nccs",
        ];
        assert_eq!(filled(source), expected);
        // It is never behind a jump, but what stands before the jump counts.
        let source = "x: swc2 14, 0(a0)\n j x\n lwc2 1, 0(a0)\n bnez t0, x\n rtpt";
        let expected = [
            "swc2 14, 0(a0)",
            "j x",
            "nop",
            "lwc2 1, 0(a0)",
            "bne t0, zero, x",
            "nop",
            "rtpt",
        ];
        assert_eq!(filled(source), expected);
    }

    #[test]
    fn a_processor_that_waits_needs_only_the_slot() {
        let source = "x: lw t0, 0(sp)\n addu t0, t0, t0\n lw t1, 4(sp)\n j x";
        let expected = ["lw t0, 0(sp)", "addu t0, t0, t0", "j x", "lw t1, 4(sp)"];
        assert_eq!(filled_for(source, Processor::Vr4300), expected);
        let source = "mult t0, t1\n mflo t0\n mult t0, t1";
        let nops = filled_for(source, Processor::Vr4300);
        assert_eq!(nops.iter().filter(|i| *i == "nop").count(), 2);
    }

    #[test]
    fn new_work_keeps_its_distance_from_a_fetched_result() {
        let source = "mult t0, t1\n mflo t0\n mult t0, t1\n mflo t0\n nop\n nop\n mult t0, t1";
        let nops = filled(source).iter().filter(|i| *i == "nop").count();
        assert_eq!(nops, 4);
    }
}
