//! What the machines make of it: the sound of the one that is heard, how loud
//! each is, and how much of their memory the project's instruments take.

use rivet_compiler::{MAX_INSTRUMENTS, Usage};
use rivet_mir::instruments::MAX_RECORDINGS;
use rivet_project::{Kind, Target};
use xui_core::Color;
use xui_core::backend::{Event, TextAlign};
use xui_core::geometry::Rect;

use super::surface::{Area, Face, Frame, Reply};
use crate::preview::{Levels, News};

/// The height of the whole, of the scope and of a line below it, in dips.
pub(super) const HEIGHT: f32 = 136.0;
const SCOPE: f32 = 46.0;
const LINE: f32 = 17.0;
/// The width of the names and of the numbers.
const NAME: f32 = 88.0;
const NUMBER: f32 = 54.0;

/// The levels at the ends of a bar, in decibels below the loudest sample.
const QUIET: f32 = -54.0;
const LOUD: f32 = -9.0;
/// The peak that fills the scope at least.
const QUIETEST: f32 = 0.02;
/// The difference between machines that the built-in instruments stay below
/// (`rivet-project/tests/instruments.rs`).
const APART: f32 = 6.0;

#[derive(Default)]
pub(super) struct Meters {
    /// What the machine that is heard played in the last frame.
    wave: Vec<f32>,
    /// How loud each machine of the project's kind is now; empty while nothing plays.
    levels: Vec<f32>,
    /// How loud a note of the instrument is on each.
    balance: Option<Levels>,
    /// The machine that is heard. The others are those of the same kind of project.
    heard: Option<Target>,
    usage: Usage,
}

impl Meters {
    pub fn news(&mut self, news: &News) {
        self.wave.clone_from(&news.wave);
        self.levels.clone_from(&news.levels);
        if news.balance.is_some() {
            self.balance.clone_from(&news.balance);
        }
    }

    /// Nothing plays. The balance stays, as long as the same is chosen.
    pub fn rest(&mut self) {
        self.wave.clear();
        self.levels.clear();
    }

    /// Something else was chosen.
    pub fn forget(&mut self) {
        self.rest();
        self.balance = None;
    }

    pub fn hear(&mut self, target: Target) {
        self.heard = Some(target);
    }

    pub fn count(&mut self, usage: Usage) {
        self.usage = usage;
    }

    /// The machines that are shown.
    fn targets(&self) -> &'static [Target] {
        self.heard.map_or(&[], |target| target.kind().targets())
    }

    /// How loud a machine is: a note of the instrument if that is known, and else now.
    fn level(&self, at: usize) -> Option<f32> {
        match &self.balance {
            Some(balance) => balance.get(at).copied().flatten(),
            None => self.levels.get(at).copied(),
        }
    }

    /// How much louder a machine is than the one that is heard, in decibels.
    fn difference(&self, at: usize) -> Option<f32> {
        let heard = (self.targets().iter()).position(|target| Some(*target) == self.heard)?;
        let balance = self.balance.as_ref()?;
        Some(decibels((*balance.get(at)?)?) - decibels((*balance.get(heard)?)?))
    }
}

/// The level of a root mean square.
fn decibels(level: f32) -> f32 {
    20.0 * level.max(1e-6).log10()
}

/// Where to begin drawing `wave`, so that a steady tone stands still: where it
/// rises through its middle.
fn trigger(wave: &[f32]) -> usize {
    let rises = |pair: &[f32]| pair[0] < 0.0 && pair[1] >= 0.0;
    let half = &wave[..wave.len() / 2];
    half.windows(2).position(rises).map_or(0, |at| at + 1)
}

/// A name, a bar that is filled for a part of its length, and a number.
struct Line<'a> {
    name: &'a str,
    part: f32,
    number: String,
    strong: bool,
    ink: Color,
}

fn line(frame: &mut Frame<'_>, top: i32, line: &Line<'_>) {
    let theme = frame.theme;
    let area = frame.area;
    let bottom = top + frame.px(LINE);
    let left = frame.px(6.0);
    let bar = Rect::new(
        left + frame.px(NAME),
        top + frame.px(6.0),
        area.width - frame.px(NUMBER),
        bottom - frame.px(6.0),
    );
    let name = Rect::new(left, top, bar.left, bottom);
    let ink = if line.strong {
        theme.text
    } else {
        theme.text_secondary
    };
    frame.text(line.name, name, &frame.small(ink));
    frame.fill(bar, theme.surface.lerp(theme.text, 0.12));
    let filled = (bar.width() as f32 * line.part.clamp(0.0, 1.0)) as i32;
    let fill = Rect::new(bar.left, bar.top, bar.left + filled, bar.bottom);
    frame.fill(fill, line.ink);
    let mut style = frame.small(theme.text_secondary);
    style.align = TextAlign::End;
    let number = Rect::new(bar.right, top, area.width - frame.px(4.0), bottom);
    frame.text(&line.number, number, &style);
}

impl Meters {
    fn scope(&self, frame: &mut Frame<'_>) {
        let theme = frame.theme;
        let edge = frame.px(4.0);
        let place = Rect::new(edge, edge, frame.area.width - edge, frame.px(SCOPE));
        frame.fill(place, theme.surface);
        let (middle, half) = ((place.top + place.bottom) / 2, place.height() / 2 - 1);
        let grid = theme.surface.lerp(theme.text, 0.15);
        frame.fill(Rect::new(place.left, middle, place.right, middle + 1), grid);
        // The machines leave their own constant part in the sound.
        let mean = self.wave.iter().sum::<f32>() / self.wave.len().max(1) as f32;
        let wave: Vec<f32> = self.wave.iter().map(|sample| sample - mean).collect();
        let from = trigger(&wave);
        // As much as there is always, wherever the trigger is.
        let count = wave.len() / 2;
        if count < 2 {
            return;
        }
        // Drawn as large as fits; the levels below tell how loud it is. What is
        // next to nothing stays small.
        let peak = wave.iter().fold(QUIETEST, |peak: f32, s| peak.max(s.abs()));
        let at = |i: usize| {
            let x = place.left + (place.width() * i as i32) / count as i32;
            let up = wave[from + i] / peak;
            (x, middle - (up * half as f32) as i32)
        };
        for i in 1..count {
            frame.line(at(i - 1), at(i), theme.accent);
        }
    }
}

impl Face for Meters {
    const KEYS: bool = false;

    fn paint(&mut self, frame: &mut Frame<'_>) {
        let theme = frame.theme;
        self.scope(frame);
        let mut top = frame.px(SCOPE + 3.0);
        for (at, target) in self.targets().iter().enumerate() {
            let level = self.level(at).map_or(QUIET, decibels);
            let difference = self.difference(at);
            let far = difference.is_some_and(|d| d.abs() > APART);
            line(
                frame,
                top,
                &Line {
                    name: target.title(),
                    part: (level - QUIET) / (LOUD - QUIET),
                    number: difference.map_or(String::new(), |d| format!("{d:+.1} dB")),
                    strong: Some(*target) == self.heard,
                    ink: if far { theme.warning } else { theme.accent },
                },
            );
            top += frame.px(LINE);
        }
        top += frame.px(3.0);
        let counts = [
            ("Recordings", self.usage.recordings, MAX_RECORDINGS),
            ("Instruments", self.usage.instruments, MAX_INSTRUMENTS),
        ];
        // Only a Super Nintendo has a number of recordings that is the most.
        let flat = self.heard.is_none_or(|heard| heard.kind() == Kind::Flat);
        for (name, count, most) in counts.into_iter().skip(usize::from(!flat)) {
            let full = count > most;
            line(
                frame,
                top,
                &Line {
                    name,
                    part: count as f32 / most as f32,
                    number: format!("{count} / {most}"),
                    strong: full,
                    ink: if full {
                        theme.danger
                    } else {
                        theme.text_secondary
                    },
                },
            );
            top += frame.px(LINE);
        }
    }

    fn handle(&mut self, _: &Event, _: Area) -> Reply {
        Reply::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_stands_still_wherever_the_frame_begins() {
        let tone = |shift: usize| -> Vec<f32> {
            let sample = |i: usize| ((i + shift) as f32 * 0.1 + 0.05).sin();
            (0..800).map(sample).collect()
        };
        for shift in 0..60 {
            let wave = tone(shift);
            let first = wave[trigger(&wave)];
            assert!((0.0..0.11).contains(&first), "{shift}: {first}");
        }
        assert_eq!(trigger(&[]), 0);
        assert_eq!(trigger(&[0.5; 10]), 0);
    }

    #[test]
    fn the_balance_is_told_against_the_machine_that_is_heard() {
        let mut meters = Meters::default();
        meters.news(&News {
            balance: Some(vec![Some(0.1), Some(0.2), None]),
            ..News::default()
        });
        meters.hear(Target::FLAT[1]);
        assert!((meters.difference(0).unwrap() + 6.02).abs() < 0.01);
        assert_eq!(meters.difference(1), Some(0.0));
        assert_eq!(meters.difference(2), None);
        // It outlives the note, but not the instrument.
        meters.news(&News::default());
        meters.rest();
        assert!(meters.difference(0).is_some());
        meters.forget();
        assert_eq!(meters.difference(0), None);
    }
}
