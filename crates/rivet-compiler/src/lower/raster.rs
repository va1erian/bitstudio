//! The calls that make lines of the picture: what each is given, and what that costs.
//! Their values are worked out where they are written, so that the names of a computed
//! array are seen there.

use rivet_syntax::Span;
use rivet_syntax::ast::{Expr, ExprKind, Name};

use super::Lowerer;
use crate::context::{Checked, Symbol};
use crate::raster::{self, Kind};
use crate::types::Type;

/// The last line a gradient can name.
const LAST_LINE: i16 = 1023;
const MAX_PERIOD: i16 = 1024;
const MAX_SIZE: i16 = 256;
/// What a Super Nintendo has for the ends of a window is a byte.
const MAX_RADIUS: i16 = 255;

impl<'a> Lowerer<'_, 'a> {
    /// `gradient(line, color, ..)`: the lines between two that are named mix their
    /// colours.
    pub(super) fn gradient(&mut self, name: &Name, args: &'a [Expr]) -> Checked<i32> {
        let (pairs, rest) = args.as_chunks::<2>();
        if pairs.is_empty() || !rest.is_empty() {
            let help = "as in `gradient(0, color(0, 0, 64), 90, color(255, 160, 80))`";
            let message = "`gradient` takes lines, each with a colour";
            return self.cx.error_help(name.span, message, help);
        }
        let mut lines: Vec<u16> = Vec::new();
        let mut before = [0; 3];
        for [line, color] in pairs {
            let at = self.stop(line, lines.len())?;
            let color = self.mixable(color)?;
            let first = lines.is_empty();
            // Counted from the stop before, which is the line before the next.
            let steps = usize::from(at) + 1 - lines.len();
            self.work(steps, name.span)?;
            for step in 1..=steps {
                let parts = if first {
                    color
                } else {
                    raster::mix(before, color, step, steps)
                };
                lines.push(self.cx.target.color(parts));
            }
            before = color;
        }
        self.store(name.span, Kind::Gradient, lines)
    }

    /// `wave(size, period)`: up to `size` pixels to each side, and the same again
    /// every `period` lines.
    pub(super) fn wave(&mut self, name: &Name, args: &'a [Expr]) -> Checked<i32> {
        let [size, period] = args else {
            let help = "as in `wave(3, 32)`";
            let message = "`wave` takes 2 values: pixels to each side, and lines";
            return self.cx.error_help(name.span, message, help);
        };
        let size = self.within(size, 0, MAX_SIZE)?;
        let period = self.within(period, 2, MAX_PERIOD)?;
        let period = period as u16;
        let count = raster::wave_lines(period);
        self.work(count, name.span)?;
        let lines = (0..count).map(|line| raster::sway(size, period, line as u16));
        self.store(name.span, Kind::Wave(period), lines.collect())
    }

    /// `spotlight(bright, all)`: the radii of its bright part and of all of it.
    pub(super) fn spotlight(&mut self, name: &Name, args: &'a [Expr]) -> Checked<i32> {
        let [bright, all] = args else {
            let help = "as in `spotlight(40, 52)`";
            let message = "`spotlight` takes 2 values: how far it is bright, and how far one sees";
            return self.cx.error_help(name.span, message, help);
        };
        let radius = self.within(all, 1, MAX_RADIUS)?;
        let bright = self.within(bright, 0, radius)?;
        // A circle has two lines for each pixel of its radius.
        let count = 2 * (radius + bright) as usize;
        self.work(count, name.span)?;
        let lines = [radius, bright].into_iter().flat_map(raster::disc);
        self.store(
            name.span,
            Kind::Spotlight(2 * radius as u16),
            lines.collect(),
        )
    }

    fn store(&mut self, span: Span, kind: Kind, lines: Vec<u16>) -> Checked<i32> {
        raster::store(self.cx, span, kind, lines).or_else(|message| self.cx.error(span, message))
    }

    /// A line of a gradient, which has to be below the `next - 1` before it.
    fn stop(&mut self, expr: &'a Expr, next: usize) -> Checked<u16> {
        let line = self.known_now(expr, Type::I16)? as i16;
        let message = if !(0..=LAST_LINE).contains(&line) {
            format!("the lines of a gradient go from 0 to {LAST_LINE}")
        } else if usize::from(line as u16) < next {
            format!("line {line} has to come after line {}", next - 1)
        } else {
            return Ok(line as u16);
        };
        self.cx.error(expr.span, message)
    }

    fn within(&mut self, expr: &'a Expr, low: i16, high: i16) -> Checked<i16> {
        let value = self.known_now(expr, Type::I16)? as i16;
        if (low..=high).contains(&value) {
            return Ok(value);
        }
        self.cx
            .error(expr.span, format!("this goes from {low} to {high}"))
    }

    /// The red, green and blue of a colour. A machine's own colours are too few to
    /// mix, so this looks for the `color(..)` it comes from.
    fn mixable(&mut self, expr: &'a Expr) -> Checked<[u8; 3]> {
        // Also finds constants defined by themselves, which would have no end.
        self.known_now(expr, Type::Color)?;
        match &expr.kind {
            ExprKind::Call(name, args) if name.text == "color" => self.color_parts(name.span, args),
            // Only its colour of the machine is kept.
            ExprKind::Name(name) if self.computing() && self.find(name).is_some() => {
                let message = format!("a gradient cannot mix `{name}`, which is not a constant");
                let help = "write `color(..)` here, or declare it with `let` at the top of a file";
                self.cx.error_help(expr.span, message, help)
            }
            ExprKind::Name(name) if let Some(Symbol::Const(id)) = self.cx.symbol(name) => {
                self.mixable_constant(id, expr.span)
            }
            _ => self.not_mixable(expr.span),
        }
    }

    /// The same of the constant `id`, which `span` reads.
    fn mixable_constant(&mut self, id: usize, span: Span) -> Checked<[u8; 3]> {
        if let Some(parts) = self.cx.raster.mixed.get(&id) {
            return Ok(*parts);
        }
        let mut value = &self.cx.constants[id].variable.value;
        loop {
            match &value.kind {
                ExprKind::Call(name, args) if name.text == "color" => {
                    // The names of a computed array that reads it are not its own.
                    let parts = self.cx.unbound(|cx| {
                        Lowerer::new(cx, &[], Type::Unit).color_parts(name.span, args)
                    })?;
                    self.cx.raster.mixed.insert(id, parts);
                    return Ok(parts);
                }
                ExprKind::Name(name) if let Some(Symbol::Const(next)) = self.cx.symbol(name) => {
                    value = &self.cx.constants[next].variable.value;
                }
                _ => return self.not_mixable(span),
            }
        }
    }

    fn not_mixable<T>(&mut self, span: Span) -> Checked<T> {
        let message = "a gradient mixes `color(..)`, or constants that are one";
        self.cx.error(span, message)
    }

    /// The parts of `color(red, green, blue)`, which are constants.
    pub(super) fn color_parts(&mut self, span: Span, args: &'a [Expr]) -> Checked<[u8; 3]> {
        let [r, g, b] = args else {
            let message = "`color` takes 3 values: red, green and blue";
            return self.cx.error(span, message);
        };
        let mut parts = [0; 3];
        for (part, arg) in parts.iter_mut().zip([r, g, b]) {
            *part = self.known_now(arg, Type::U8)? as u8;
        }
        Ok(parts)
    }
}
