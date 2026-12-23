//! Running built code on the 68000 core with a flat memory: ROM at 0, work
//! RAM at `$FF0000`, everything else open.

#![allow(dead_code)]

use m68000_emu::{BusInterface, M68000};
use rivet_m68k::Rom;
use rivet_mir::{Program, Ty};

/// Where calls return to.
const SENTINEL: u32 = 0x00F0_0000;

pub struct Bus<'r> {
    rom: &'r [u8],
    pub ram: Vec<u8>,
    /// Whether writes to the hardware are accepted and dropped.
    pub io: bool,
}

impl Bus<'_> {
    pub fn read(&self, address: u32, bytes: u32) -> u32 {
        (0..bytes).fold(0, |value, i| {
            let at = address.wrapping_add(i) & 0x00FF_FFFF;
            let byte = if at >= 0x00FF_0000 {
                self.ram[(at - 0x00FF_0000) as usize]
            } else {
                // The sound chip is never busy; everything else floats high,
                // which reads as released pad buttons.
                let idle = self.io && (0x00A0_4000..0x00A0_4004).contains(&at);
                let open = if idle { 0 } else { 0xFF };
                self.rom.get(at as usize).copied().unwrap_or(open)
            };
            value << 8 | u32::from(byte)
        })
    }
}

impl BusInterface for Bus<'_> {
    type DebugView<'a>
        = m68000_emu::debug::DummyM68000Debugger
    where
        Self: 'a;

    fn read_byte(&mut self, address: u32) -> u8 {
        self.read(address, 1) as u8
    }

    fn read_word(&mut self, address: u32) -> u16 {
        assert_eq!(address & 1, 0, "odd word read at {address:06X}");
        self.read(address, 2) as u16
    }

    fn write_byte(&mut self, address: u32, value: u8) {
        let at = address & 0x00FF_FFFF;
        if at < 0x00FF_0000 {
            assert!(self.io, "write outside RAM at {at:06X}");
            return;
        }
        self.ram[(at - 0x00FF_0000) as usize] = value;
    }

    fn write_word(&mut self, address: u32, value: u16) {
        assert_eq!(address & 1, 0, "odd word write at {address:06X}");
        let [high, low] = value.to_be_bytes();
        self.write_byte(address, high);
        self.write_byte(address + 1, low);
    }

    fn interrupt_level(&self) -> u8 {
        0
    }

    fn acknowledge_interrupt(&mut self, _level: u8) {}

    fn halt(&self) -> bool {
        false
    }

    fn reset(&self) -> bool {
        false
    }
}

pub struct Machine<'r> {
    pub cpu: M68000,
    pub bus: Bus<'r>,
    rom: &'r Rom,
}

impl<'r> Machine<'r> {
    pub fn new(rom: &'r Rom) -> Self {
        Machine {
            cpu: M68000::builder().build(),
            bus: Bus {
                rom: &rom.bytes,
                ram: vec![0; 0x1_0000],
                io: false,
            },
            rom,
        }
    }

    /// Calls the routine at `label` and returns the cycles it took.
    pub fn call(&mut self, label: &str) -> u64 {
        self.call_until(label, None)
    }

    /// Like [`Machine::call`], but may stop on reaching `stop` instead of
    /// returning.
    pub fn call_until(&mut self, label: &str, stop: Option<&str>) -> u64 {
        let stop = stop.map(|s| self.rom.symbols[s]);
        self.run(label, |pc, _| Some(pc) != stop)
    }

    /// Runs from `label` until it returns or `proceed`, asked before every
    /// instruction, says no. A wait for vertical blank ends at once. Returns
    /// the cycles taken.
    pub fn run(&mut self, label: &str, mut proceed: impl FnMut(u32, &Bus<'_>) -> bool) -> u64 {
        let spin = self.rom.symbols.get("hal_end_frame.spin").copied();
        let target = self.rom.symbols[label];
        let stack = 0x00FF_FFF0;
        self.bus.write_word(stack, (SENTINEL >> 16) as u16);
        self.bus.write_word(stack + 2, SENTINEL as u16);
        self.cpu.set_status_register(0x2700);
        self.cpu.set_supervisor_stack_pointer(stack);
        self.cpu.set_pc(target, &mut self.bus);
        let mut cycles = 0;
        while self.cpu.pc() != SENTINEL && proceed(self.cpu.pc(), &self.bus) {
            if Some(self.cpu.pc()) == spin {
                // The low byte of the long word `rt_vcount`.
                self.bus.ram[0x8013] = self.bus.ram[0x8013].wrapping_add(1);
            }
            cycles += u64::from(self.cpu.execute_instruction(&mut self.bus));
            assert!(cycles < 100_000_000, "{label} does not return");
            assert!(!self.cpu.address_error(), "address error in {label}");
            let pc = self.cpu.pc();
            assert!(
                pc == SENTINEL || (pc as usize) < self.bus.rom.len(),
                "{label} jumped to {pc:06X}"
            );
        }
        if self.cpu.pc() == SENTINEL {
            assert_eq!(self.cpu.stack_pointer(), stack + 4, "unbalanced stack");
        }
        cycles
    }

    /// The values of global `index`.
    pub fn global(&self, program: &Program, index: usize) -> Vec<i32> {
        let global = &program.globals[index];
        let base = self.rom.symbols[&format!("g{index}")];
        let (count, step) = match global.len {
            Some(len) => (u32::from(len), global.ty.bytes()),
            None => (1, global.ty.bytes().max(2)),
        };
        (0..count)
            .map(|i| {
                let raw = self.bus.read(base + i * step, step);
                match global.ty {
                    Ty::I16 => i32::from(raw as u16 as i16),
                    _ => raw as i32,
                }
            })
            .collect()
    }
}
