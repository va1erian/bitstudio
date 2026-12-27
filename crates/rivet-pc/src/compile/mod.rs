//! MIR to bytecode.

mod expr;
mod stmt;

use std::fmt;

use rivet_mir::{Func, Program, SourceLine};

use crate::image::{FuncInfo, Image, LineEntry, MAX_SLOTS, Region};
use crate::op::{Label, MessageId, Op, RegionId, SINK, Slot, ZERO};

/// Why a program could not be compiled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildError(pub String);

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for BuildError {}

/// The number of slots hardware operation arguments are collected in.
const HAL_ARGS: u32 = 5;

/// Where one function's variables live.
struct FuncSlots {
    /// The slot of local 0; the others follow.
    locals: u32,
}

/// Where the compiler put things, for a debugger.
#[derive(Clone, Debug, Default)]
pub(crate) struct Layout {
    /// The first instruction after each [`rivet_mir::Stmt::Line`] that has
    /// code, in order of address.
    pub statements: Vec<(u32, SourceLine)>,
    /// The address of each function's first instruction.
    pub entries: Vec<u32>,
    /// The slot of local 0 of each function.
    pub locals: Vec<u32>,
    /// The slot of each global.
    pub globals: Vec<u32>,
    /// The number of instructions.
    pub code_len: u32,
}

/// The jumps of the innermost loop, patched when it ends.
#[derive(Default)]
struct LoopJumps {
    breaks: Vec<usize>,
    continues: Vec<usize>,
}

struct Compiler<'p> {
    program: &'p Program,
    code: Vec<Op>,
    lines: Vec<LineEntry>,
    /// The source line of the statement being compiled.
    line: SourceLine,
    /// The line of a statement that has no instruction yet.
    pending: Option<SourceLine>,
    statements: Vec<(u32, SourceLine)>,
    memory: Vec<i32>,
    globals: Vec<u32>,
    regions: Vec<Region>,
    /// Region of each array global and each table.
    global_regions: Vec<Option<RegionId>>,
    table_regions: Vec<RegionId>,
    funcs: Vec<FuncSlots>,
    messages: Vec<String>,
    hal_args: u32,
    /// Temporaries of the current function, reused between statements.
    temps: Vec<Slot>,
    temps_used: usize,
    /// The function being compiled and its index.
    func: &'p Func,
    current: usize,
    loops: Vec<LoopJumps>,
    /// `Call` instructions waiting for their callee's address.
    calls: Vec<(usize, usize)>,
}

/// Compiles a program for the PC.
///
/// # Errors
///
/// When the program is not for the PC, refers to things it does not define,
/// is too large, or has graphics the machine cannot show.
pub fn build(program: &Program) -> Result<Image, BuildError> {
    compile(program).map(|(image, _)| image)
}

/// [`build`], and where everything went.
pub(crate) fn compile(program: &Program) -> Result<(Image, Layout), BuildError> {
    if program.target.is_console() {
        return Err(BuildError(format!(
            "this program was lowered for the {}, not the PC",
            program.target.title()
        )));
    }
    if program.at_blank.is_some() {
        return Err(BuildError("PC programs call nothing at blanks".into()));
    }
    if !program.assets.sprite_tiles.is_empty() {
        return Err(BuildError(
            "PC programs have no separate sprite tiles".into(),
        ));
    }
    let entry = program
        .funcs
        .get(program.entry.index())
        .ok_or_else(|| BuildError("the entry function does not exist".into()))?;
    let mut compiler = Compiler::new(program, entry)?;
    let mut infos = Vec::with_capacity(program.funcs.len());
    for (index, func) in program.funcs.iter().enumerate() {
        infos.push(FuncInfo {
            name: func.name.clone(),
            entry: compiler.code.len() as u32,
        });
        compiler.function(index, func)?;
    }
    compiler.finish(infos)
}

impl<'p> Compiler<'p> {
    fn new(program: &'p Program, entry: &'p Func) -> Result<Self, BuildError> {
        let mut compiler = Compiler {
            program,
            code: Vec::new(),
            lines: Vec::new(),
            line: SourceLine::default(),
            pending: None,
            statements: Vec::new(),
            memory: vec![0; 2],
            globals: Vec::new(),
            regions: Vec::new(),
            global_regions: Vec::new(),
            table_regions: Vec::new(),
            funcs: Vec::new(),
            messages: Vec::new(),
            hal_args: 0,
            temps: Vec::new(),
            temps_used: 0,
            func: entry,
            current: 0,
            loops: Vec::new(),
            calls: Vec::new(),
        };
        debug_assert_eq!((SINK.0, ZERO.0), (0, 1));
        compiler.lay_out()?;
        Ok(compiler)
    }

    /// Gives every global, table and local its place in memory.
    fn lay_out(&mut self) -> Result<(), BuildError> {
        let program = self.program;
        for global in &program.globals {
            let len = global.len.map_or(1, u32::from);
            let base = self.reserve(len, &global.init, &global.name)?;
            self.globals.push(base);
            let region = global.len.map(|_| self.region(&global.name, base, len));
            self.global_regions.push(region);
        }
        for table in &program.tables {
            let len = u32::try_from(table.data.len()).unwrap_or(u32::MAX);
            let base = self.reserve(len, &table.data, &table.name)?;
            let region = self.region(&table.name, base, len);
            self.table_regions.push(region);
        }
        for func in &program.funcs {
            if usize::from(func.params) > func.locals.len() {
                return Err(BuildError(format!(
                    "function `{}` has more parameters than locals",
                    func.name
                )));
            }
            let len = u32::try_from(func.locals.len()).unwrap_or(u32::MAX);
            let locals = self.reserve(len, &[], &func.name)?;
            self.funcs.push(FuncSlots { locals });
        }
        self.hal_args = self.reserve(HAL_ARGS, &[], "hardware arguments")?;
        Ok(())
    }

    fn reserve(&mut self, len: u32, init: &[i32], name: &str) -> Result<u32, BuildError> {
        let base = self.memory.len();
        let end = base.saturating_add(len as usize);
        if end > MAX_SLOTS {
            return Err(BuildError(format!(
                "`{name}` does not fit: the program needs more than {MAX_SLOTS} variables"
            )));
        }
        if init.len() > len as usize {
            return Err(BuildError(format!("`{name}` has too many initial values")));
        }
        self.memory.extend_from_slice(init);
        self.memory.resize(end, 0);
        Ok(base as u32)
    }

    fn region(&mut self, name: &str, base: u32, len: u32) -> RegionId {
        self.regions.push(Region {
            name: name.to_owned(),
            base,
            len,
        });
        RegionId(self.regions.len() as u32 - 1)
    }

    fn function(&mut self, index: usize, func: &'p Func) -> Result<(), BuildError> {
        self.func = func;
        self.current = index;
        self.line = SourceLine::default();
        self.pending = None;
        self.temps.clear();
        self.temps_used = 0;
        self.block(&func.body)?;
        // Falling off the end returns 0.
        self.emit(Op::Ret { src: ZERO });
        Ok(())
    }

    /// The number of `text` among the messages, each of which is kept once.
    fn message(&mut self, text: &str) -> MessageId {
        let found = self.messages.iter().position(|m| m == text);
        let at = found.unwrap_or_else(|| {
            self.messages.push(text.to_owned());
            self.messages.len() - 1
        });
        MessageId(at as u32)
    }

    /// Appends an instruction and returns its index.
    fn emit(&mut self, op: Op) -> usize {
        let pc = self.code.len();
        let last = self.lines.last().map_or_else(SourceLine::default, |e| e.at);
        if last != self.line {
            self.lines.push(LineEntry {
                pc: pc as u32,
                at: self.line,
            });
        }
        if let Some(at) = self.pending.take() {
            self.statements.push((pc as u32, at));
        }
        self.code.push(op);
        pc
    }

    fn here(&self) -> Label {
        Label(self.code.len() as u32)
    }

    fn patch(&mut self, jumps: &[usize], to: Label) {
        for &at in jumps {
            if let Some(label) = self.code[at].label_mut() {
                *label = to;
            }
        }
    }

    fn temp(&mut self) -> Result<Slot, BuildError> {
        if self.temps_used == self.temps.len() {
            let slot = self.reserve(1, &[], "temporaries")?;
            self.temps.push(Slot(slot));
        }
        self.temps_used += 1;
        Ok(self.temps[self.temps_used - 1])
    }

    fn finish(mut self, funcs: Vec<FuncInfo>) -> Result<(Image, Layout), BuildError> {
        for (at, callee) in std::mem::take(&mut self.calls) {
            let entry = Label(funcs[callee].entry);
            self.patch(&[at], entry);
        }
        let layout = Layout {
            statements: std::mem::take(&mut self.statements),
            entries: funcs.iter().map(|func| func.entry).collect(),
            locals: self.funcs.iter().map(|func| func.locals).collect(),
            globals: std::mem::take(&mut self.globals),
            code_len: self.code.len() as u32,
        };
        let image = Image {
            target: self.program.target,
            title: self.program.title.clone(),
            files: self.program.files.clone(),
            entry: funcs[self.program.entry.index()].entry,
            code: self.code,
            regions: self.regions,
            funcs,
            messages: self.messages,
            memory_len: self.memory.len() as u32,
            init: trimmed(self.memory),
            lines: self.lines,
            assets: self.program.assets.clone(),
        };
        image.validate().map_err(|e| BuildError(e.to_string()))?;
        Ok((image, layout))
    }
}

/// Drops the trailing zeros, which need not be stored.
fn trimmed(mut memory: Vec<i32>) -> Vec<i32> {
    let used = memory.iter().rposition(|&v| v != 0).map_or(0, |i| i + 1);
    memory.truncate(used);
    memory
}
