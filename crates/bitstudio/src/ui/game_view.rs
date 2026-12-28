//! The picture of the running game, and the keyboard as its pads.

use super::msg::Msg;
use crate::game::Frame;
use rivet_machine::keys::Key;
use std::cell::RefCell;
use std::rc::Rc;
use xui::backend::Result;
use xui::backend::{Event, ImageSampling, NodeKind, NodeSpec, TextStyle, WidgetId};
use xui::geometry::{Rect, Size};
use xui::image::Image;
use xui::layout::Constraints;
use xui::message::Key as Code;
use xui::units::Dip;
use xui::widget::{Control, Placeable};
use xui::{Color, Ui};

/// How many pictures a warning stays, so that one can read it.
const WARNED: u32 = 60;

/// The letters and digits that drive pads, by their virtual key codes.
fn pad_key(code: Code) -> Option<Key> {
    Some(match code {
        Code::UP => Key::Up,
        Code::DOWN => Key::Down,
        Code::LEFT => Key::Left,
        Code::RIGHT => Key::Right,
        Code::RETURN => Key::Enter,
        Code::Z => Key::Z,
        Code::X => Key::X,
        Code::C => Key::C,
        Code::W => Key::W,
        Code::S => Key::S,
        Code::A => Key::A,
        Code::D => Key::D,
        other => match other.code() {
            0x31 => Key::Digit1,
            0x32 => Key::Digit2,
            0x33 => Key::Digit3,
            0x34 => Key::Digit4,
            0x35 => Key::Digit5,
            0x36 => Key::Digit6,
            0x37 => Key::Digit7,
            0x08 => Key::Backspace,
            0x45 => Key::E,
            0x51 => Key::Q,
            0x56 => Key::V,
            _ => return None,
        },
    })
}

/// Where a picture of `width` by `height` goes in `area`: enlarged by the
/// largest whole factor that fits and centred. An area smaller than the
/// picture shrinks it to fit instead.
pub fn place(area: Rect, width: u32, height: u32) -> Rect {
    let (w, h) = (width.max(1) as i32, height.max(1) as i32);
    let (space_w, space_h) = (area.right - area.left, area.bottom - area.top);
    let factor = (space_w / w).min(space_h / h);
    let (out_w, out_h) = if factor >= 1 {
        (w * factor, h * factor)
    } else if space_w * h <= space_h * w {
        (space_w, space_w * h / w)
    } else {
        (space_h * w / h, space_h)
    };
    let left = area.left + (space_w - out_w) / 2;
    let top = area.top + (space_h - out_h) / 2;
    Rect::new(left, top, left + out_w, top + out_h)
}

#[derive(Default)]
struct Shown {
    picture: Option<Image>,
    focused: bool,
    /// For how many more pictures it says that something was left out of one.
    warned: u32,
}

impl Shown {
    /// The line under the picture, if there is something to say.
    fn line(&self) -> Option<&'static str> {
        if self.warned > 0 {
            return Some("The list of faces was full: some were left out");
        }
        (!self.focused).then_some("Click the game to play: arrows, Z X C, Enter")
    }
}

/// The game's screen.
pub struct GameView {
    control: Control<Msg>,
    shown: Rc<RefCell<Shown>>,
}

impl GameView {
    /// An empty screen.
    pub fn new(ui: &Ui<Msg>) -> Result<GameView> {
        let spec = NodeSpec::new(NodeKind::Custom, Rect::default())
            .tab_stop()
            .contained();
        let control = Control::new(ui, &spec)?;
        let shown = Rc::new(RefCell::new(Shown::default()));
        let painted = shown.clone();
        let theme = ui.theme_handle();
        control.set_painter(Rc::new(move |canvas| {
            let theme = theme.get();
            let shown = painted.borrow();
            let bounds = canvas.bounds();
            canvas.fill_rect(bounds, Color::rgb(0, 0, 0));
            let grey = Color::rgb(170, 170, 170);
            let text = |top: i32, bottom: i32| Rect::new(bounds.left, top, bounds.right, bottom);
            let style = TextStyle::new(grey, Dip(12.0)).centered().middle();
            let line = Dip(20.0).to_px(canvas.dpi()).value();
            match &shown.picture {
                Some(picture) => {
                    let (width, height) = picture.size();
                    let mut area = bounds;
                    if let Some(said) = shown.line() {
                        area.bottom -= line;
                        canvas.draw_text(said, text(area.bottom, bounds.bottom), &style);
                    }
                    let target = place(area, width, height);
                    canvas.draw_image_sampled(picture, target, ImageSampling::Nearest);
                }
                None => {
                    let middle = (bounds.top + bounds.bottom) / 2;
                    canvas.draw_text("No game is running", text(middle - line, middle), &style);
                    canvas.draw_text("Press F5 to run it", text(middle, middle + line), &style);
                }
            }
            if shown.focused {
                canvas.stroke_rect(bounds, theme.accent, 2.0);
            }
        }));
        let state = shown.clone();
        let painter_ui = ui.clone();
        let id = control.id();
        control.on_events(move |event| match *event {
            Event::MouseDown { .. } => Some(Msg::FocusGame),
            Event::SetFocus => {
                state.borrow_mut().focused = true;
                painter_ui.invalidate(id);
                None
            }
            Event::KillFocus => {
                state.borrow_mut().focused = false;
                painter_ui.invalidate(id);
                Some(Msg::PadsReleased)
            }
            Event::KeyDown { key, modifiers, .. } if !modifiers.ctrl && !modifiers.alt => {
                pad_key(key).map(|k| Msg::PadKey(k, true))
            }
            Event::KeyUp { key, .. } => pad_key(key).map(|k| Msg::PadKey(k, false)),
            _ => None,
        });
        Ok(GameView { control, shown })
    }

    /// Shows a frame of the game.
    pub fn show(&self, frame: Frame) {
        let image = Image::from_rgba(frame.width, frame.height, frame.rgba);
        let mut shown = self.shown.borrow_mut();
        shown.picture = image.ok();
        shown.warned = if frame.left_out {
            WARNED
        } else {
            shown.warned.saturating_sub(1)
        };
        drop(shown);
        self.control.invalidate();
    }

    /// Goes back to the empty screen.
    pub fn clear(&self) {
        let mut shown = self.shown.borrow_mut();
        (shown.picture, shown.warned) = (None, 0);
        drop(shown);
        self.control.invalidate();
    }

    /// The node that holds the keyboard when the game is played.
    pub fn view_id(&self) -> WidgetId {
        self.control.id()
    }

    /// Takes the keyboard.
    pub fn focus(&self) {
        self.control.focus();
    }
}

impl Placeable<Msg> for GameView {
    fn id(&self) -> WidgetId {
        self.control.id()
    }

    fn measure(&self, _ui: &Ui<Msg>, _constraints: Constraints) -> Size {
        Size::new(0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_are_enlarged_by_whole_factors_and_centred() {
        let area = Rect::new(10, 0, 690, 500);
        assert_eq!(place(area, 320, 224), Rect::new(30, 26, 670, 474));
        let small = place(Rect::new(0, 0, 160, 500), 320, 224);
        assert_eq!(small, Rect::new(0, 194, 160, 306));
    }

    #[test]
    fn a_warning_stands_in_the_place_of_the_hint() {
        let mut shown = Shown::default();
        assert!(shown.line().is_some_and(|line| line.starts_with("Click")));
        shown.focused = true;
        assert_eq!(shown.line(), None);
        shown.warned = 1;
        assert!(shown.line().is_some_and(|line| line.contains("left out")));
    }
}
