//! The picture of the running game, and the keyboard as its pads.

use super::msg::Msg;
use crate::game::Frame;
use rivet_machine::Lacks;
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
    /// For how many more pictures it says each of [`WARNINGS`].
    warned: [u32; WARNINGS.len()],
}

/// What it says of a picture that lacks something, in the order of [`lacking`].
const WARNINGS: [&str; 3] = [
    "The list of faces was full: some were left out",
    "More than four lamps: the others were left out",
    "A figure lacks what it is to play: it does its first movement",
];

/// Which of the [`WARNINGS`] are due.
fn lacking(lacks: &Lacks) -> [bool; WARNINGS.len()] {
    [lacks.faces, lacks.lamps, lacks.movement]
}

impl Shown {
    /// The lines under the picture: what is wrong with it, or else how to play.
    fn lines(&self) -> Vec<&'static str> {
        let warned = WARNINGS.iter().zip(self.warned);
        let warned = warned.filter(|(_, left)| *left > 0);
        let mut lines: Vec<_> = warned.map(|(said, _)| *said).collect();
        if lines.is_empty() && !self.focused {
            lines.push("Click the game to play: arrows, Z X C, Enter");
        }
        lines
    }

    /// Takes note of what another picture lacks.
    fn note(&mut self, lacks: &Lacks) {
        for (is_lacking, left) in lacking(lacks).into_iter().zip(&mut self.warned) {
            *left = if is_lacking {
                WARNED
            } else {
                left.saturating_sub(1)
            };
        }
    }
}

/// Where the picture goes in `bounds`, above so many lines of a height. In a page it always
/// leaves room for one: a picture that stands there would not move otherwise.
fn picture_area(bounds: Rect, line: i32, lines: usize) -> Rect {
    let least = usize::from(cfg!(target_arch = "wasm32"));
    let mut area = bounds;
    area.bottom -= line * lines.max(least) as i32;
    area
}

/// How high a line under the picture is.
const LINE: Dip = Dip(20.0);

/// The game's screen.
pub struct GameView {
    control: Control<Msg>,
    shown: Rc<RefCell<Shown>>,
    #[cfg(target_arch = "wasm32")]
    ui: Ui<Msg>,
    /// Lies over the control in a page and shows the pictures there; the control still
    /// paints what is around them. It is found with the first picture.
    #[cfg(target_arch = "wasm32")]
    canvas: std::cell::OnceCell<bitstudio_page::Canvas>,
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
            let line = LINE.to_px(canvas.dpi()).value();
            match &shown.picture {
                Some(picture) => {
                    let (width, height) = picture.size();
                    let lines = shown.lines();
                    let area = picture_area(bounds, line, lines.len());
                    let mut top = area.bottom;
                    for said in lines {
                        canvas.draw_text(said, text(top, top + line), &style);
                        top += line;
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
        #[cfg(target_arch = "wasm32")]
        ui.set_native_surface(control.id(), true);
        Ok(GameView {
            control,
            shown,
            #[cfg(target_arch = "wasm32")]
            ui: ui.clone(),
            #[cfg(target_arch = "wasm32")]
            canvas: std::cell::OnceCell::new(),
        })
    }

    /// Shows a frame of the game.
    pub fn show(&self, frame: Frame) {
        let image = Image::from_rgba(frame.width, frame.height, frame.rgba);
        let mut shown = self.shown.borrow_mut();
        #[cfg(target_arch = "wasm32")]
        let before = (shown.lines(), shown.picture.as_ref().map(Image::size));
        shown.picture = image.ok();
        shown.note(&frame.lacks);
        #[cfg(target_arch = "wasm32")]
        {
            let now = (shown.lines(), shown.picture.as_ref().map(Image::size));
            if self.on_canvas(&shown) && now == before {
                return;
            }
        }
        drop(shown);
        self.control.invalidate();
    }

    /// Shows the picture on the canvas over the control. Whether that worked: it is not
    /// to be seen while a menu lies over it.
    #[cfg(target_arch = "wasm32")]
    fn on_canvas(&self, shown: &Shown) -> bool {
        use raw_window_handle::RawWindowHandle;
        if self.canvas.get().is_none() {
            let surface = self.ui.native_surface(self.control.id());
            let handle = surface
                .as_ref()
                .and_then(|surface| surface.window_handle().ok());
            if let Some(RawWindowHandle::Web(handle)) = handle.map(|handle| handle.as_raw())
                && let Some(canvas) = bitstudio_page::Canvas::find(handle.id)
            {
                let _ = self.canvas.set(canvas);
            }
        }
        let canvas = self.canvas.get().filter(|canvas| canvas.visible());
        let (Some(canvas), Some(picture)) = (canvas, &shown.picture) else {
            return false;
        };
        let (width, height) = canvas.size();
        let bounds = Rect::new(0, 0, width as i32, height as i32);
        let line = LINE.to_px(self.ui.dpi()).value();
        let area = picture_area(bounds, line, shown.lines().len());
        let size = picture.size();
        let to = place(area, size.0, size.1);
        let [x, y] = [to.left, to.top].map(f64::from);
        let [wide, high] = [to.right - to.left, to.bottom - to.top].map(f64::from);
        canvas
            .show(picture.pixels(), size, [x, y, wide, high])
            .is_ok()
    }

    /// Goes back to the empty screen.
    pub fn clear(&self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(canvas) = self.canvas.get() {
            canvas.clear();
        }
        let mut shown = self.shown.borrow_mut();
        (shown.picture, shown.warned) = (None, Default::default());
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
        assert!(shown.lines()[0].starts_with("Click"));
        for (lacks, said) in [
            (
                Lacks {
                    faces: true,
                    ..Lacks::default()
                },
                "list of faces was full",
            ),
            (
                Lacks {
                    lamps: true,
                    ..Lacks::default()
                },
                "More than four lamps",
            ),
            (
                Lacks {
                    movement: true,
                    ..Lacks::default()
                },
                "lacks what it is to play",
            ),
        ] {
            shown.note(&lacks);
            let lines = shown.lines();
            assert!(lines.len() == 1 && lines[0].contains(said), "{lines:?}");
            // Long enough to be read, and not for ever.
            for left in (0..WARNED).rev() {
                assert_eq!(shown.lines(), lines, "{left} pictures before its end");
                shown.note(&Lacks::default());
            }
            assert!(shown.lines()[0].starts_with("Click"));
        }
        shown.focused = true;
        assert_eq!(shown.lines(), [""; 0]);
    }

    #[test]
    fn each_warning_has_a_line_of_its_own() {
        let mut shown = Shown::default();
        shown.note(&Lacks {
            faces: true,
            lamps: true,
            movement: true,
        });
        assert_eq!(shown.lines().len(), 3);
        let bounds = Rect::new(0, 0, 640, 540);
        assert_eq!(picture_area(bounds, 20, 3), Rect::new(0, 0, 640, 480));
    }
}
