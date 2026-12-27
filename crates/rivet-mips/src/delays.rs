//! What the processor wants between instructions.
//!
//! It runs the instruction behind a jump before it goes there, and the one behind a
//! load before the value has come (psx-spx, `cpuspecifications.md`, "Caution - Load
//! Delay" and "jumps and branches"). The code given to [`fill`] ignores both.

use crate::{Inst, Item, Reg};

/// How many instructions must stand between fetching a result of `hi` or `lo` and
/// starting the next such work, or the fetched one may be the new (MIPS R3000
/// manual, "HI and LO"; assemblers for this processor keep the same distance).
const AFTER_FETCH: usize = 2;

/// Puts the instruction before each jump behind it where that changes nothing, and
/// `nop` wherever something has to stand.
pub(crate) fn fill(items: Vec<Item>) -> Vec<Item> {
    let mut out = Vec::with_capacity(items.len() * 5 / 4);
    for item in items {
        match item {
            Item::Inst(inst) if inst.jumps() => jump(&mut out, inst),
            Item::Inst(inst) => push(&mut out, inst),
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

/// Whether `inst` wants what the instruction before it only just loads.
fn too_soon(out: &[Item], inst: &Inst) -> bool {
    let Some(last @ Inst::Memory(..)) = before(out).next() else {
        return false;
    };
    let loaded = last.writes();
    loaded.is_some_and(|reg| inst.reads(reg) || inst.writes() == Some(reg))
}

fn push(out: &mut Vec<Item>, inst: Inst) {
    if too_soon(out, &inst) {
        out.push(Item::Inst(Inst::NOP));
    }
    if matches!(inst, Inst::MulDiv(..)) {
        let fetch = |i: &Inst| matches!(i, Inst::Mfhi(_) | Inst::Mflo(_));
        let distance = before(out).take(AFTER_FETCH).position(fetch);
        for _ in distance.unwrap_or(AFTER_FETCH)..AFTER_FETCH {
            out.push(Item::Inst(Inst::NOP));
        }
    }
    out.push(Item::Inst(inst));
}

fn jump(out: &mut Vec<Item>, jump: Inst) {
    let slot = if can_follow(out, &jump) {
        out.pop()
    } else {
        None
    };
    push(out, jump);
    out.push(slot.unwrap_or(Item::Inst(Inst::NOP)));
}

/// Whether the last instruction may as well run behind `jump`.
fn can_follow(out: &[Item], jump: &Inst) -> bool {
    let [rest @ .., Item::Inst(last)] = out else {
        return false;
    };
    let in_a_slot = matches!(rest.last(), Some(Item::Inst(inst)) if inst.jumps());
    // What a load brings, or a fetch leaves alone, is not known where the jump goes.
    let lasting =
        matches!(last, Inst::Mfhi(_) | Inst::Mflo(_) | Inst::Memory(..)) && last.writes().is_some();
    let needed = last.writes().is_some_and(|reg| jump.reads(reg));
    let linked = jump.writes() == Some(Reg::RA) && last.reads(Reg::RA);
    !(in_a_slot || lasting || needed || linked || too_soon(rest, jump))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    fn filled(source: &str) -> Vec<String> {
        let items = fill(parse(source).expect("the source is right"));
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
    fn a_jump_does_not_come_closer_to_the_load_it_needs() {
        let source = "x: lw t0, 0(sp)\n addiu t1, t1, 1\n bne t0, zero, x";
        let expected = ["lw t0, 0(sp)", "addiu t1, t1, 1", "bne t0, zero, x", "nop"];
        assert_eq!(filled(source), expected);
        // A load itself stays in front, since what the jump leads to may want it.
        assert_eq!(filled("x: lw t0, 0(sp)\n j x")[2], "nop");
    }

    #[test]
    fn new_work_keeps_its_distance_from_a_fetched_result() {
        let source = "mult t0, t1\n mflo t0\n mult t0, t1\n mflo t0\n nop\n nop\n mult t0, t1";
        let nops = filled(source).iter().filter(|i| *i == "nop").count();
        assert_eq!(nops, 4);
    }
}
