//! Drawing the settings over the game, which stands still behind them.
//!
//! All fits on the smallest screen of a console, 256 by 224.

use super::canvas::{Canvas, Color, WHITE};
use super::key_names;
use super::menu::{Menu, Mode, Row};
use super::settings::Settings;
use crate::{Button, Pad};

/// The letters of a line and the lines, without a border.
const COLUMNS: usize = 30;
const LINES: usize = 22;
/// The lines that begin a new part of the page, with a gap above.
const PARTS: [usize; 4] = [1, 3, 16, 20];
const GAP: usize = 4;
/// A letter and a free row of pixels, so that lines do not touch.
const LINE_HEIGHT: usize = 9;
/// Where the values begin, and how far apart the two players are.
const VALUE: usize = 8;
const PLAYER: usize = 11;

const GREY: Color = [150, 150, 160];
const YELLOW: Color = [255, 220, 90];
const CHOSEN: Color = [40, 70, 150];
const LIT: Color = [30, 140, 60];

/// The settings over `game`, a picture of `size`, while the pads `held` are held.
pub(super) fn picture(
    size: (u32, u32),
    game: &[u8],
    menu: &Menu,
    settings: &Settings,
    held: [Pad; 2],
) -> Vec<u8> {
    let mut canvas = Canvas::over(size, game.to_vec());
    canvas.dim(5);
    let margin = |side: u32, used: usize| (side as usize).saturating_sub(used) / 2;
    let mut page = Page {
        canvas,
        left: margin(size.0, COLUMNS * 8),
        top: margin(size.1, height(LINES)),
    };
    page.write(0, 0, "SETTINGS", YELLOW);
    page.write(VALUE, 3, "PLAYER 1", GREY);
    page.write(VALUE + PLAYER, 3, "PLAYER 2", GREY);
    for row in Row::all() {
        page.row(row, menu, settings, held);
    }
    for (line, text) in hint(menu).into_iter().enumerate() {
        page.write(0, LINES - 2 + line, text, GREY);
    }
    page.canvas.into_pixels()
}

struct Page {
    canvas: Canvas,
    left: usize,
    top: usize,
}

impl Page {
    fn write(&mut self, column: usize, line: usize, text: &str, color: Color) {
        let at = (self.left + column * 8, self.top + height(line));
        self.canvas.write(at, text, color);
    }

    fn mark(&mut self, column: usize, line: usize, letters: usize, color: Color) {
        let at = (self.left + column * 8, self.top + height(line));
        self.canvas.fill(
            (at.0.saturating_sub(2), at.1.saturating_sub(1)),
            (letters * 8 + 3, 9),
            color,
        );
    }

    fn row(&mut self, row: Row, menu: &Menu, settings: &Settings, held: [Pad; 2]) {
        let chosen = menu.row == row;
        let line = line(row);
        if let Row::Keys(button) = row {
            self.write(0, line, label(button), WHITE);
            for player in [0, 1] {
                let here = chosen && menu.player == player;
                let key = settings.keys.key(player, button);
                let name = key.and_then(key_names::name).unwrap_or("-");
                let shown = if here && menu.mode == Mode::Bind {
                    "press..."
                } else {
                    name
                };
                let column = VALUE + player * PLAYER;
                if held[player].held(button) {
                    self.mark(column, line, PLAYER - 1, LIT);
                } else if here {
                    self.mark(column, line, PLAYER - 1, CHOSEN);
                }
                self.write(column, line, shown, if here { YELLOW } else { WHITE });
            }
            return;
        }
        if chosen {
            self.mark(0, line, COLUMNS, CHOSEN);
        }
        let (text, on) = match row {
            Row::Crt => ("Old television (CRT)", Some(settings.look.crt)),
            Row::Whole => ("Whole-number scaling", Some(settings.look.whole)),
            Row::Test => ("Test keys and controllers", None),
            Row::Defaults => ("Reset keys to the defaults", None),
            Row::Reset => ("Reset the game (F5)", None),
            Row::Close | Row::Keys(_) => ("Back to the game", None),
        };
        let color = if chosen { YELLOW } else { WHITE };
        self.write(0, line, text, color);
        if let Some(on) = on {
            self.write(COLUMNS - 4, line, if on { "on" } else { "off" }, color);
        }
    }
}

/// How many pixels from the top of the page `line` begins.
fn height(line: usize) -> usize {
    let gaps = PARTS.iter().filter(|first| **first <= line).count();
    line * LINE_HEIGHT + gaps * GAP
}

/// The line of the page that `row` is on.
fn line(row: Row) -> usize {
    match row {
        Row::Crt => 1,
        Row::Whole => 2,
        Row::Keys(button) => 4 + (button as u16).trailing_zeros() as usize,
        Row::Test => 16,
        Row::Defaults => 17,
        Row::Reset => 18,
        Row::Close => 19,
    }
}

fn label(button: Button) -> &'static str {
    match button {
        Button::Up => "Up",
        Button::Down => "Down",
        Button::Left => "Left",
        Button::Right => "Right",
        Button::A => "A",
        Button::B => "B",
        Button::C => "C",
        Button::Start => "Start",
        Button::Y => "Y",
        Button::L => "L",
        Button::R => "R",
        Button::Select => "Select",
    }
}

/// What to do now, in two lines.
fn hint(menu: &Menu) -> [&'static str; 2] {
    match menu.mode {
        Mode::Bind => ["Press the new key.", "Escape: leave it as it was"],
        Mode::Test => ["What you press lights up.", "Escape: end the test"],
        Mode::Choose if menu.unsaved => ["These could not be saved:", "they last until you quit."],
        Mode::Choose => ["Arrows: choose  Enter: change", "Escape: back to the game"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALLEST: (u32, u32) = (256, 224);

    fn shown(menu: &Menu, held: [Pad; 2]) -> Vec<u8> {
        let game = [200, 100, 50, 255].repeat(256 * 224);
        picture(SMALLEST, &game, menu, &Settings::default(), held)
    }

    fn count(picture: &[u8], [r, g, b]: Color) -> usize {
        picture.chunks(4).filter(|p| *p == [r, g, b, 255]).count()
    }

    #[test]
    fn a_held_button_lights_up_for_its_player() {
        let menu = Menu::default();
        let up = Pad(Button::Up as u32);
        let none = shown(&menu, [Pad::default(); 2]);
        assert_eq!(count(&none, LIT), 0);
        let one = shown(&menu, [up, Pad::default()]);
        let two = shown(&menu, [Pad::default(), up]);
        assert!(count(&one, LIT) > 0 && count(&two, LIT) > 0);
        assert_ne!(one, two);
    }

    #[test]
    fn all_of_it_fits_on_the_smallest_screen() {
        assert!(COLUMNS * 8 < SMALLEST.0 as usize && height(LINES) < SMALLEST.1 as usize);
        const { assert!(VALUE + 2 * PLAYER <= COLUMNS) };
        for mode in [Mode::Choose, Mode::Bind, Mode::Test] {
            for unsaved in [false, true] {
                let menu = Menu {
                    mode,
                    unsaved,
                    ..Menu::default()
                };
                assert!(hint(&menu).iter().all(|text| text.len() <= COLUMNS));
            }
        }
    }

    #[test]
    fn tiny_pictures_are_safe() {
        for size in [(0, 0), (1, 1), (24, 17)] {
            let game = vec![9; (size.0 * size.1 * 4) as usize];
            let shown = picture(
                size,
                &game,
                &Menu::default(),
                &Settings::default(),
                [Pad::default(); 2],
            );
            assert_eq!(shown.len(), game.len());
        }
    }
}
