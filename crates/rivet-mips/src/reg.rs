//! The registers and what each is for.

/// A register of the processor, 0 to 31.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Reg(u8);

const NAMES: [&str; 32] = [
    "zero", "at", "v0", "v1", "a0", "a1", "a2", "a3", "t0", "t1", "t2", "t3", "t4", "t5", "t6",
    "t7", "s0", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "t8", "t9", "k0", "k1", "gp", "sp", "s8",
    "ra",
];

impl Reg {
    /// Always 0.
    pub const ZERO: Reg = Reg(0);
    /// Never holds a value from one step of the generated code to the next.
    pub const AT: Reg = Reg(1);
    /// The result of a function.
    pub const V0: Reg = Reg(2);
    /// Like [`Reg::AT`], for steps that need two.
    pub const V1: Reg = Reg(3);
    /// The middle of the variables that one instruction reaches.
    pub const GP: Reg = Reg(28);
    /// The top of the stack, which grows down.
    pub const SP: Reg = Reg(29);
    /// Where a function returns to.
    pub const RA: Reg = Reg(31);
    /// The first four parameters. A function without calls keeps variables here.
    pub const PARAMS: [Reg; 4] = [Reg(4), Reg(5), Reg(6), Reg(7)];
    /// The values of an expression while it is computed.
    pub const TEMPS: [Reg; 8] = [
        Reg(8),
        Reg(9),
        Reg(10),
        Reg(11),
        Reg(12),
        Reg(13),
        Reg(14),
        Reg(15),
    ];
    /// What `__fix_div` divides, and by what. It leaves the quotient in the first.
    pub const DIVISION: [Reg; 2] = [Reg(24), Reg(25)];
    /// Variables that survive calls: who uses one puts it back.
    pub const SAVED: [Reg; 9] = [
        Reg(16),
        Reg(17),
        Reg(18),
        Reg(19),
        Reg(20),
        Reg(21),
        Reg(22),
        Reg(23),
        Reg(30),
    ];

    /// The number in an instruction.
    pub const fn number(self) -> u32 {
        self.0 as u32
    }

    /// The register called `name`, without a `$`.
    pub fn named(name: &str) -> Option<Reg> {
        let at = NAMES.iter().position(|n| *n == name)?;
        Some(Reg(at as u8))
    }
}

impl std::fmt::Display for Reg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(NAMES[usize::from(self.0)])
    }
}
