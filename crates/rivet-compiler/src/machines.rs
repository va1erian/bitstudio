//! Words that only some machines have.

use rivet_mir::Target;
use rivet_syntax::ast::Name;

use crate::context::{Checked, Context};
use crate::{builtins, space};

impl Context<'_> {
    /// Checks that this kind of project, and this machine, has `object` and `object.name`.
    pub fn has_word(&mut self, object: &str, name: &Name) -> Checked<()> {
        let kind = self.target.kind();
        let whole = space::missing(kind, "", object);
        if let Some(message) = whole.or_else(|| space::missing(kind, object, &name.text)) {
            return self.error(name.span, message);
        }
        let Some(op) = builtins::needed_for(object, &name.text) else {
            return Ok(());
        };
        let message = format!("a {} has no `{object}.{}`", self.target.title(), name.text);
        if !op.is_on(self.target) {
            let help = "a file for the other machines can use it, as `light.snes.pc.rv`";
            return self.error_help(name.span, message, help);
        }
        // Both are sent by DMA, which has a channel left for one of them only: see
        // `runtime/spans.s` of `rivet-w65816`.
        if self.target == Target::Snes && self.canvas.is_some() {
            return self.error(name.span, format!("{message} beside a canvas"));
        }
        Ok(())
    }
}
