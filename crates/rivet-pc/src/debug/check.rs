//! Whether a [`DebugInfo`] can belong to a program, so that the rest of the
//! debugger can follow its numbers.

use rivet_mir::debug::{DebugInfo, FuncDebug, Kind, LocalKind, SystemInfo};
use rivet_mir::{GlobalId, Program, SourceLine};

use crate::compile::BuildError;

/// The bits of an entity's mask.
const COMPONENT_BITS: u8 = 32;

fn ensure(ok: bool, what: &str) -> Result<(), BuildError> {
    if ok {
        Ok(())
    } else {
        Err(BuildError(format!("the debug information has {what}")))
    }
}

/// Fails if `info` refers to anything the program does not have.
pub(super) fn fits(program: &Program, info: &DebugInfo) -> Result<(), BuildError> {
    let checker = Checker { program, info };
    ensure(
        info.funcs.len() == program.funcs.len(),
        "another number of functions than the program",
    )?;
    for global in &info.globals {
        checker.kind(global.kind)?;
        ensure(
            program.globals.get(global.global.index()).is_some(),
            "a variable that the program does not have",
        )?;
    }
    checker.components()?;
    checker.entities()?;
    for (index, func) in info.funcs.iter().enumerate() {
        if let Some(func) = func {
            checker.func(index, func)?;
        }
    }
    info.systems.iter().try_for_each(|s| checker.system(s))
}

struct Checker<'a> {
    program: &'a Program,
    info: &'a DebugInfo,
}

impl Checker<'_> {
    fn kind(&self, kind: Kind) -> Result<(), BuildError> {
        let known = match kind {
            Kind::Enum(number) => usize::from(number) < self.info.enums.len(),
            _ => true,
        };
        ensure(known, "an enum that it does not list")
    }

    fn array(&self, id: GlobalId) -> Result<(), BuildError> {
        let global = self.program.globals.get(id.index());
        ensure(
            global.is_some_and(|g| g.len.is_some()),
            "no array where entities need one",
        )
    }

    fn component(&self, number: u16) -> Result<(), BuildError> {
        ensure(
            usize::from(number) < self.info.components.len(),
            "a component that it does not list",
        )
    }

    fn line(&self, at: SourceLine) -> Result<(), BuildError> {
        ensure(
            usize::from(at.file) < self.program.files.len(),
            "a line in an unknown file",
        )
    }

    fn components(&self) -> Result<(), BuildError> {
        for component in &self.info.components {
            ensure(component.bit < COMPONENT_BITS, "a component bit above 31")?;
            for field in &component.fields {
                self.kind(field.kind)?;
                field.global.map_or(Ok(()), |id| self.array(id))?;
            }
        }
        Ok(())
    }

    fn entities(&self) -> Result<(), BuildError> {
        let Some(store) = self.info.entities else {
            return Ok(());
        };
        self.array(store.mask)?;
        store.more.map_or(Ok(()), |id| self.array(id))
    }

    fn func(&self, index: usize, func: &FuncDebug) -> Result<(), BuildError> {
        self.line(func.at)?;
        let count = self.program.funcs[index].locals.len();
        let exists = |id: rivet_mir::LocalId| ensure(id.index() < count, "an unknown local");
        for local in &func.locals {
            match local.kind {
                LocalKind::Value(id, kind) => {
                    exists(id)?;
                    self.kind(kind)?;
                }
                LocalKind::Component { entity, component } => {
                    exists(entity)?;
                    self.component(component)?;
                }
            }
        }
        Ok(())
    }

    fn system(&self, system: &SystemInfo) -> Result<(), BuildError> {
        let func = self.info.funcs.get(system.func.index());
        ensure(
            func.is_some_and(Option::is_some),
            "a system without a function",
        )?;
        for query in &system.queries {
            self.line(query.at)?;
            let with = query.with.iter().map(|part| part.component);
            with.chain(query.without.iter().copied())
                .try_for_each(|c| self.component(c))?;
        }
        Ok(())
    }
}
