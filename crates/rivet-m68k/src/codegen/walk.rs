//! Keeps pointers into the arrays that a counting loop goes through.
//!
//! `a[i]` costs a shift, a `lea` and an indexed access every time. A loop that
//! counts `i` up by 1, as every query does, can hold the element's address in
//! `a2`-`a6` instead and advance it with `i`. Arrays of equally sized elements
//! stay the same distance apart, so one pointer serves all of them.
//!
//! Advancing costs time for the entities a query passes over too. That is why
//! there is a pointer per element size and not per array, and why the test at
//! the top of a query, which runs exactly once per element, advances its own.

use rivet_mir::{BinOp, Expr, GlobalId, LocalId, Program, Stmt, Ty, is_outer_half};

use super::Gen;
use super::calls::CallGraph;
use super::layout::Layout;
use super::operand::absolute;

/// The address registers that hold pointers, as a bit mask.
const REGISTERS: u8 = 0b0111_1100;
// Cycles, from `binary_op_cycles` and `address_calculation_cycles` in jgenesis'
// `m68000-emu/src/core`.

/// `addq.l` to an address register.
const ADVANCE: u64 = 8;
/// `d(a2)` in place of `lea` and `(a0,d3.w)`: a byte's index is not scaled.
const SAVED_BYTE: u64 = 10;
/// `d(a2)` in place of copying the index, one doubling, `lea` and `(a0,d0.w)`.
const SAVED_WORD: u64 = 18;
/// The same with two doublings and a long word.
const SAVED_LONG: u64 = 22;

/// What moves a pointer on to the next element.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Advance {
    /// The end of an iteration.
    ByStep,
    /// The test at the top, which reads this array.
    ByTest(GlobalId),
    /// The test, whose code is behind us: the pointer is one element ahead.
    Done,
}

/// A pointer to element `i` of the array at `base`.
#[derive(Clone)]
struct Pointer {
    register: u8,
    base: u32,
    /// The size of an element.
    stride: u32,
    advance: Advance,
}

impl Pointer {
    /// How far the array at `address` is from this one, if that can be a
    /// displacement both before and after the pointer advances.
    fn distance(&self, address: u32) -> Option<i64> {
        let distance = i64::from(address) - i64::from(self.base);
        let reach = i64::from(i16::MIN) + i64::from(self.stride)..=i64::from(i16::MAX);
        reach.contains(&distance).then_some(distance)
    }

    /// The bytes it is ahead of element `i`.
    fn ahead(&self) -> i64 {
        match self.advance {
            Advance::Done => i64::from(self.stride),
            Advance::ByStep | Advance::ByTest(_) => 0,
        }
    }
}

/// The pointers of one loop.
#[derive(Clone)]
struct Walk {
    counter: LocalId,
    /// Whether the counter starts at 0, and not at what it was set to before the loop.
    from_zero: bool,
    pointers: Vec<Pointer>,
}

/// What to do for each loop, and where the generator is.
pub(super) struct Walks {
    /// By function, then by loop in the order the generator meets them.
    planned: Vec<Vec<Option<Walk>>>,
    /// The address registers that some loop uses, as a bit mask.
    used: u8,
    /// The next loop of the function being generated.
    next: usize,
    /// The loops around the statement being generated, the innermost last.
    active: Vec<Option<Walk>>,
}

/// Plans all functions, callees first: a loop only uses registers that nothing
/// it calls changes, so calls have none to save.
pub(super) fn plan(program: &Program, graph: &CallGraph, layout: &Layout) -> Walks {
    let mut planned = vec![Vec::new(); program.funcs.len()];
    let mut clobbers = vec![0; program.funcs.len()];
    for id in &graph.callees_first {
        let mut planner = Planner {
            program,
            layout,
            clobbers: &clobbers,
            loops: Vec::new(),
        };
        let used = planner.block(&program.funcs[id.index()].body);
        planned[id.index()] = planner.loops;
        clobbers[id.index()] = used;
    }
    Walks {
        planned,
        used: clobbers.iter().fold(0, |all, used| all | used),
        next: 0,
        active: Vec::new(),
    }
}

struct Planner<'a> {
    program: &'a Program,
    layout: &'a Layout,
    /// Address registers each function already planned changes.
    clobbers: &'a [u8],
    loops: Vec<Option<Walk>>,
}

impl Planner<'_> {
    /// Plans the loops in `body` and returns the registers it changes.
    fn block(&mut self, body: &[Stmt]) -> u8 {
        let mut used = 0;
        // The local that was just set, and whether that was to 0.
        let mut start = None;
        for stmt in body {
            used |= match stmt {
                Stmt::Call(_, callee, _) => self.clobbers[callee.index()],
                Stmt::If(_, then, other) => self.block(then) | self.block(other),
                Stmt::Loop { body, step, .. } => self.counting(start, body, step),
                _ => 0,
            };
            start = match stmt {
                Stmt::SetLocal(id, value) => Some((*id, *value == Expr::Const(0, Ty::U16))),
                Stmt::Line(_) => start,
                _ => None,
            };
        }
        used
    }

    fn counting(&mut self, start: Option<(LocalId, bool)>, body: &[Stmt], step: &[Stmt]) -> u8 {
        let index = self.loops.len();
        self.loops.push(None);
        let used = self.block(body) | self.block(step);
        // An outer half runs seldom beside the inner one, and a register that no loop
        // takes serves the whole program (see `bases`).
        let start = start
            .filter(|&(i, _)| steps_by_one(step, i) && !writes(body, i) && !is_outer_half(body));
        let Some((counter, from_zero)) = start else {
            return used;
        };
        let pointers = self.pointers(counter, body, REGISTERS & !used);
        let taken = pointers.iter().fold(used, |mask, p| mask | 1 << p.register);
        self.loops[index] = (!pointers.is_empty()).then_some(Walk {
            counter,
            from_zero,
            pointers,
        });
        taken
    }

    /// The pointers worth having, the best ones first while registers last.
    fn pointers(&self, counter: LocalId, body: &[Stmt], free: u8) -> Vec<Pointer> {
        let mut uses = Uses {
            counter,
            arrays: Vec::new(),
        };
        uses.block(body, 1);
        let tested = tested(body, counter);
        let mut found: Vec<(u64, Pointer)> = [Ty::U8, Ty::U16, Ty::I32]
            .iter()
            .filter_map(|ty| self.pointer(ty.bytes(), &uses.arrays, tested))
            .collect();
        // The one the test advances is free, so it saves cycles for every element.
        found.sort_by_key(|(saved, pointer)| {
            let free = pointer.advance != Advance::ByStep;
            std::cmp::Reverse((free, *saved))
        });
        let registers = (0..8).filter(|r| free & (1 << r) != 0);
        let assign = |((_, pointer), register)| Pointer {
            register,
            ..pointer
        };
        found.into_iter().zip(registers).map(assign).collect()
    }

    /// A pointer for the arrays with elements of `stride` bytes, and the cycles
    /// it saves for an entity, unless it hardly pays.
    fn pointer(
        &self,
        stride: u32,
        arrays: &[(GlobalId, u64)],
        tested: Option<GlobalId>,
    ) -> Option<(u64, Pointer)> {
        let fits = |id: &GlobalId| self.program.globals[id.index()].ty.bytes() == stride;
        let tested = tested.filter(fits);
        let most = arrays.iter().filter(|(id, _)| fits(id));
        let most = most.max_by_key(|(_, uses)| *uses)?.0;
        let pointer = Pointer {
            register: 0,
            base: self.layout.globals[tested.unwrap_or(most).index()],
            stride,
            advance: tested.map_or(Advance::ByStep, Advance::ByTest),
        };
        let reached = arrays.iter().filter(|(id, _)| {
            fits(id) && pointer.distance(self.layout.globals[id.index()]).is_some()
        });
        let saving = match stride {
            1 => SAVED_BYTE,
            2 => SAVED_WORD,
            _ => SAVED_LONG,
        };
        let saved = reached.fold(0u64, |sum, (_, uses)| {
            sum.saturating_add(uses.saturating_mul(saving))
        });
        // Taking about half of the elements to match.
        (tested.is_some() || saved > 2 * ADVANCE).then_some((saved, pointer))
    }
}

fn steps_by_one(step: &[Stmt], counter: LocalId) -> bool {
    let [Stmt::SetLocal(id, Expr::Binary(BinOp::Add, Ty::U16, a, b))] = step else {
        return false;
    };
    *id == counter && **a == Expr::Local(counter) && **b == Expr::Const(1, Ty::U16)
}

fn writes(body: &[Stmt], local: LocalId) -> bool {
    body.iter().any(|stmt| match stmt {
        Stmt::SetLocal(id, _) => *id == local,
        Stmt::Call(dst, ..) | Stmt::Hal(dst, ..) => *dst == Some(local),
        Stmt::If(_, then, other) => writes(then, local) || writes(other, local),
        Stmt::Loop { body, step, .. } => writes(body, local) || writes(step, local),
        _ => false,
    })
}

/// The array of words whose element `body` always reads first, and once, to
/// compare some of its bits.
fn tested(body: &[Stmt], counter: LocalId) -> Option<GlobalId> {
    let first = body.iter().find(|s| !matches!(s, Stmt::Line(_)))?;
    let Stmt::If(test, ..) = first else {
        return None;
    };
    let mut test = test;
    while let Expr::Logic(_, a, _) = test {
        test = a;
    }
    let Expr::Compare(_, _, bits, value) = test else {
        return None;
    };
    let (Expr::Binary(BinOp::And, Ty::U16, word, mask), Expr::Const(..)) = (&**bits, &**value)
    else {
        return None;
    };
    match (&**word, &**mask) {
        (Expr::Elem(id, i), Expr::Const(..)) if **i == Expr::Local(counter) => Some(*id),
        _ => None,
    }
}

/// Counts how often the elements at `counter` are accessed.
struct Uses {
    counter: LocalId,
    arrays: Vec<(GlobalId, u64)>,
}

impl Uses {
    fn add(&mut self, array: GlobalId, weight: u64) {
        match self.arrays.iter_mut().find(|(id, _)| *id == array) {
            Some((_, uses)) => *uses = uses.saturating_add(weight),
            None => self.arrays.push((array, weight)),
        }
    }

    fn count(&self, array: GlobalId) -> u64 {
        let found = self.arrays.iter().find(|(id, _)| *id == array);
        found.map_or(0, |(_, uses)| *uses)
    }

    fn expr(&mut self, expr: &Expr, weight: u64) {
        match expr {
            Expr::Elem(id, i) if **i == Expr::Local(self.counter) => self.add(*id, weight),
            Expr::Const(..) | Expr::Global(_) | Expr::Local(_) => {}
            Expr::Elem(_, a) | Expr::Table(_, a) | Expr::Unary(_, a) | Expr::Cast(_, a) => {
                self.expr(a, weight)
            }
            Expr::Binary(_, _, a, b) | Expr::Compare(_, _, a, b) | Expr::Logic(_, a, b) => {
                self.expr(a, weight);
                self.expr(b, weight);
            }
        }
    }

    fn block(&mut self, body: &[Stmt], weight: u64) {
        for stmt in body {
            match stmt {
                Stmt::Line(_) | Stmt::Break | Stmt::Continue | Stmt::Fail(_) => {}
                Stmt::SetLocal(_, value) | Stmt::SetGlobal(_, value) => self.expr(value, weight),
                Stmt::SetElem(id, index, value) => {
                    let before = self.count(*id);
                    self.expr(value, weight);
                    // `x[i] += 1` is one access.
                    if *index != Expr::Local(self.counter) {
                        self.expr(index, weight);
                    } else if self.count(*id) == before {
                        self.add(*id, weight);
                    }
                }
                Stmt::Call(_, _, args) | Stmt::Hal(_, _, args) => {
                    args.iter().for_each(|a| self.expr(a, weight));
                }
                Stmt::If(cond, then, other) => {
                    self.expr(cond, weight);
                    self.block(then, weight);
                    self.block(other, weight);
                }
                Stmt::Loop { cond, body, step } => {
                    let times = if is_outer_half(body) { 1 } else { 8 };
                    let inner = weight.saturating_mul(times);
                    cond.iter().for_each(|c| self.expr(c, inner));
                    self.block(body, inner);
                    self.block(step, inner);
                }
                Stmt::Return(value) => value.iter().for_each(|v| self.expr(v, weight)),
            }
        }
    }
}

impl Walks {
    /// The address registers that no loop uses.
    pub fn unused(&self) -> impl Iterator<Item = u8> + use<> {
        let unused = REGISTERS & !self.used;
        (0..8).filter(move |r| unused & (1 << r) != 0)
    }

    /// Begins a function.
    pub fn enter(&mut self) {
        self.next = 0;
    }
}

impl Gen<'_> {
    /// Sets up the pointers of the next loop, until [`Gen::finish_walk`].
    pub(super) fn start_walk(&mut self) {
        let walk = self.walks.planned[self.func.index()][self.walks.next].clone();
        self.walks.next += 1;
        if let Some(walk) = &walk {
            self.set_pointers(walk);
        }
        self.walks.active.push(walk);
    }

    fn set_pointers(&mut self, walk: &Walk) {
        if !walk.from_zero {
            let counter = self.local_source(walk.counter, 'w').text();
            self.asm(format_args!("move.w {counter},d0"));
        }
        // `d0` is how far the first element is, by the size of ever larger ones.
        let mut scale = 1;
        let mut pointers: Vec<&Pointer> = walk.pointers.iter().collect();
        pointers.sort_by_key(|pointer| pointer.stride);
        for pointer in pointers {
            let (base, r) = (absolute(pointer.base), pointer.register);
            self.asm(format_args!("lea {base},a{r}"));
            if !walk.from_zero {
                while scale < pointer.stride {
                    self.asm("add.w d0,d0");
                    scale *= 2;
                }
                self.asm(format_args!("adda.w d0,a{r}"));
            }
        }
    }

    /// Moves the pointers of the innermost loop on to the next elements. What
    /// follows cannot use them.
    pub(super) fn finish_walk(&mut self) {
        let walk = self.walks.active.pop().flatten();
        for pointer in walk.iter().flat_map(|walk| &walk.pointers) {
            if pointer.advance == Advance::ByStep {
                let (stride, r) = (pointer.stride, pointer.register);
                self.asm(format_args!("addq.l #{stride},a{r}"));
            }
        }
    }

    /// The operand for `array[index]` if a pointer reaches it.
    pub(super) fn walked(&self, array: GlobalId, index: &Expr) -> Option<String> {
        let walks = self.walks.active.iter().flatten();
        let walk = walks
            .rev()
            .find(|walk| *index == Expr::Local(walk.counter))?;
        let stride = self.program.globals[array.index()].ty.bytes();
        let pointer = walk.pointers.iter().find(|p| p.stride == stride)?;
        let distance = pointer.distance(self.layout.globals[array.index()])?;
        let r = pointer.register;
        Some(match distance - pointer.ahead() {
            0 => format!("(a{r})"),
            distance => format!("{distance}(a{r})"),
        })
    }

    /// The operand that reads `expr` and advances its pointer, if `expr` is what
    /// the test at the top of the innermost loop begins with.
    pub(super) fn tested(&mut self, expr: &Expr) -> Option<String> {
        let Expr::Elem(array, index) = expr else {
            return None;
        };
        let walk = self.walks.active.last_mut()?.as_mut()?;
        if **index != Expr::Local(walk.counter) {
            return None;
        }
        let waiting = |p: &&mut Pointer| p.advance == Advance::ByTest(*array);
        let pointer = walk.pointers.iter_mut().find(waiting)?;
        pointer.advance = Advance::Done;
        Some(format!("(a{})+", pointer.register))
    }
}
