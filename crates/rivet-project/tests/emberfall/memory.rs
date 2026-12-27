//! Reads the variables of the game, and which of its functions run, in the memory of a console.
//! The game is the one that is shipped: nothing is added to it.

use std::collections::HashMap;
use std::sync::Arc;

use rivet_machine::{Inside, Machine};
use rivet_mir::{Program, Ty};
use rivet_project::{Project, Target, Unsaved};

use super::ROOT;

/// A variable, or a list of them.
#[derive(Clone, Copy, Debug)]
struct Variable {
    /// From the start of the work memory.
    at: usize,
    ty: Ty,
    len: Option<u16>,
}

/// Where a build of the game has everything.
pub struct Build {
    pub target: Target,
    pub rom: Vec<u8>,
    variables: HashMap<String, Variable>,
    /// The bit of each component in the masks of the entities.
    components: HashMap<String, u8>,
    /// Where each function begins in the ROM, in that order, with its name.
    functions: Vec<(u32, String)>,
    /// Where the library's flag is that is 0 while the program waits for a blank
    /// (`CANVAS_FREE` in rivet-w65816, `rt_canvas_free` in rivet-m68k).
    at_work: usize,
}

/// The work memory of the Super Nintendo begins with this address, and that of the Mega Drive
/// ends with the last one of 24 bits.
const SNES_RAM: u32 = 0x7E_0000;
const SNES_CANVAS_FREE: usize = 0x23A6;

impl Build {
    pub fn new(target: Target) -> Build {
        let project = Project::open(ROOT).expect("a manifest");
        let program = project.check(target, &Unsaved::new()).expect("it compiles");
        let debug = project.build_debug().expect("it compiles");
        let components = debug.info().components.iter();
        let components = components.map(|c| (c.name.clone(), c.bit)).collect();
        match target {
            Target::Pc => panic!("the PC tells everything itself"),
            Target::MegaDrive => Build::mega_drive(&program, components),
            Target::Snes => Build::snes(&program, components),
        }
    }

    fn mega_drive(program: &Program, components: HashMap<String, u8>) -> Build {
        let rom = rivet_m68k::build(program).expect("it builds");
        let ram = |label: &str| (rom.symbols[label] & 0xFFFF) as usize;
        let functions = (0..program.funcs.len()).map(|i| rom.symbols[&format!("fn{i}")]);
        Build {
            target: Target::MegaDrive,
            variables: variables(program, |i| ram(&format!("g{i}"))),
            components,
            functions: named(program, functions),
            at_work: ram("rt_canvas_free"),
            rom: rom.bytes,
        }
    }

    fn snes(program: &Program, components: HashMap<String, u8>) -> Build {
        let rom = rivet_w65816::build(program).expect("it builds");
        // HiROM: 64 KiB of the cartridge in each bank from $C0 on.
        let functions = rom.functions.iter().map(|address| address & 0x3F_FFFF);
        Build {
            target: Target::Snes,
            variables: variables(program, |i| (rom.globals[i] - SNES_RAM) as usize),
            components,
            functions: named(program, functions),
            at_work: SNES_CANVAS_FREE,
            rom: rom.bytes,
        }
    }

    pub fn machine(&self) -> Box<dyn Machine> {
        rivet_emu::load(self.target, self.rom.clone()).expect("it loads")
    }

    /// The function that the code at an address of the ROM belongs to.
    fn function_at(&self, address: u32) -> Option<&str> {
        let after = self.functions.partition_point(|(from, _)| *from <= address);
        let (_, name) = self.functions.get(after.checked_sub(1)?)?;
        Some(name)
    }

    fn rom_at(&self, address: u32, len: usize) -> &[u8] {
        let at = address as usize;
        self.rom.get(at..at + len).unwrap_or_default()
    }
}

fn variables(program: &Program, at: impl Fn(usize) -> usize) -> HashMap<String, Variable> {
    let globals = program.globals.iter().enumerate();
    let place = |(i, global): (usize, &rivet_mir::Global)| {
        let (ty, len) = (global.ty, global.len);
        (global.name.clone(), Variable { at: at(i), ty, len })
    };
    globals.map(place).collect()
}

fn named(program: &Program, addresses: impl Iterator<Item = u32>) -> Vec<(u32, String)> {
    let names = program.funcs.iter().map(|func| func.name.clone());
    let mut functions: Vec<_> = addresses.zip(names).collect();
    functions.sort();
    functions
}

/// What was in the memory of a console at the end of a frame.
#[derive(Clone)]
pub struct Memory {
    pub build: Arc<Build>,
    inside: Inside,
}

impl Memory {
    pub fn new(build: Arc<Build>) -> Memory {
        let work_ram = vec![0; 0x2_0000];
        Memory {
            build,
            inside: Inside { work_ram, stack: 0 },
        }
    }

    /// Looks into the console again. Not while the program is at work on a frame, as half of
    /// its numbers are then old and half of them new; it says whether it was not.
    pub fn look(&mut self, machine: &mut dyn Machine) -> bool {
        let inside = machine.look_inside().expect("a console");
        let at = self.build.at_work;
        let waits = inside.work_ram[at..at + 2] == [0, 0];
        if waits {
            self.inside = inside;
        }
        waits
    }

    /// A variable by the name it has in the source; a field after a dot.
    pub fn get(&self, name: &str) -> i32 {
        let variable = self.variable(name);
        assert!(variable.len.is_none(), "{name} is a list");
        self.read(variable, 0)
    }

    /// An element of a list, or a field of a component of an entity.
    pub fn at(&self, name: &str, i: usize) -> i32 {
        let variable = self.variable(name);
        let len = usize::from(variable.len.expect("a list"));
        assert!(i < len, "{name} has only {len}");
        self.read(variable, i)
    }

    pub fn len(&self, name: &str) -> usize {
        self.variable(name).len.expect("a list").into()
    }

    /// Whether a flag of the story is set.
    pub fn is(&self, name: &str) -> bool {
        self.at("flags", super::bot::flag(name)) != 0
    }

    /// Who fights whom, for whoever has to find out why it does not go on.
    pub fn fight(&self) -> String {
        let all = |name: &str| (0..3).map(|i| self.at(name, i)).collect::<Vec<_>>();
        format!(
            "foes {} {:?} health {:?} glass {:?}, orders {:?}, heroes {:?} forward {:?}, round {}",
            self.get("foes.size"),
            all("foes.kind"),
            all("foes.hp"),
            all("foes.glass"),
            all("orders.foe"),
            all("hero.hp"),
            all("stances.hero_dx"),
            self.get("fight_now.round"),
        )
    }

    /// What is in a cell of the 32 columns that every machine shows, in `front`.
    pub fn on_screen(&self, x: i32, y: i32) -> i32 {
        let left = if self.build.target == Target::Snes {
            0
        } else {
            4
        };
        let x = (self.get("corner.x") + left + x) as usize & 63;
        let y = (self.get("corner.y") + y) as usize & 31;
        let ram = &self.inside.work_ram;
        if self.build.target == Target::Snes {
            // `MAP` in rivet-w65816/src/runtime/vars.s, and `rt_set_cell`: two halves of 32
            // columns, one after the other.
            let at = 0x3800 + (x >> 5) * 0x800 + y * 64 + (x & 31) * 2;
            return i32::from(u16::from_le_bytes([ram[at], ram[at + 1]]));
        }
        // `SHADOW_FRONT` in rivet-m68k/runtime/defs.s.
        let at = y * 128 + x * 2;
        i32::from(u16::from_be_bytes([ram[at], ram[at + 1]]))
    }

    fn variable(&self, name: &str) -> Variable {
        let found = self.build.variables.get(name);
        *found.unwrap_or_else(|| panic!("there is no {name}"))
    }

    fn read(&self, variable: Variable, i: usize) -> i32 {
        let Variable { at, ty, len } = variable;
        let bytes = |at: usize| [self.inside.work_ram[at], self.inside.work_ram[at + 1]];
        if self.build.target == Target::Snes {
            let word = |at: usize| u16::from_le_bytes(bytes(at));
            // A long list has all low words first.
            let high = 2 * usize::from(len.unwrap_or(1));
            let low = word(at + 2 * i);
            return number(ty, low, || word(at + 2 * i + high));
        }
        let word = |at: usize| u16::from_be_bytes(bytes(at));
        match ty {
            Ty::U8 if len.is_some() => self.inside.work_ram[at + i].into(),
            Ty::I32 => number(ty, word(at + 4 * i + 2), || word(at + 4 * i)),
            _ => number(ty, word(at + 2 * i), || 0),
        }
    }

    /// The entities that have all of some components.
    pub fn entities<'a>(&'a self, with: &'a [&str]) -> impl Iterator<Item = usize> + 'a {
        let slots = 0..self.get("__high") as usize;
        slots.filter(|slot| with.iter().all(|component| self.has(*slot, component)))
    }

    pub fn has(&self, entity: usize, component: &str) -> bool {
        let bit = self.build.components[component];
        let mask = self.at("__mask", entity) | self.at("__more", entity) << 16;
        mask & 1 != 0 && mask >> bit & 1 != 0
    }

    // ---- What runs ----

    /// The functions that run now, the innermost first. Those that the compiler has put into
    /// others are not among them.
    pub fn trace(&self) -> Vec<&str> {
        if self.build.target == Target::Snes {
            self.trace_snes()
        } else {
            self.trace_mega_drive()
        }
    }

    /// Whether a function is among those that run now.
    pub fn runs(&self, function: &str) -> bool {
        self.trace().contains(&function)
    }

    /// Return addresses are 4 bytes long; before each is the `jsr` that put it there.
    fn trace_mega_drive(&self) -> Vec<&str> {
        let mut found = Vec::new();
        let mut at = (self.inside.stack & 0xFFFF) as usize;
        while let Some(bytes) = self.inside.work_ram.get(at..at + 4) {
            let back = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            let long = back >= 6 && self.build.rom_at(back - 6, 2) == [0x4E, 0xB9];
            let short = back >= 4 && matches!(self.build.rom_at(back - 4, 2), [0x4E, 0xB8 | 0xBA]);
            if back % 2 == 0 && (long || short) {
                found.extend(self.build.function_at(back));
                at += 4;
            } else {
                at += 2;
            }
        }
        found
    }

    /// `jsl` leaves the bank, too, and `jsr` only what is in it; both leave the address of the
    /// last byte of their own.
    fn trace_snes(&self) -> Vec<&str> {
        const STACK_END: usize = 0x2000;
        let mut found = Vec::new();
        let mut bank = 0;
        let mut at = self.inside.stack as usize + 1;
        while at + 3 <= STACK_END {
            let bytes = &self.inside.work_ram[at..at + 3];
            let near = u32::from(u16::from_le_bytes([bytes[0], bytes[1]]));
            let far = u32::from(bytes[2] & 0x3F) << 16 | near;
            let short = bank << 16 | near;
            if bytes[2] >= 0xC0 && far >= 3 && self.build.rom_at(far - 3, 1) == [0x22] {
                found.extend(self.build.function_at(far));
                bank = far >> 16;
                at += 3;
            } else if near >= 2 && self.build.rom_at(short - 2, 1) == [0x20] {
                found.extend(self.build.function_at(short));
                at += 2;
            } else {
                at += 1;
            }
        }
        found
    }
}

fn number(ty: Ty, low: u16, high: impl FnOnce() -> u16) -> i32 {
    match ty {
        Ty::U8 => i32::from(low & 0xFF),
        Ty::U16 => low.into(),
        Ty::I16 => (low as i16).into(),
        Ty::I32 => (u32::from(high()) << 16 | u32::from(low)) as i32,
    }
}
