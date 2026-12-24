//! Values that are already somewhere: constants, variables and elements.

use rivet_mir::{Expr, GlobalId, TableId, Ty};

use super::{Gen, Operand, Pair, table_label};

impl Gen<'_> {
    /// Whether `expr` can be an instruction operand without computing anything
    /// except, possibly, an array index.
    pub(super) fn is_leaf(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Const(..) | Expr::Local(_) | Expr::Global(_) => true,
            Expr::Elem(..) | Expr::Table(..) => true,
            Expr::Cast(ty, inner) => {
                let from = self.type_of(inner);
                // Widening a U8 or retyping a word changes no bits.
                *ty != Ty::I32 && *ty != Ty::U8 && from != Ty::I32 && self.is_leaf(inner)
            }
            _ => false,
        }
    }

    /// Whether using `expr` needs no X register.
    pub(super) fn is_plain(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Const(..) | Expr::Local(_) | Expr::Global(_) => true,
            Expr::Elem(_, index) | Expr::Table(_, index) => matches!(**index, Expr::Const(..)),
            Expr::Cast(_, inner) => self.is_leaf(expr) && self.is_plain(inner),
            _ => false,
        }
    }

    /// The word holding a variable index, computing it into a temporary if it
    /// is not a variable. May change A, X and Y.
    fn index_word(&mut self, index: &Expr) -> u16 {
        match index {
            Expr::Local(id) => self.alloc.local(self.id, *id),
            Expr::Global(id) => self.alloc.global(*id),
            // A U8 or U16 variable is already a zero-extended word.
            Expr::Cast(Ty::U16, inner) if matches!(self.type_of(inner), Ty::U8 | Ty::U16) => {
                self.index_word(inner)
            }
            _ => {
                self.value16_into_a(index);
                // Reserved afterwards, so nothing is held while computing.
                let at = self.temp(2);
                self.out.with("sta", &Operand::Mem(at));
                at
            }
        }
    }

    /// The low (or only) word of element `index` of a global array, plus the
    /// high word for `I32`.
    pub(super) fn element(&mut self, id: GlobalId, index: &Expr) -> Pair {
        let global = &self.program.globals[id.index()];
        let base = self.alloc.global(id);
        let plane = global.len.unwrap_or(1).wrapping_mul(2);
        let far = self.alloc.is_far(id);
        match index {
            Expr::Const(i, _) => {
                let low = base.wrapping_add((*i as u16).wrapping_mul(2));
                let at = if far { Operand::Far } else { Operand::Mem };
                [at(low), at(low.wrapping_add(plane))]
            }
            _ => {
                let index = self.index_word(index);
                let at = |base| {
                    if far {
                        Operand::FarIndexed { base, index }
                    } else {
                        Operand::Indexed { base, index }
                    }
                };
                [at(base), at(base.wrapping_add(plane))]
            }
        }
    }

    fn table(&mut self, id: TableId, index: &Expr) -> Pair {
        let low = table_label(id.index());
        let high = match self.program.tables[id.index()].ty {
            Ty::I32 => format!("{low}_hi"),
            _ => low.clone(),
        };
        match index {
            Expr::Const(i, _) => {
                let offset = (*i as u32) * 2;
                [low, high].map(|label| Operand::RomAt { label, offset })
            }
            _ => {
                let index = self.index_word(index);
                [low, high].map(|label| Operand::Rom { label, index })
            }
        }
    }

    /// The operands of a leaf; the second is meaningful only for `I32`.
    pub(super) fn leaf(&mut self, expr: &Expr) -> Pair {
        let scalar = |at: u16| [Operand::Mem(at), Operand::Mem(at.wrapping_add(2))];
        match expr {
            Expr::Const(value, _) => [
                Operand::Imm(*value as u16),
                Operand::Imm((*value >> 16) as u16),
            ],
            Expr::Local(id) => scalar(self.alloc.local(self.id, *id)),
            Expr::Global(id) => scalar(self.alloc.global(*id)),
            Expr::Elem(id, index) => self.element(*id, index),
            Expr::Table(id, index) => self.table(*id, index),
            Expr::Cast(_, inner) => self.leaf(inner),
            _ => unreachable!("not a leaf"),
        }
    }

    /// Makes X ready for `operand`; changes A when X has to be loaded.
    pub(super) fn reach(&mut self, operand: &Operand) {
        if let Some(index) = operand.index() {
            self.out.load_x(index);
        }
    }

    /// Like [`Gen::reach`] but A survives.
    pub(super) fn reach_keeping_a(&mut self, operand: &Operand) {
        if let Some(index) = operand.index() {
            self.out.load_x_keeping_a(index);
        }
    }

    pub(super) fn load(&mut self, operand: &Operand) {
        self.reach(operand);
        self.out.with("lda", operand);
    }

    /// Loads `left` and makes X ready for `right`, in the shorter order.
    pub(super) fn load_beside(&mut self, left: &Operand, right: &Operand) {
        if left.index().is_none() && !self.out.holds(left) {
            self.reach(right);
        }
        self.load(left);
        self.reach_keeping_a(right);
    }

    /// Whether all the indexed operands use the same index, so that one value
    /// of X serves them all.
    pub(super) fn one_index(operands: &[&Operand]) -> Option<Option<u16>> {
        let mut seen = None;
        for index in operands.iter().filter_map(|o| o.index()) {
            if seen.is_some_and(|s| s != index) {
                return None;
            }
            seen = Some(index);
        }
        Some(seen)
    }

    /// Copies `operand` to a temporary if it cannot be used together with
    /// `other`, which needs a different X.
    pub(super) fn separate(&mut self, operand: Operand, other: &Operand) -> Operand {
        if Self::one_index(&[&operand, other]).is_some() {
            return operand;
        }
        let at = Operand::Mem(self.temp(2));
        self.load(&operand);
        self.out.with("sta", &at);
        at
    }

    /// [`Gen::separate`] for both words of a pair.
    pub(super) fn separate_pair(&mut self, pair: Pair, other: &Operand) -> Pair {
        if Self::one_index(&[&pair[0], other]).is_some() {
            return pair;
        }
        let copy = self.temp_pair();
        self.copy_pair(&pair, &copy);
        copy
    }

    /// Copies an `I32` from `from` to `to`.
    pub(super) fn copy_pair(&mut self, from: &Pair, to: &Pair) {
        if Self::one_index(&[&from[0], &to[0]]).is_none() {
            let middle = self.temp_pair();
            self.copy_pair(from, &middle);
            self.copy_pair(&middle, to);
            return;
        }
        for (from, to) in from.iter().zip(to) {
            self.reach(from);
            self.reach(to);
            if *from == Operand::Imm(0) {
                self.out.with("stz", to);
            } else {
                self.out.with("lda", from);
                self.out.with("sta", to);
            }
        }
    }
}
