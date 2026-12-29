//! An R3000 that is stricter than the real one: what a program may not count on, such
//! as a register right after it is loaded, stops the test. As a VR4300 it has the bytes of
//! its numbers the other way round, and waits for a load.

use std::collections::HashMap;

use rivet_mips::Processor;

/// Where programs are put, as on a PlayStation.
pub const BASE: u32 = 0x8001_0000;
const MEMORY: usize = 0x20_0000;
/// Where calls return to.
const SENTINEL: u32 = 0x8000_0100;
const STACK: u32 = 0x801F_FF00;

pub struct Cpu {
    processor: Processor,
    regs: [u32; 32],
    /// `None` while the work on them may still be undone by an earlier fetch.
    hi: u32,
    lo: u32,
    memory: Vec<u8>,
    pc: u32,
    /// What runs behind the instruction at `pc`.
    next: u32,
    /// The register that the last instruction has loaded.
    loaded: Option<usize>,
    /// How many instructions ago `hi` or `lo` was read.
    since_fetch: u32,
    /// The instructions so far.
    pub count: u64,
}

impl Cpu {
    /// A machine with a program at [`BASE`].
    pub fn new(program: &[u8], processor: Processor) -> Cpu {
        let mut memory = vec![0xA5; MEMORY];
        memory[(BASE & 0x1F_FFFF) as usize..][..program.len()].copy_from_slice(program);
        Cpu {
            processor,
            regs: std::array::from_fn(|i| if i == 0 { 0 } else { 0xDEAD_0000 | i as u32 }),
            hi: 0,
            lo: 0,
            memory,
            pc: 0,
            next: 0,
            loaded: None,
            since_fetch: 9,
            count: 0,
        }
    }

    fn at(&self, address: u32, bytes: u32) -> usize {
        let pc = self.pc;
        assert_eq!(address % bytes, 0, "odd address {address:08X} at {pc:08X}");
        let at = (address & 0x1FFF_FFFF) as usize;
        let fits = (0x8000_0000..0x8020_0000).contains(&address);
        assert!(fits, "no memory at {address:08X}, wanted at {pc:08X}");
        at
    }

    pub fn read(&self, address: u32, bytes: u32) -> u32 {
        let at = self.at(address, bytes);
        let all = self.memory[at..][..bytes as usize].iter();
        let more = |value, byte: &u8| value << 8 | u32::from(*byte);
        match self.processor {
            Processor::R3000 => all.rev().fold(0, more),
            Processor::Vr4300 => all.fold(0, more),
        }
    }

    pub fn write(&mut self, address: u32, bytes: u32, value: u32) {
        let at = self.at(address, bytes);
        let bytes = bytes as usize;
        let to = &mut self.memory[at..][..bytes];
        match self.processor {
            Processor::R3000 => to.copy_from_slice(&value.to_le_bytes()[..bytes]),
            Processor::Vr4300 => to.copy_from_slice(&value.to_be_bytes()[4 - bytes..]),
        }
    }

    /// Calls a routine with arguments and returns what it does. The registers that it
    /// has to keep must be as before.
    pub fn call(&mut self, symbols: &HashMap<String, u32>, name: &str, args: &[u32]) -> u32 {
        self.regs[4..4 + args.len()].copy_from_slice(args);
        self.regs[28] = symbols["__gp"];
        self.regs[29] = STACK;
        self.regs[31] = SENTINEL;
        let kept = |cpu: &Cpu| [&cpu.regs[16..24], &cpu.regs[28..31]].concat();
        let before = kept(self);
        (self.pc, self.next) = (symbols[name], symbols[name] + 4);
        while self.pc != SENTINEL {
            self.step();
            assert!(self.count < 50_000_000, "{name} does not return");
        }
        assert_eq!(kept(self), before, "{name} does not put back what it uses");
        self.regs[2]
    }

    fn step(&mut self) {
        let word = self.read(self.pc, 4);
        let (s, t, d) = (word >> 21 & 31, word >> 16 & 31, word >> 11 & 31);
        let (s, t, d) = (s as usize, t as usize, d as usize);
        let immediate = word as u16;
        let signed = i32::from(immediate as i16) as u32;
        let loaded = self.loaded.take();
        let pc = self.pc;
        let read = |reg: usize| {
            assert!(
                loaded != Some(reg) || reg == 0,
                "{reg} is not there yet at {pc:08X}"
            );
            self.regs[reg]
        };
        self.since_fetch += 1;
        self.count += 1;
        let mut after = self.next.wrapping_add(4);
        let is_slot = self.next != self.pc.wrapping_add(4);
        let mut jump = |to: u32| {
            assert!(!is_slot, "a jump behind a jump at {pc:08X}");
            after = to;
        };
        let branch = self.next.wrapping_add(signed << 2);
        let mut result = None;
        match word >> 26 {
            0 => match word & 63 {
                0x00 => result = Some((d, read(t) << (word >> 6 & 31))),
                0x02 => result = Some((d, read(t) >> (word >> 6 & 31))),
                0x03 => result = Some((d, (read(t) as i32 >> (word >> 6 & 31)) as u32)),
                0x04 => result = Some((d, read(t) << (read(s) & 31))),
                0x06 => result = Some((d, read(t) >> (read(s) & 31))),
                0x07 => result = Some((d, (read(t) as i32 >> (read(s) & 31)) as u32)),
                0x08 => jump(read(s)),
                0x10 => {
                    result = Some((d, self.hi));
                    self.since_fetch = 0;
                }
                0x12 => {
                    result = Some((d, self.lo));
                    self.since_fetch = 0;
                }
                0x18 => {
                    let product = i64::from(read(s) as i32) * i64::from(read(t) as i32);
                    (self.hi, self.lo) = ((product >> 32) as u32, product as u32);
                    assert!(self.since_fetch > 2, "too soon to multiply at {pc:08X}");
                }
                0x1A | 0x1B => {
                    let (a, b) = (read(s), read(t));
                    (self.hi, self.lo) = divide(a, b, word & 1 == 0);
                    assert!(self.since_fetch > 2, "too soon to divide at {pc:08X}");
                }
                0x21 => result = Some((d, read(s).wrapping_add(read(t)))),
                0x23 => result = Some((d, read(s).wrapping_sub(read(t)))),
                0x24 => result = Some((d, read(s) & read(t))),
                0x25 => result = Some((d, read(s) | read(t))),
                0x26 => result = Some((d, read(s) ^ read(t))),
                0x27 => result = Some((d, !(read(s) | read(t)))),
                0x2A => result = Some((d, u32::from((read(s) as i32) < read(t) as i32))),
                0x2B => result = Some((d, u32::from(read(s) < read(t)))),
                _ => panic!("no instruction {word:08X} at {pc:08X}"),
            },
            0x01 => {
                if ((read(s) as i32) < 0) == (t == 0) {
                    jump(branch);
                }
            }
            0x02 => jump(self.next & 0xF000_0000 | (word & 0x03FF_FFFF) << 2),
            0x03 => {
                jump(self.next & 0xF000_0000 | (word & 0x03FF_FFFF) << 2);
                result = Some((31, self.next.wrapping_add(4)));
            }
            op @ (0x04 | 0x05) => {
                if (read(s) == read(t)) == (op == 0x04) {
                    jump(branch);
                }
            }
            op @ (0x06 | 0x07) => {
                if (read(s) as i32 <= 0) == (op == 0x06) {
                    jump(branch);
                }
            }
            0x09 => result = Some((t, read(s).wrapping_add(signed))),
            0x0A => result = Some((t, u32::from((read(s) as i32) < signed as i32))),
            0x0B => result = Some((t, u32::from(read(s) < signed))),
            0x0C => result = Some((t, read(s) & u32::from(immediate))),
            0x0D => result = Some((t, read(s) | u32::from(immediate))),
            0x0E => result = Some((t, read(s) ^ u32::from(immediate))),
            0x0F => result = Some((t, u32::from(immediate) << 16)),
            op @ (0x21 | 0x23 | 0x24 | 0x25) => {
                let address = read(s).wrapping_add(signed);
                let value = match op {
                    0x21 => self.read(address, 2) as u16 as i16 as i32 as u32,
                    0x23 => self.read(address, 4),
                    0x24 => self.read(address, 1),
                    _ => self.read(address, 2),
                };
                result = Some((t, value));
                self.loaded = (self.processor == Processor::R3000).then_some(t);
            }
            op @ (0x28 | 0x29 | 0x2B) => {
                let (address, value) = (read(s).wrapping_add(signed), read(t));
                let bytes = [1, 2, 0, 4][op as usize - 0x28];
                self.write(address, bytes, value);
            }
            _ => panic!("no instruction {word:08X} at {pc:08X}"),
        }
        if let Some((to, value)) = result
            && to != 0
        {
            self.regs[to] = value;
        }
        (self.pc, self.next) = (self.next, after);
    }
}

/// Remainder and quotient, also where there are none (psx-spx,
/// `cpuspecifications.md`, "Multiply/Divide").
fn divide(a: u32, b: u32, signed: bool) -> (u32, u32) {
    let (x, y) = (a as i32, b as i32);
    match (signed, b) {
        (true, 0) => (a, if x < 0 { 1 } else { u32::MAX }),
        (false, 0) => (a, u32::MAX),
        (true, _) => (x.wrapping_rem(y) as u32, x.wrapping_div(y) as u32),
        (false, _) => (a % b, a / b),
    }
}
