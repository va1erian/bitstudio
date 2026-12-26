//! The call graph, which has no cycles.

use rivet_mir::{FuncId, Program, Stmt};

use crate::BuildError;

/// Deepest call chain the stack is sized for.
const MAX_DEPTH: usize = 128;

pub(crate) struct CallGraph {
    /// Distinct functions each function calls.
    pub callees: Vec<Vec<FuncId>>,
    /// Every function, each after all the functions it calls.
    pub callees_first: Vec<FuncId>,
}

impl CallGraph {
    /// Whether each function is `root` or may run when that is called.
    pub fn reached_from(&self, root: Option<FuncId>) -> Vec<bool> {
        let mut reached = vec![false; self.callees.len()];
        root.iter().for_each(|root| reached[root.index()] = true);
        for id in self.callees_first.iter().rev() {
            if reached[id.index()] {
                let callees = &self.callees[id.index()];
                callees.iter().for_each(|id| reached[id.index()] = true);
            }
        }
        reached
    }
}

fn called(body: &[Stmt], out: &mut Vec<FuncId>) {
    for stmt in body {
        match stmt {
            Stmt::Call(_, id, _) if !out.contains(id) => out.push(*id),
            Stmt::If(_, then, other) => {
                called(then, out);
                called(other, out);
            }
            Stmt::Loop { body, step, .. } => {
                called(body, out);
                called(step, out);
            }
            _ => {}
        }
    }
}

pub(crate) fn call_graph(program: &Program) -> Result<CallGraph, BuildError> {
    let callees: Vec<Vec<FuncId>> = program
        .funcs
        .iter()
        .map(|func| {
            let mut out = Vec::new();
            called(&func.body, &mut out);
            out
        })
        .collect();
    let mut order = Vec::new();
    let mut done = vec![false; program.funcs.len()];
    for id in 0..program.funcs.len() {
        visit(
            FuncId(id as u16),
            &callees,
            &mut Vec::new(),
            &mut done,
            &mut order,
        )?;
    }
    Ok(CallGraph {
        callees,
        callees_first: order,
    })
}

fn visit(
    id: FuncId,
    callees: &[Vec<FuncId>],
    chain: &mut Vec<FuncId>,
    done: &mut [bool],
    order: &mut Vec<FuncId>,
) -> Result<(), BuildError> {
    if chain.contains(&id) {
        return Err(BuildError::Invalid("the call graph has a cycle".into()));
    }
    if done[id.index()] {
        return Ok(());
    }
    if chain.len() >= MAX_DEPTH {
        return Err(BuildError::Invalid("calls are nested too deeply".into()));
    }
    chain.push(id);
    for &callee in &callees[id.index()] {
        visit(callee, callees, chain, done, order)?;
    }
    chain.pop();
    done[id.index()] = true;
    order.push(id);
    Ok(())
}
