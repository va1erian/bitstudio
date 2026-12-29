//! Gradients, waves and spotlights: lines of the picture that the compiler works out.
//!
//! Their values go to `Assets::lines`, from where `HalOp::Lines` copies them and
//! `HalOp::Spans` reads them. A value of such a type is a position in the table of rasters, which has
//! `[first line, lines, first colour, last colour]` for a gradient and
//! `[first line, period]` for a wave. A spotlight has `[first line, lines]` for all of it,
//! and then the same for its bright part. Position 0 is never used, so that it can
//! mean "nothing" in the prelude.

use std::collections::HashMap;

use rivet_mir::assets::{LINES, MAX_LINES};
use rivet_syntax::Span;
use rivet_syntax::ast::{Expr, ExprKind, Name};

use crate::context::{Checked, Context, Symbol};
use crate::types::Type;

/// The last line a gradient can name.
const LAST_LINE: i16 = 1023;
const MAX_PERIOD: i16 = 1024;
const MAX_SIZE: i16 = 256;
/// What a Super Nintendo has for the ends of a window is a byte.
const MAX_RADIUS: i16 = 255;

/// The lines made so far.
pub struct Raster {
    /// Whether the program gives lines a colour of their own.
    pub colored: bool,
    /// Whether it gives them a scroll of their own.
    pub scrolled: bool,
    /// Whether it lights a part of the picture.
    pub spotlit: bool,
    /// Begins with a screen of zeros: raised by a number, they fill with it.
    lines: Vec<u16>,
    /// The position in the table by what is there, so that nothing is there
    /// twice.
    made: HashMap<(Kind, Vec<u16>), i32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Gradient,
    /// Lines that repeat after so many.
    Wave(u16),
    /// Two circles by their widths, of which the first has so many lines.
    Spotlight(u16),
}

impl Default for Raster {
    fn default() -> Raster {
        Raster {
            colored: false,
            scrolled: false,
            spotlit: false,
            lines: vec![0; LINES],
            made: HashMap::new(),
        }
    }
}

impl Raster {
    /// The pool of the program, empty if it has no use for one.
    pub fn into_lines(self) -> Vec<u16> {
        if self.colored || self.scrolled || self.spotlit {
            self.lines
        } else {
            Vec::new()
        }
    }
}

/// `gradient(line, color, ..)`: the lines between two that are named mix their
/// colours.
pub fn gradient<'a>(cx: &mut Context<'a>, name: &Name, args: &'a [Expr]) -> Checked<i32> {
    let (pairs, rest) = args.as_chunks::<2>();
    if pairs.is_empty() || !rest.is_empty() {
        let help = "as in `gradient(0, color(0, 0, 64), 90, color(255, 160, 80))`";
        return cx.error_help(
            name.span,
            "`gradient` takes lines, each with a colour",
            help,
        );
    }
    let mut lines: Vec<u16> = Vec::new();
    let mut before = [0; 3];
    for [line, color] in pairs {
        let at = usize::from(stop(cx, line, lines.len())?);
        let color = mixable(cx, color)?;
        let first = lines.is_empty();
        let start = lines.len();
        // Counted from the stop before, which is the line before `start`.
        let steps = at + 1 - start;
        for step in 1..=steps {
            let parts = if first {
                color
            } else {
                mix(before, color, step, steps)
            };
            lines.push(cx.target.color(parts));
        }
        before = color;
    }
    store(cx, name.span, Kind::Gradient, lines)
}

/// A line of a gradient, which has to be below the `next - 1` before it.
fn stop<'a>(cx: &mut Context<'a>, expr: &'a Expr, next: usize) -> Checked<u16> {
    let line = cx.eval(expr, Type::I16)? as i16;
    if !(0..=LAST_LINE).contains(&line) {
        let message = format!("the lines of a gradient go from 0 to {LAST_LINE}");
        return cx.error(expr.span, message);
    }
    if usize::from(line as u16) < next {
        let message = format!("line {line} has to come after line {}", next - 1);
        return cx.error(expr.span, message);
    }
    Ok(line as u16)
}

fn mix(from: [u8; 3], to: [u8; 3], step: usize, steps: usize) -> [u8; 3] {
    let part = |i: usize| {
        let sum = usize::from(from[i]) * (steps - step) + usize::from(to[i]) * step;
        ((sum + steps / 2) / steps) as u8
    };
    [part(0), part(1), part(2)]
}

/// The red, green and blue of a colour. A machine's own colours are too few to
/// mix, so this looks for the `color(..)` it comes from.
fn mixable<'a>(cx: &mut Context<'a>, expr: &'a Expr) -> Checked<[u8; 3]> {
    // Also finds constants defined by themselves, which would have no end.
    cx.eval(expr, Type::Color)?;
    let mut expr = expr;
    loop {
        match &expr.kind {
            ExprKind::Call(name, args) if name.text == "color" => {
                return cx.color_parts(name.span, args);
            }
            ExprKind::Name(name) if let Some(Symbol::Const(id)) = cx.symbol(name) => {
                expr = &cx.constants[id].variable.value;
            }
            _ => {
                let message = "a gradient mixes `color(..)`, or constants that are one";
                return cx.error(expr.span, message);
            }
        }
    }
}

/// `wave(size, period)`: up to `size` pixels to each side, and the same again
/// every `period` lines.
pub fn wave<'a>(cx: &mut Context<'a>, name: &Name, args: &'a [Expr]) -> Checked<i32> {
    let [size, period] = args else {
        let help = "as in `wave(3, 32)`";
        let message = "`wave` takes 2 values: pixels to each side, and lines";
        return cx.error_help(name.span, message, help);
    };
    let size = within(cx, size, 0, MAX_SIZE)?;
    let period = within(cx, period, 2, MAX_PERIOD)? as u16;
    // One period, and enough after it for a screen that begins anywhere in it.
    let lines = 0..usize::from(period) + LINES - 1;
    let lines = lines.map(|line| sway(size, period, line as u16)).collect();
    store(cx, name.span, Kind::Wave(period), lines)
}

fn within<'a>(cx: &mut Context<'a>, expr: &'a Expr, low: i16, high: i16) -> Checked<i16> {
    let value = cx.eval(expr, Type::I16)? as i16;
    if !(low..=high).contains(&value) {
        return cx.error(expr.span, format!("this goes from {low} to {high}"));
    }
    Ok(value)
}

fn sway(size: i16, period: u16, line: u16) -> u16 {
    let turn = f64::from(line % period) / f64::from(period);
    let exact = f64::from(size) * (turn * std::f64::consts::TAU).sin();
    // The last digits of a sine differ between computers. Without them, a half
    // is a half everywhere and a game is the same wherever it is built.
    let steady = (exact * 1e6).round() / 1e6;
    steady.round() as i16 as u16
}

/// `spotlight(bright, all)`: the radii of its bright part and of all of it.
pub fn spotlight<'a>(cx: &mut Context<'a>, name: &Name, args: &'a [Expr]) -> Checked<i32> {
    let [bright, all] = args else {
        let help = "as in `spotlight(40, 52)`";
        let message = "`spotlight` takes 2 values: how far it is bright, and how far one sees";
        return cx.error_help(name.span, message, help);
    };
    let radius = within(cx, all, 1, MAX_RADIUS)?;
    let bright = within(cx, bright, 0, radius)?;
    let lines = [radius, bright].into_iter().flat_map(disc).collect();
    store(cx, name.span, Kind::Spotlight(2 * radius as u16), lines)
}

/// Each line of a circle whose middle is a corner of four pixels: how many pixels of either half
/// have their own middle in it. That is never none.
fn disc(radius: i16) -> impl Iterator<Item = u16> {
    // In halves of a pixel, so that all of it is whole numbers.
    let radius = 2 * i32::from(radius);
    let odd = |n: i32| 2 * n + 1;
    (0..radius).map(move |line| {
        let down = odd(line) - radius;
        let inside = |across: &i32| odd(*across).pow(2) + down.pow(2) <= radius.pow(2);
        (0..radius).take_while(inside).count() as u16
    })
}

fn store(cx: &mut Context<'_>, span: Span, kind: Kind, lines: Vec<u16>) -> Checked<i32> {
    let key = (kind, lines);
    if let Some(at) = cx.raster.made.get(&key) {
        return Ok(*at);
    }
    let lines = &key.1;
    let first = cx.raster.lines.len();
    if first + lines.len() > MAX_LINES {
        let message =
            format!("all gradients, waves and spotlights take more than {MAX_LINES} lines");
        return cx.error(span, message);
    }
    let words = match kind {
        Kind::Gradient => vec![
            first as u16,
            lines.len() as u16,
            lines[0],
            lines[lines.len() - 1],
        ],
        Kind::Wave(period) => vec![first as u16, period],
        Kind::Spotlight(all) => {
            let [first, lines] = [first, lines.len()].map(|n| n as u16);
            vec![first, all, first + all, lines - all]
        }
    };
    cx.raster.lines.extend(lines);
    let table = &mut cx.tables[cx.pools.rasters.index()].data;
    let at = table.len() as i32;
    table.extend(words.into_iter().map(i32::from));
    cx.filled(cx.pools.rasters, span);
    cx.raster.made.insert(key, at);
    Ok(at)
}

impl<'a> Context<'a> {
    /// The parts of `color(red, green, blue)`, which are constants.
    pub fn color_parts(&mut self, span: Span, args: &'a [Expr]) -> Checked<[u8; 3]> {
        let [r, g, b] = args else {
            return self.error(span, "`color` takes 3 values: red, green and blue");
        };
        let mut parts = [0; 3];
        for (part, arg) in parts.iter_mut().zip([r, g, b]) {
            *part = self.eval(arg, Type::U8)? as u8;
        }
        Ok(parts)
    }
}
