//! Runs built code on the jgenesis 65816 core with just enough of the machine:
//! ROM, work RAM and the multiply/divide registers with their latency. Or on an SA-1,
//! with the memories and the arithmetic unit that this one has.

// Each test binary uses its own part of this module.
#![allow(dead_code)]

use rivet_mir::{GlobalId, Program, Ty};
use rivet_w65816::{Chip, Rom};
use wdc65816_emu::core::Wdc65816;
use wdc65816_emu::traits::BusInterface;

/// Where in [`Bus::ram`] the internal RAM of an SA-1 is.
const INTERNAL: usize = 0x2_0000;

pub struct Bus<'a> {
    pub rom: &'a [u8],
    /// The two banks of the program's memory, and behind them the internal RAM of an SA-1.
    pub ram: Vec<u8>,
    chip: Option<Chip>,
    /// The arithmetic unit of an SA-1: whether it divides, its operands and its result.
    divides: bool,
    operands: [u8; 4],
    result: u32,
    /// CPU cycles and master clock cycles so far.
    pub cycles: u64,
    pub master: u64,
    multiplicand: u8,
    dividend: u16,
    product: u16,
    quotient: u16,
    ready_at: u64,
    /// The last command for the sound processor, which takes each at once.
    command: u8,
}

impl<'a> Bus<'a> {
    pub fn new(rom: &'a [u8]) -> Self {
        Bus::with_chip(rom, None)
    }

    pub fn with_chip(rom: &'a [u8], chip: Option<Chip>) -> Self {
        Bus {
            rom,
            ram: vec![0; INTERNAL + 0x800],
            chip,
            divides: false,
            operands: [0; 4],
            result: 0,
            cycles: 0,
            master: 0,
            multiplicand: 0xFF,
            dividend: 0xFFFF,
            product: 0,
            quotient: 0,
            ready_at: 0,
            command: 0,
        }
    }

    /// The byte of `ram` at an address of the program.
    fn place(&self, address: u32) -> Option<usize> {
        let (bank, offset) = (address >> 16, address & 0xFFFF);
        if self.chip.is_some() {
            return match (bank, offset) {
                (0x40 | 0x41, _) => Some((address & 0x1_FFFF) as usize),
                (0x00..=0x3F, 0x0000..=0x07FF | 0x3000..=0x37FF) => {
                    Some(INTERNAL + (offset & 0x7FF) as usize)
                }
                _ => None,
            };
        }
        match bank {
            0x7E | 0x7F => Some((address & 0x1_FFFF) as usize),
            0x00..=0x3F | 0x80..=0xBF if offset < 0x2000 => Some(offset as usize),
            _ => None,
        }
    }

    /// Where the stack begins.
    fn stack(&self) -> u16 {
        if self.chip.is_some() { 0x07FF } else { 0x1FFF }
    }

    fn tick(&mut self, master: u64) {
        self.cycles += 1;
        self.master += master;
    }

    /// The SA-1 has no wait states but for the RAM of the cartridge (fullsnes, "SNES Cart SA-1
    /// Timings"), and its cycle is two of the console's master clock.
    fn tick_ram(&mut self, at: usize) {
        self.tick(match self.chip {
            Some(Chip::Sa1) if at < INTERNAL => 4,
            Some(Chip::Sa1) => 2,
            None => 8,
        });
    }

    /// Whether the master clock runs for the console's processor or the SA-1.
    fn tick_other(&mut self) {
        self.tick(if self.chip.is_some() { 2 } else { 6 });
    }

    /// A write to the arithmetic unit: the high byte of the second operand starts it.
    fn write_unit(&mut self, register: u32, value: u8) {
        if register == 0x2250 {
            self.divides = value & 3 == 1;
            return;
        }
        self.operands[(register - 0x2251) as usize] = value;
        if register != 0x2254 {
            return;
        }
        assert!(self.cycles >= self.ready_at, "arithmetic unit still busy");
        self.ready_at = self.cycles + 5;
        let [a0, a1, b0, b1] = self.operands;
        let a = i16::from_le_bytes([a0, a1]);
        self.operands[2..].fill(0);
        if self.divides {
            let b = i32::from(u16::from_le_bytes([b0, b1]));
            assert!(b != 0, "division by zero");
            let (quotient, rest) = (i32::from(a).div_euclid(b), i32::from(a).rem_euclid(b));
            self.result = u32::from(quotient as u16) | (rest as u32) << 16;
            self.operands = [0; 4];
        } else {
            let b = i16::from_le_bytes([b0, b1]);
            self.result = (i32::from(a) * i32::from(b)) as u32;
        }
    }

    fn result(&self, value: u16, high: bool) -> u8 {
        assert!(
            self.cycles >= self.ready_at,
            "multiplier or divider read too early"
        );
        value.to_le_bytes()[usize::from(high)]
    }
}

impl BusInterface for Bus<'_> {
    fn read(&mut self, address: u32) -> u8 {
        if let Some(at) = self.place(address) {
            self.tick_ram(at);
            return self.ram[at];
        }
        let (bank, offset) = (address >> 16, address & 0xFFFF);
        if bank & 0x7F >= 0x40 || offset >= 0x8000 {
            self.tick_other();
            return self.rom[(address & 0x3F_FFFF) as usize & (self.rom.len() - 1)];
        }
        self.tick_other();
        match offset {
            0x2306..=0x2309 if self.chip.is_some() => {
                let half = (self.result >> (((offset & 2) ^ 2) * 8)) as u16;
                self.result(half, offset & 1 == 1)
            }
            _ if self.chip.is_some() => panic!("the SA-1 reads ${address:06X}"),
            0x2140 => self.command,
            0x4214 => self.result(self.quotient, false),
            0x4215 => self.result(self.quotient, true),
            0x4216 => self.result(self.product, false),
            0x4217 => self.result(self.product, true),
            _ => panic!("read of ${address:06X}"),
        }
    }

    fn write(&mut self, address: u32, value: u8) {
        if let Some(at) = self.place(address) {
            self.tick_ram(at);
            self.ram[at] = value;
            return;
        }
        self.tick_other();
        let bank = address >> 16;
        assert!(bank & 0x7F < 0x40, "write to ROM at ${address:06X}");
        match address & 0xFFFF {
            register @ 0x2250..=0x2254 if self.chip.is_some() => self.write_unit(register, value),
            _ if self.chip.is_some() => panic!("the SA-1 writes ${address:06X}"),
            0x2140 => self.command = value,
            0x2141..=0x2143 => {}
            0x4202 => self.multiplicand = value,
            0x4203 => {
                assert!(self.cycles >= self.ready_at, "multiplier still busy");
                self.product = u16::from(self.multiplicand) * u16::from(value);
                self.ready_at = self.cycles + 8;
            }
            0x4204 => self.dividend = self.dividend & 0xFF00 | u16::from(value),
            0x4205 => self.dividend = self.dividend & 0x00FF | u16::from(value) << 8,
            0x4206 => {
                assert!(self.cycles >= self.ready_at, "divider still busy");
                let divisor = u16::from(value);
                self.quotient = self.dividend.checked_div(divisor).unwrap_or(0xFFFF);
                self.product = self.dividend.checked_rem(divisor).unwrap_or(self.dividend);
                self.ready_at = self.cycles + 16;
            }
            _ => panic!("write of ${address:06X}"),
        }
    }

    fn idle(&mut self) {
        self.tick_other();
    }

    fn nmi(&self) -> bool {
        false
    }

    fn acknowledge_nmi(&mut self) {}

    fn irq(&self) -> bool {
        false
    }

    fn halt(&self) -> bool {
        false
    }

    fn reset(&self) -> bool {
        false
    }
}

/// Sets the globals to their initial values, in the layout `Rom` documents.
pub fn init_globals(program: &Program, rom: &Rom, bus: &mut Bus) {
    for (i, global) in program.globals.iter().enumerate() {
        let mut values = global.init.clone();
        values.resize(usize::from(global.len.unwrap_or(1)), 0);
        for (j, value) in values.into_iter().enumerate() {
            write_global(program, rom, bus, GlobalId(i as u16), j, value);
        }
    }
}

/// The work RAM words holding element `index` of a global.
fn places(program: &Program, rom: &Rom, bus: &Bus, id: GlobalId, index: usize) -> [usize; 2] {
    let global = &program.globals[id.index()];
    let base = bus.place(rom.globals[id.index()]).expect("in its memory");
    let low = base + index * 2;
    match global.len {
        Some(len) => [low, low + usize::from(len) * 2],
        None => [base, base + 2],
    }
}

fn word(bus: &Bus, at: usize) -> u16 {
    u16::from_le_bytes([bus.ram[at], bus.ram[at + 1]])
}

pub fn write_global(
    program: &Program,
    rom: &Rom,
    bus: &mut Bus,
    id: GlobalId,
    index: usize,
    value: i32,
) {
    let [low, high] = places(program, rom, bus, id, index);
    bus.ram[low..low + 2].copy_from_slice(&(value as u16).to_le_bytes());
    if program.globals[id.index()].ty == Ty::I32 {
        bus.ram[high..high + 2].copy_from_slice(&((value >> 16) as u16).to_le_bytes());
    }
}

pub fn read_global(program: &Program, rom: &Rom, bus: &Bus, id: GlobalId, index: usize) -> i32 {
    let ty = program.globals[id.index()].ty;
    let [low, high] = places(program, rom, bus, id, index);
    let low = word(bus, low);
    match ty {
        Ty::I32 => i32::from(low) | i32::from(word(bus, high)) << 16,
        Ty::I16 => i32::from(low as i16),
        Ty::U16 => i32::from(low),
        Ty::U8 => {
            assert!(low < 256, "U8 global with high byte: {low:04X}");
            i32::from(low)
        }
    }
}

/// Runs the entry function until it reaches an instruction of its own that
/// jumps to itself. Returns the number of master clock cycles taken.
pub fn run(rom: &Rom, program: &Program, bus: &mut Bus) -> u64 {
    let (master, stack) = run_anywhere(rom, program, bus);
    assert_eq!(stack, bus.stack(), "stack not balanced");
    master
}

/// Like [`run`], but the loop may be in a function the entry called. Also
/// returns the stack pointer.
pub fn run_anywhere(rom: &Rom, program: &Program, bus: &mut Bus) -> (u64, u16) {
    let start = rom.functions[program.entry.index()];
    let mut cpu = Wdc65816::new();
    let mut registers = cpu.registers().clone();
    registers.emulation_mode = false;
    registers.p = 0x04.into();
    registers.s = bus.stack();
    registers.d = 0;
    registers.dbr = if bus.chip.is_some() { 0x40 } else { 0x7E };
    registers.pbr = (start >> 16) as u8;
    registers.pc = start as u16;
    cpu.set_registers(registers);
    let master = bus.master;
    let mut last = start;
    for _ in 0..50_000_000u32 {
        cpu.tick(bus);
        if !cpu.is_mid_instruction() {
            let now = u32::from(cpu.registers().pbr) << 16 | u32::from(cpu.registers().pc);
            // `mvn` stays where it is for every byte it copies.
            let copying = bus.rom[(now & 0x3F_FFFF) as usize & (bus.rom.len() - 1)] == 0x54;
            if now == last && !copying {
                return (bus.master - master, cpu.registers().s);
            }
            last = now;
        }
    }
    panic!("the program did not stop");
}
