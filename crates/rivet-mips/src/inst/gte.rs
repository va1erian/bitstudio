//! The second processor of a PlayStation, which computes with points and colours (psx-spx,
//! `geometrytransformationenginegte.md`, "GTE Overview" and "GTE Command Encoding").

operations!(
    /// Work for the second processor. The bits are those that official tools make.
    Geometry {
        /// Turns, moves and projects one point.
        Rtps = "rtps", 0x4A18_0001;
        /// The same for three points.
        Rtpt = "rtpt", 0x4A28_0030;
        /// Which way round the last three points on the screen go.
        Nclip = "nclip", 0x4B40_0006;
        /// The mean depth of three points.
        Avsz3 = "avsz3", 0x4B58_002D;
        /// The mean depth of four points.
        Avsz4 = "avsz4", 0x4B68_002E;
        /// The colour of a corner in the light that falls on a face.
        Nccs = "nccs", 0x4B08_041B;
        /// A colour on its way to another.
        Dpcs = "dpcs", 0x4A78_0010;
        /// The light that falls on a face.
        Ncs = "ncs", 0x4AC8_041E;
        /// A colour in the light that is in the registers for results.
        Dcpl = "dcpl", 0x4A68_0029;
        /// Adds a multiple of the results to what they were, and leaves none below 0.
        Gpl = "gpl", 0x4BA8_043E;
        /// `MVMVA` of the first point with the matrix of the lights and what is added to
        /// their colours: how much there is of three lights.
        Lights = "lights", 0x4A4A_2012;
        /// `MVMVA` of the results with the matrix of the colours, without a shift: how much
        /// light three lights make together.
        Colors = "colors", 0x4A45_E012;
    }
);

operations!(
    /// Copies between a register and one of another processor.
    Transfer {
        /// From the data of the second processor.
        Mfc2 = "mfc2", 0x4800_0000;
        /// From its settings.
        Cfc2 = "cfc2", 0x4840_0000;
        /// To its data.
        Mtc2 = "mtc2", 0x4880_0000;
        /// To its settings.
        Ctc2 = "ctc2", 0x48C0_0000;
        /// To the system registers of the processor itself.
        Mtc0 = "mtc0", 0x4080_0000;
        /// From those.
        Mfc0 = "mfc0", 0x4000_0000;
        /// To the unit for floats of a VR4300.
        Mtc1 = "mtc1", 0x4480_0000;
        /// From that.
        Mfc1 = "mfc1", 0x4400_0000;
        /// To its settings, which are in register 31.
        Ctc1 = "ctc1", 0x44C0_0000;
    }
);

impl Transfer {
    /// Whether it brings something into a register of the first processor.
    pub const fn fetches(self) -> bool {
        matches!(
            self,
            Transfer::Mfc2 | Transfer::Cfc2 | Transfer::Mfc0 | Transfer::Mfc1
        )
    }
}

operations!(
    /// Between the data of the second processor and memory.
    DataMemory {
        /// Loads 32 bits.
        Lwc2 = "lwc2", 0x32;
        /// Stores 32 bits.
        Swc2 = "swc2", 0x3A;
    }
);
