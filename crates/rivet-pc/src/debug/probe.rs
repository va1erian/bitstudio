//! What happens before every instruction of a debugged program.

use rivet_mir::SourceLine;
use std::sync::atomic::{AtomicBool, Ordering};

use super::breakpoint::Breakpoints;
use super::debugger::{Go, Reason};
use super::image::Table;
use super::view::{Scope, View};
use super::watch::Watches;
use crate::vm::Probe;

/// The step being made.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Stepping {
    pub go: Go,
    /// The depth of the frame the step began in.
    pub depth: usize,
    /// Whether that frame has returned since.
    pub returned: bool,
}

/// A system that is running.
#[derive(Clone, Copy, Debug)]
struct Running {
    system: usize,
    depth: usize,
    /// The first statement of its body is still to come and is to stop.
    stop: bool,
}

/// What the debugger keeps between instructions.
#[derive(Debug, Default)]
pub(super) struct Control {
    pub breakpoints: Breakpoints,
    pub watches: Watches,
    pub step: Stepping,
    /// Whether each system stops when it starts.
    system_breaks: Vec<bool>,
    /// The instructions of each system, so far and in the last whole frame.
    counts: Vec<u64>,
    last_counts: Vec<u64>,
    running: Option<Running>,
    /// The last statement of each open frame, by depth.
    visits: Vec<Option<(usize, SourceLine)>>,
    depth: usize,
    /// The next instruction is the one the machine stopped before.
    skip: bool,
    /// Why the machine stopped.
    pub reason: Option<Reason>,
}

impl Control {
    pub fn new(table: &Table) -> Control {
        let systems = table.info.systems.len();
        Control {
            system_breaks: vec![false; systems],
            counts: vec![0; systems],
            last_counts: vec![0; systems],
            ..Control::default()
        }
    }

    /// Forgets where the program was, but not what to stop at.
    pub fn restart(&mut self) {
        self.step = Stepping::default();
        self.counts.fill(0);
        self.last_counts.fill(0);
        self.running = None;
        self.visits.clear();
        self.depth = 0;
        self.skip = false;
        self.reason = None;
    }

    pub fn break_on(&mut self, system: usize, stop: bool) {
        if let Some(entry) = self.system_breaks.get_mut(system) {
            *entry = stop;
        }
    }

    pub fn breaks_on(&self, system: usize) -> bool {
        self.system_breaks.get(system).copied().unwrap_or(false)
    }

    pub fn instructions_of(&self, system: usize) -> u64 {
        self.last_counts.get(system).copied().unwrap_or(0)
    }

    pub fn end_frame(&mut self) {
        self.last_counts.clone_from(&self.counts);
        self.counts.fill(0);
    }

    fn count(&mut self) {
        if let Some(running) = self.running {
            self.counts[running.system] += 1;
        }
    }

    /// Follows calls and returns.
    fn track(&mut self, table: &Table, pc: usize, depth: usize) {
        self.visits.truncate(depth + 1);
        self.step.returned |= depth < self.step.depth;
        if self.running.is_some_and(|r| depth < r.depth) {
            self.running = None;
        }
        // A loop may jump back to a function's first instruction, but only a
        // call gets there from a lower depth.
        if self.running.is_none() && depth > self.depth {
            self.running = self.started(table, pc, depth);
        }
        self.depth = depth;
    }

    fn started(&self, table: &Table, pc: usize, depth: usize) -> Option<Running> {
        let func = table.func_at(pc)?;
        if !table.is_entry(func, pc) {
            return None;
        }
        let mut systems = table.info.systems.iter();
        let system = systems.position(|s| s.func.index() == func)?;
        Some(Running {
            system,
            depth,
            stop: self.breaks_on(system),
        })
    }

    /// Whether to stop before the statement at `pc`.
    fn arrive(
        &mut self,
        view: View<'_>,
        pc: usize,
        at: SourceLine,
        depth: usize,
    ) -> Option<Reason> {
        let scope = view.table.func_at(pc).map(|func| (func, at.line));
        let changed = self.watches.check(view, scope);
        // Another statement further on in the same line is the same visit.
        let previous = self.visits.get(depth).copied().flatten();
        let same_visit = previous.is_some_and(|(last, line)| line == at && pc > last);
        self.visits.resize(depth + 1, None);
        self.visits[depth] = Some((pc, at));
        let breakpoint = match same_visit {
            true => None,
            false => self.breakpoint(view, pc, scope),
        };
        let system = self.system_stop(view.table, pc, depth);
        // A change is told first: its value now counts as seen, so no later
        // statement would tell it.
        changed
            .map(|c| Reason::Changed {
                watch: c.watch,
                from: c.from,
                to: c.to,
            })
            .or(breakpoint)
            .or(system)
            .or_else(|| self.stepped(depth))
    }

    fn breakpoint(&self, view: View<'_>, pc: usize, scope: Scope) -> Option<Reason> {
        self.breakpoints.at(pc).find_map(|(index, condition)| {
            match condition.map_or(Ok(true), |c| c.holds(view, scope)) {
                Ok(holds) => holds.then_some(Reason::Breakpoint(index)),
                Err(error) => Some(Reason::BadCondition {
                    breakpoint: index,
                    error,
                }),
            }
        })
    }

    /// At the first statement of the body of a system that is to stop. Those of
    /// its condition, and of what the condition calls, come before.
    fn system_stop(&mut self, table: &Table, pc: usize, depth: usize) -> Option<Reason> {
        let running = self.running.as_mut().filter(|r| r.depth == depth)?;
        if pc < table.body_of(running.system) {
            return None;
        }
        std::mem::take(&mut running.stop).then_some(Reason::System(running.system))
    }

    fn stepped(&self, depth: usize) -> Option<Reason> {
        let step = self.step;
        let done = match step.go {
            Go::Continue => false,
            Go::Into | Go::Pause => true,
            Go::Over => step.returned || depth <= step.depth,
            Go::Out => step.returned,
        };
        let reason = match step.go {
            Go::Pause => Reason::Pause,
            _ => Reason::Step,
        };
        done.then_some(reason)
    }
}

/// A [`Watcher`] with something done before each instruction. A running
/// program has nothing to do there; a test interrupts it at chosen ones.
pub(super) struct Hooked<'a, F> {
    pub watcher: Watcher<'a>,
    pub hook: F,
}

impl<F: FnMut()> Probe for Hooked<'_, F> {
    const ACTIVE: bool = true;

    fn before(&mut self, pc: usize, depth: usize, memory: &[i32]) -> bool {
        (self.hook)();
        self.watcher.before(pc, depth, memory)
    }
}

/// The probe of a [`Debugger`](super::Debugger).
pub(super) struct Watcher<'a> {
    pub table: &'a Table,
    pub control: &'a mut Control,
    pub interrupt: &'a AtomicBool,
}

impl Probe for Watcher<'_> {
    const ACTIVE: bool = true;

    fn before(&mut self, pc: usize, depth: usize, memory: &[i32]) -> bool {
        // Ahead of everything, so that the instruction is met again unchanged.
        if self.interrupt.load(Ordering::Relaxed) {
            return true;
        }
        let control = &mut *self.control;
        if std::mem::take(&mut control.skip) {
            control.count();
            return false;
        }
        control.track(self.table, pc, depth);
        if let Some(at) = self.table.statement(pc) {
            let view = View {
                table: self.table,
                memory,
            };
            if let Some(reason) = control.arrive(view, pc, at, depth) {
                control.reason = Some(reason);
                control.step = Stepping::default();
                control.skip = true;
                return true;
            }
        }
        control.count();
        false
    }
}
