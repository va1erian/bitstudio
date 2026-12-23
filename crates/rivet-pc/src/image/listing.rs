//! A readable disassembly.

use std::fmt::Write;

use super::Image;

impl Image {
    /// The program as text: memory regions, then every instruction with its
    /// function and source line. `Slot(n)` is memory word `n`.
    pub fn listing(&self) -> String {
        let mut out = format!(
            "; {}\n; {} words of memory, {} instructions\n",
            self.title,
            self.memory_len,
            self.code.len()
        );
        for (id, region) in self.regions.iter().enumerate() {
            let _ = writeln!(
                out,
                "; region {id}: `{}` at {}, {} elements",
                region.name, region.base, region.len
            );
        }
        let mut lines = self.lines.iter().peekable();
        for (pc, op) in self.code.iter().enumerate() {
            for func in self.funcs.iter().filter(|f| f.entry as usize == pc) {
                let _ = writeln!(out, "{}:", func.name);
            }
            if lines.next_if(|e| e.pc as usize == pc).is_some()
                && let Some(location) = self.location(pc)
            {
                let _ = writeln!(out, "    ; {location}");
            }
            let _ = writeln!(out, "{pc:6}  {op:?}");
        }
        out
    }
}
