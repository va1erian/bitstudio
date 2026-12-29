//! The instructions of the RSP, the processor that the geometry runs on. The numbers are those
//! of libdragon's `include/rsp.inc` and, for the scalar half, of MIPS I.

/// How the words after the name of an instruction are put into it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// `rd, rs, rt`
    Three,
    /// `rd, rt, amount`
    Shift,
    /// `rt, rs, number`
    Number,
    /// `rt, number`
    Upper,
    /// `rt, offset(rs)`
    Memory,
    /// `rs, rt, label`
    Branch,
    /// `rs, label`; the number is the condition
    Sign(u32),
    /// `label`
    Jump,
    /// `rs`
    Register,
    /// Nothing.
    Alone,
    /// `rt, number of a register`: one of the unit whose move this is
    Control,
    /// `rt, vector.element`
    Lane,
    /// `vd, vs, vt.elements`
    Vector,
    /// `vd.element, vt.element`
    Single,
    /// `vd, part`: 0 for the upper, 1 for the middle and 2 for the lower
    Accumulator,
    /// `vt.byte, offset(rs)`, with offsets in so many bytes
    Slices(i64),
}

const LOAD: u32 = 0x32 << 26;
const STORE: u32 = 0x3A << 26;
const COP0: u32 = 0x10 << 26;
const COP2: u32 = 0x12 << 26;
const VECTOR: u32 = COP2 | 1 << 25;

const fn slices(name: &'static str, base: u32, code: u32, bytes: i64) -> (&'static str, Form, u32) {
    (name, Form::Slices(bytes), base | code << 11)
}

const fn vector(name: &'static str, code: u32) -> (&'static str, Form, u32) {
    (name, Form::Vector, VECTOR | code)
}

/// Each instruction that the microcode has, with the bits that all of its kind have.
const ALL: [(&str, Form, u32); 76] = [
    ("addu", Form::Three, 0x21),
    ("subu", Form::Three, 0x23),
    ("and", Form::Three, 0x24),
    ("or", Form::Three, 0x25),
    ("slt", Form::Three, 0x2A),
    ("sltu", Form::Three, 0x2B),
    ("sll", Form::Shift, 0x00),
    ("srl", Form::Shift, 0x02),
    ("sra", Form::Shift, 0x03),
    ("addiu", Form::Number, 0x09 << 26),
    ("slti", Form::Number, 0x0A << 26),
    ("andi", Form::Number, 0x0C << 26),
    ("ori", Form::Number, 0x0D << 26),
    ("xori", Form::Number, 0x0E << 26),
    ("lui", Form::Upper, 0x0F << 26),
    ("lh", Form::Memory, 0x21 << 26),
    ("lw", Form::Memory, 0x23 << 26),
    ("lbu", Form::Memory, 0x24 << 26),
    ("lhu", Form::Memory, 0x25 << 26),
    ("sh", Form::Memory, 0x29 << 26),
    ("sw", Form::Memory, 0x2B << 26),
    ("beq", Form::Branch, 0x04 << 26),
    ("bne", Form::Branch, 0x05 << 26),
    ("bgtz", Form::Sign(0), 0x07 << 26),
    ("bltz", Form::Sign(0), 0x01 << 26),
    ("bgez", Form::Sign(1), 0x01 << 26),
    ("j", Form::Jump, 0x02 << 26),
    ("jal", Form::Jump, 0x03 << 26),
    ("jr", Form::Register, 0x08),
    ("nop", Form::Alone, 0),
    ("break", Form::Alone, 0x0D),
    ("mfc0", Form::Control, COP0),
    ("mtc0", Form::Control, COP0 | 4 << 21),
    ("ctc2", Form::Control, COP2 | 6 << 21),
    ("mfc2", Form::Lane, COP2),
    ("mtc2", Form::Lane, COP2 | 4 << 21),
    slices("lsv", LOAD, 1, 2),
    slices("llv", LOAD, 2, 4),
    slices("ldv", LOAD, 3, 8),
    slices("lqv", LOAD, 4, 16),
    slices("lpv", LOAD, 6, 8),
    slices("luv", LOAD, 7, 8),
    slices("ltv", LOAD, 11, 16),
    slices("ssv", STORE, 1, 2),
    slices("slv", STORE, 2, 4),
    slices("sdv", STORE, 3, 8),
    slices("sqv", STORE, 4, 16),
    slices("suv", STORE, 7, 8),
    slices("stv", STORE, 11, 16),
    vector("vmulf", 0x00),
    vector("vmudl", 0x04),
    vector("vmudm", 0x05),
    vector("vmudn", 0x06),
    vector("vmudh", 0x07),
    vector("vmacf", 0x08),
    vector("vmadl", 0x0C),
    vector("vmadm", 0x0D),
    vector("vmadn", 0x0E),
    vector("vmadh", 0x0F),
    vector("vadd", 0x10),
    vector("vsub", 0x11),
    vector("vabs", 0x13),
    vector("vaddc", 0x14),
    vector("vsubc", 0x15),
    vector("vlt", 0x20),
    vector("vne", 0x22),
    vector("vge", 0x23),
    vector("vmrg", 0x27),
    vector("vand", 0x28),
    vector("vor", 0x2A),
    vector("vxor", 0x2C),
    ("vsar", Form::Accumulator, VECTOR | 0x1D),
    ("vrcp", Form::Single, VECTOR | 0x30),
    ("vrcpl", Form::Single, VECTOR | 0x31),
    ("vrcph", Form::Single, VECTOR | 0x32),
    ("vmov", Form::Single, VECTOR | 0x33),
];

/// The form and the fixed bits of an instruction.
pub fn find(name: &str) -> Option<(Form, u32)> {
    let found = ALL.iter().find(|(known, ..)| *known == name);
    found.map(|(_, form, bits)| (*form, *bits))
}

/// The scalar registers, in the order of their numbers.
const SCALARS: [&str; 32] = [
    "zero", "at", "v0", "v1", "a0", "a1", "a2", "a3", "t0", "t1", "t2", "t3", "t4", "t5", "t6",
    "t7", "s0", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "t8", "t9", "k0", "k1", "gp", "sp", "s8",
    "ra",
];

pub fn scalar(name: &str) -> Option<u32> {
    let found = SCALARS.iter().position(|known| *known == name);
    found.map(|number| number as u32)
}

/// Which lanes of its second source a vector instruction takes: all, or some in place of
/// others.
pub fn lanes(name: &str) -> Option<u32> {
    let number = |rest: &str, most: u32| rest.parse::<u32>().ok().filter(|n| *n < most);
    match name.split_at_checked(1)? {
        ("q", rest) => number(rest, 2).map(|n| 2 + n),
        ("h", rest) => number(rest, 4).map(|n| 4 + n),
        ("e", rest) => number(rest, 8).map(|n| 8 + n),
        _ => None,
    }
}
