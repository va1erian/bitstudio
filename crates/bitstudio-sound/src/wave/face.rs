//! The picture of a recording: its outline, the part that repeats and how far
//! it has been heard. A click plays it from there.

use xui_core::Color;
use xui_core::backend::Event;
use xui_core::geometry::Rect;
use xui_core::message::{Key, MouseButton};

use super::peaks::peaks;
use super::{Clip, WaveMsg};
use crate::view::Frame;

/// The space around the outline, in dips.
pub(super) const EDGE: f32 = 8.0;

#[derive(Default)]
pub(super) struct Plot {
    clip: Option<Clip>,
    /// The sample that is heard, while it plays.
    heard: Option<usize>,
    /// The outline for the width it was last painted at.
    outline: Vec<(i16, i16)>,
}

impl Plot {
    pub fn show(&mut self, clip: Clip) {
        *self = Plot {
            clip: Some(clip),
            ..Plot::default()
        };
    }

    pub fn heard(&mut self, sample: Option<usize>) {
        self.heard = sample;
    }

    /// What an event asks for, in a picture `width` pixels wide with `edge`
    /// pixels left free on each side.
    pub fn handle(&self, event: &Event, width: i32, edge: i32) -> Option<WaveMsg> {
        let clip = self.clip.as_ref()?;
        match *event {
            Event::MouseDown {
                x,
                button: MouseButton::Left,
                ..
            } => {
                let inner = (width - 2 * edge).max(1);
                let part = f64::from((x - edge).clamp(0, inner - 1)) / f64::from(inner);
                Some(WaveMsg::From((part * clip.0.samples.len() as f64) as usize))
            }
            Event::KeyDown {
                key: Key::SPACE | Key::RETURN,
                repeat,
                ..
            } if repeat <= 1 => Some(WaveMsg::Toggle),
            _ => None,
        }
    }

    pub fn paint(&mut self, frame: &mut Frame<'_>) {
        let theme = frame.theme;
        frame.fill(frame.all(), theme.background);
        let Some(clip) = &self.clip else {
            return;
        };
        let edge = frame.px(EDGE);
        let width = (frame.area.width - 2 * edge).max(0);
        let (top, bottom) = (edge, (frame.area.height - edge).max(edge));
        let (middle, half) = ((top + bottom) / 2, (bottom - top) / 2);
        if self.outline.len() != width as usize {
            self.outline = peaks(&clip.0.samples, width as usize);
        }
        let across = |sample: usize| {
            edge + (sample as i64 * i64::from(width) / clip.0.samples.len().max(1) as i64) as i32
        };
        let column = |frame: &mut Frame<'_>, x: i32, color: Color| {
            frame.fill(Rect::new(x, top, x + frame.px(1.5).max(1), bottom), color);
        };
        if let Some(from) = clip.0.repeat {
            let part = Rect::new(across(from), top, edge + width, bottom);
            frame.fill(part, theme.background.lerp(theme.accent, 0.12));
            column(frame, across(from), theme.warning);
        }
        let grid = theme.background.lerp(theme.text, 0.2);
        frame.fill(Rect::new(edge, middle, edge + width, middle + 1), grid);
        let up = |sample: i16| middle - i32::from(sample) * half / 32768;
        for (at, &(low, high)) in self.outline.iter().enumerate() {
            let x = edge + at as i32;
            frame.fill(Rect::new(x, up(high), x + 1, up(low) + 1), theme.accent);
        }
        if let Some(heard) = self.heard {
            column(frame, across(heard), theme.text);
        }
        if frame.focused {
            frame.outline(frame.all(), theme.border_focused);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_sample::Wave;

    fn plot() -> Plot {
        let wave = Wave {
            rate: 8000,
            samples: vec![0; 1000],
            root: None,
            repeat: None,
        };
        let mut plot = Plot::default();
        plot.show(Clip::parse(&wave.to_bytes()).unwrap());
        plot
    }

    #[test]
    fn a_click_plays_from_under_the_pointer() {
        let click = |x| {
            let event = Event::MouseDown {
                x,
                y: 5,
                button: MouseButton::Left,
                modifiers: xui_core::message::Modifiers::NONE,
            };
            plot().handle(&event, 120, 10)
        };
        assert_eq!(click(60), Some(WaveMsg::From(500)));
        assert_eq!(click(0), Some(WaveMsg::From(0)));
        assert_eq!(click(400), Some(WaveMsg::From(990)));
    }

    #[test]
    fn a_picture_of_nothing_asks_for_nothing() {
        let event = Event::KeyDown {
            key: Key::SPACE,
            modifiers: xui_core::message::Modifiers::NONE,
            repeat: 1,
            system: false,
        };
        assert_eq!(Plot::default().handle(&event, 100, 10), None);
        assert_eq!(plot().handle(&event, 100, 10), Some(WaveMsg::Toggle));
    }
}
