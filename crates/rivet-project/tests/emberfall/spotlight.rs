//! The dark where a spotlight makes it (`veil.snes.pc.rv`), against the same places by day.

use rivet_machine::{Button, Machine, Pad};
use rivet_project::Target;

use super::opens_with;

const HEIGHT: i32 = 224;
/// The largest circle, and how much of it is bright.
const RADIUS: i32 = 72;
const BRIGHT: i32 = 60;

const PLACES: &str = "
    fn stand(area: Area, x: i16, y: i16) {
        set(Flag::HearthSeen); set(Flag::TowerSeen); set(Flag::MirrorLit);
        glow = 5;
        // The lantern's way, in the Long Night.
        if area != Area::Hearthrow && area != Area::Tower {
            set(Flag::FiresOut); set(Flag::PageTorn);
            lantern = LANTERN_FULL;
        }
        enter_area(area, x, y, Dir::Down);
        for (e: Entity, Prowler) { e.despawn(); }
        for (e: Entity, Wander) { e.despawn(); }
    }";

/// A place, the pixel of the area that the light is at, and what the widest map has beside it.
struct Place {
    area: &'static str,
    /// The cell of the leader, and how many cells of the map there are.
    cell: [i32; 2],
    size: [i32; 2],
}

/// In the middle of the screen, at its edges, beside floors that have light, and with the lantern.
const EVERYWHERE: [Place; 8] = [
    hearthrow(26, 35),
    hearthrow(3, 35),
    hearthrow(45, 35),
    hearthrow(20, 3),
    tower(9, 44),
    tower(8, 45),
    // Beside water that is drawn over people, and at the lower edge.
    Place {
        area: "TollBridge",
        cell: [18, 11],
        size: [36, 26],
    },
    Place {
        area: "GateRoad",
        cell: [24, 25],
        size: [40, 32],
    },
];

const fn hearthrow(x: i32, y: i32) -> Place {
    Place {
        area: "Hearthrow",
        cell: [x, y],
        size: [48, 44],
    }
}

const fn tower(x: i32, y: i32) -> Place {
    Place {
        area: "Tower",
        cell: [x, y],
        size: [20, 96],
    }
}

type Rect = [i32; 4];
/// Windows by their tiles, counted from the left column that all machines show.
const BOX: Rect = [0, 19, 32, 8];
const YES_NO: Rect = [24, 13, 8, 6];
const LIST: Rect = [0, 0, 20, 14];
const PURSE: Rect = [20, 0, 12, 3];
const SMALL: Rect = [9, 10, 14, 6];

/// A picture with the colours of its pixels.
struct Picture {
    width: i32,
    pixels: Vec<[u8; 3]>,
}

impl Picture {
    fn of(machine: &dyn Machine) -> Picture {
        let pixels = machine.picture().as_chunks::<4>().0.iter();
        Picture {
            width: machine.size().0 as i32,
            pixels: pixels.map(|p| [p[0], p[1], p[2]]).collect(),
        }
    }

    fn at(&self, x: i32, y: i32) -> [u8; 3] {
        self.pixels[(y * self.width + x) as usize]
    }

    fn places(&self) -> impl Iterator<Item = (i32, i32)> + use<> {
        let width = self.width;
        (0..HEIGHT).flat_map(move |y| (0..width).map(move |x| (x, y)))
    }

    /// The left pixel of the 32 columns that all machines show.
    fn left(&self) -> i32 {
        (self.width - 256) / 2
    }

    fn is_in(&self, [left, top, wide, high]: Rect, x: i32, y: i32) -> bool {
        let left = self.left() + left * 8;
        (left..left + wide * 8).contains(&x) && (top * 8..(top + high) * 8).contains(&y)
    }
}

impl Place {
    /// The corner of the screen in the area.
    fn camera(&self, width: i32) -> [i32; 2] {
        [0, 1].map(|axis| {
            let screen = [width, HEIGHT][axis];
            let most = self.size[axis] * 16 - screen;
            let wanted = self.cell[axis] * 16 - screen / 2 + 8;
            if most < 0 {
                most / 2
            } else {
                wanted.clamp(0, most)
            }
        })
    }

    /// How far a pixel is from the light, in halves of a pixel and squared.
    fn distance(&self, width: i32, x: i32, y: i32) -> i32 {
        let camera = self.camera(width);
        let [x, y] = [0, 1].map(|axis| {
            let light = self.cell[axis] * 16 + 8 - camera[axis];
            2 * ([x, y][axis] - light) + 1
        });
        x * x + y * y
    }

    fn is_within(&self, radius: i32, width: i32, x: i32, y: i32) -> bool {
        self.distance(width, x, y) <= 4 * radius * radius
    }

    /// Whether the mirror lights this line: that of the fourth floor.
    fn is_lit(&self, width: i32, y: i32) -> bool {
        self.area == "Tower" && (y + self.camera(width)[1]) / 256 == 3
    }
}

/// The windows that are open at the same time.
const WINDOWS: [&[Rect]; 3] = [&[BOX, YES_NO], &[LIST, PURSE], &[SMALL]];

/// Goes on when A is pressed again.
const NEXT: &str = "wait(1); while !pad.pressed.a { wait(1); }";

/// All that a place shows, one after the other: the dark, all windows in it, each with the dark
/// after it, the day, and the windows by day.
fn scenes(place: &Place) -> String {
    let each = |[x, y, w, h]: Rect, what: &str| format!("{what}(LEFT + {x}, {y}, {w}, {h});");
    let all = |windows: &[Rect], what: &str| -> String {
        windows.iter().map(|&window| each(window, what)).collect()
    };
    let in_the_dark = WINDOWS.map(|windows| {
        let [opens, closes] = ["window", "close"].map(|what| all(windows, what));
        format!("{opens} {NEXT} {closes} {NEXT}")
    });
    // In the dark all corners of a window are closed.
    let by_day = WINDOWS.map(|windows| {
        let [opens, closes] = ["window", "close"].map(|what| all(windows, what));
        format!("camping = true; {opens} camping = false; {NEXT} {closes}")
    });
    let [x, y] = place.cell;
    format!(
        "stand(Area::{}, {x}, {y}); lights_on(); {NEXT} {}
        dark_here.on = false; draw_area(); {NEXT} {} screen.fade(0); wait(4);",
        place.area,
        in_the_dark.concat(),
        by_day.concat(),
    )
}

/// The next scene as it stays, after a look at every picture on the way there.
fn next(machine: &mut dyn Machine, frames: usize, look: impl Fn(&Picture)) -> Picture {
    let mut button = Pad(0);
    button.set(Button::A, true);
    for frame in 0..frames {
        let pad = if frame < 2 { button } else { Pad(0) };
        machine.step([pad, Pad(0)]).expect("it runs");
        look(&Picture::of(machine));
    }
    Picture::of(machine)
}

/// No light is where the dark has none, but for windows.
fn is_dark(place: &Place, picture: &Picture, windows: &[Rect]) {
    let is_dark = |&(x, y): &(i32, i32)| {
        !windows.iter().any(|window| picture.is_in(*window, x, y))
            && !place.is_lit(picture.width, y)
            && !place.is_within(RADIUS, picture.width, x, y)
    };
    let flash = picture.places().filter(is_dark);
    let flash = flash.map(|(x, y)| (x, y, picture.at(x, y)));
    let flash = flash.into_iter().find(|(_, _, color)| *color != [0; 3]);
    assert_eq!(flash, None, "{} {:?}, {windows:?}", place.area, place.cell);
}

/// Whether one is the other, or half as bright.
fn is_shade(found: [u8; 3], day: [u8; 3], halves: bool) -> bool {
    let wanted = day.map(|part| if halves { part / 2 } else { part });
    (0..3).all(|part| found[part].abs_diff(wanted[part]) < 9)
}

/// The light is as by day, with its rim half as bright.
fn is_day_cut_out(place: &Place, dark: &Picture, day: &Picture) {
    let mut rims = 0;
    for (x, y) in dark.places() {
        let bright = place.is_lit(dark.width, y) || place.is_within(BRIGHT, dark.width, x, y);
        let seen = bright || place.is_within(RADIUS, dark.width, x, y);
        let wanted = if seen { day.at(x, y) } else { [0; 3] };
        rims += i32::from(seen && !bright);
        let found = dark.at(x, y);
        assert!(
            is_shade(found, wanted, seen && !bright),
            "{} {:?}: {found:?}, not {wanted:?} at {x}, {y}",
            place.area,
            place.cell
        );
    }
    assert!(rims > 1000, "{rims}");
}

/// Every window looks as by day, but for its shadow, which lets through what is behind.
fn are_whole(place: &Place, dark: &Picture, day: &Picture, windows: &[Rect]) {
    let inner = |[left, top, wide, high]: Rect| [left, top, wide - 1, high - 1];
    for (x, y) in dark.places() {
        if windows
            .iter()
            .any(|window| dark.is_in(inner(*window), x, y))
        {
            let at = (x, y, dark.at(x, y));
            let wanted = (x, y, day.at(x, y));
            assert_eq!(at, wanted, "{} {:?}", place.area, place.cell);
        }
    }
}

fn tour(target: Target) {
    let opening: String = EVERYWHERE.iter().map(scenes).collect();
    let mut machine = opens_with(target, &format!("{opening} wait(30000);"), PLACES);
    for (number, place) in EVERYWHERE.iter().enumerate() {
        if number == 0 {
            // Nothing waits for a button yet. A Super Nintendo gets its sounds first.
            for _ in 0..180 {
                machine.step([Pad(0); 2]).expect("it runs");
            }
        }
        let dark = if number == 0 {
            Picture::of(machine.as_ref())
        } else {
            next(machine.as_mut(), 200, |_| {})
        };
        is_dark(place, &dark, &[]);
        let with_windows = WINDOWS.map(|windows| {
            let look = |picture: &Picture| is_dark(place, picture, windows);
            let open = next(machine.as_mut(), 30, look);
            assert!(open.pixels != dark.pixels, "no window opens");
            let closed = next(machine.as_mut(), 30, look);
            assert!(
                closed.pixels == dark.pixels,
                "{:?}, {windows:?}",
                place.cell
            );
            open
        });
        let day = next(machine.as_mut(), 90, |_| {});
        is_day_cut_out(place, &dark, &day);
        for (windows, open) in WINDOWS.iter().zip(with_windows) {
            let day = next(machine.as_mut(), 30, |_| {});
            are_whole(place, &open, &day, windows);
        }
    }
}

#[test]
fn a_pc_shows_the_day_cut_out() {
    tour(Target::Pc);
}

#[test]
fn a_super_nintendo_shows_the_day_cut_out() {
    tour(Target::Snes);
}
