//! Gradients, waves, and what the prelude makes of them.

use rivet_mir::assets::{LINES, MAX_LINES};
use rivet_mir::interp::{Hal, Interp};
use rivet_mir::{HalOp, Program, Target};

use super::{compiled, logs, try_compile};

const BLACK_TO_RED: &str = "let RED: color = color(255, 0, 0);
    let G: gradient = gradient(2, color(0, 0, 0), 33, RED);";

/// The values of the lines of each channel as they are at the end of each frame.
struct Screen<'p> {
    pool: &'p [u16],
    lines: [Option<[u16; LINES]>; 3],
    frames: Vec<[Option<[u16; LINES]>; 3]>,
    /// Which channels are written since the last frame, and in each frame.
    writing: [bool; 3],
    written: Vec<[bool; 3]>,
    wanted: usize,
}

impl Hal for Screen<'_> {
    fn call(&mut self, op: HalOp, args: &[i32]) -> Option<i32> {
        match op {
            HalOp::EndFrame => {
                self.frames.push(self.lines);
                self.written.push(std::mem::take(&mut self.writing));
                return (self.frames.len() < self.wanted).then_some(1);
            }
            HalOp::Lines => {
                let [channel, y, count, from] = [0, 1, 2, 3].map(|i| args[i] as usize);
                self.writing[channel] = true;
                let lines = self.lines[channel].get_or_insert([0; LINES]);
                let values = &self.pool[from..from + count];
                for (line, value) in lines[y..y + count].iter_mut().zip(values) {
                    *line = value.wrapping_add(args[4] as u16);
                }
            }
            _ => {}
        }
        Some(0)
    }
}

fn frames(program: &Program, wanted: usize) -> Vec<[Option<[u16; LINES]>; 3]> {
    screen(program, wanted).frames
}

fn screen(program: &Program, wanted: usize) -> Screen<'_> {
    let screen = Screen {
        pool: &program.assets.lines,
        lines: [None; 3],
        frames: Vec::new(),
        writing: [false; 3],
        written: Vec::new(),
        wanted,
    };
    let mut interp = Interp::new(program, screen);
    interp.call(program.entry, &[]);
    interp.hal
}

/// The backdrop's lines after `on start { body }`.
fn backdrop(body: &str) -> [u16; LINES] {
    let source = format!("{BLACK_TO_RED} on start {{ {body} }}");
    frames(&compiled(&source), 1)[0][0].expect("lines with colours")
}

#[test]
fn colours_between_two_lines_are_mixed() {
    let lines = backdrop("screen.gradient(G, 0);");
    // 31 levels in 31 lines, and the ends go on.
    let want = |y: usize| y.clamp(2, 33) as u16 - 2;
    assert!((0..LINES).all(|y| lines[y] == want(y)), "{lines:?}");
}

#[test]
fn a_gradient_begins_at_any_of_its_lines() {
    for from in [-30000, -300, -100, -1, 5, 40, 30000] {
        let lines = backdrop(&format!("screen.gradient(G, {from});"));
        let want = |y: i32| (y + from).clamp(2, 33) as u16 - 2;
        assert!(
            (0..LINES).all(|y| lines[y] == want(y as i32)),
            "{from}: {lines:?}"
        );
    }
}

#[test]
fn the_earlier_bar_covers_the_later_for_one_frame() {
    let source = format!(
        "{BLACK_TO_RED} let B: gradient = gradient(0, color(0, 0, 255), 3, color(0, 0, 255));
        on start {{ screen.backdrop(color(0, 255, 0)); screen.bar(B, 100); screen.bar(G, 98); }}"
    );
    let shown = frames(&compiled(&source), 3);
    let first = shown[0][0].expect("bars");
    let green = 31 << 5;
    assert_eq!(
        first[97..106],
        [green, 0, 0, 31 << 10, 31 << 10, 31 << 10, 31 << 10, 4, 5]
    );
    assert_eq!(first[131..133], [31, green]);
    assert_eq!(shown[1][0], Some([green; LINES]));
}

#[test]
fn bands_are_cut_off_at_the_screen() {
    let source = "on start {
        back.scroll(5, 0);
        back.scroll_lines(-4, 6, 40);
        back.scroll_lines(220, 32767, 50);
        back.scroll_lines(9, 0, 60); back.scroll_lines(9, -5, 60); back.scroll_lines(224, 5, 60);
    }";
    let shown = frames(&compiled(source), 1)[0];
    let want = |y: usize| match y {
        0..2 => 40,
        220.. => 50,
        _ => 5,
    };
    let lines = shown[1].expect("bands");
    assert!((0..LINES).all(|y| lines[y] == want(y)), "{lines:?}");
    assert_eq!(shown[2], None, "the other playfield has no part in it");
}

#[test]
fn the_earlier_band_covers_the_later_in_any_order() {
    // The lines of each band and its x, in the order of the calls.
    let cases: [&[(usize, usize, u16)]; 4] = [
        &[(10, 20, 7), (30, 5, 8), (100, 124, 9)],
        &[(100, 20, 7), (10, 20, 8)],
        &[(10, 20, 7), (20, 20, 8), (0, 224, 9)],
        &[(0, 224, 7), (50, 10, 8)],
    ];
    for bands in cases {
        let calls: String = bands
            .iter()
            .map(|(y, h, x)| format!("back.scroll_lines({y}, {h}, {x});"))
            .collect();
        let source = format!("on start {{ back.scroll(5, 0); {calls} }}");
        let lines = frames(&compiled(&source), 1)[0][1].expect("bands");
        let want = |line: usize| {
            let band = bands.iter().find(|(y, h, _)| (*y..y + h).contains(&line));
            band.map_or(5, |(_, _, x)| *x)
        };
        assert!(
            (0..LINES).all(|y| lines[y] == want(y)),
            "{bands:?}: {lines:?}"
        );
    }
}

#[test]
fn lines_are_written_only_when_they_change() {
    // The x of the playfield in each frame, its bands as above, and whether they are new.
    type Frame<'a> = (u16, &'a [(usize, usize, u16)], bool);
    let two: &[_] = &[(10, 20, 7), (40, 5, 8)];
    let series: [Frame; 14] = [
        (5, two, true),
        (5, two, false),
        (5, &[(10, 20, 7), (40, 5, 9)], true),
        (5, &[(10, 21, 7), (40, 5, 9)], true),
        (5, &[(11, 21, 7), (40, 5, 9)], true),
        (5, &[(11, 21, 7)], true),
        (5, &[(11, 21, 7)], false),
        (5, &[(11, 21, 7), (40, 5, 9)], true),
        (6, &[(11, 21, 7), (40, 5, 9)], true),
        (6, &[], true),
        (6, &[], false),
        (7, &[], true),
        (7, &[(11, 21, 7), (40, 5, 9)], true),
        (7, &[(40, 5, 9), (11, 21, 7)], true),
    ];
    // The first frame is over before any system runs.
    let numbered = || series.iter().enumerate().map(|(i, frame)| (i + 1, frame));
    let steps = numbered().map(|(at, (x, bands, _))| {
        let bands = bands.iter();
        let calls = bands.map(|(y, h, x)| format!("back.scroll_lines({y}, {h}, {x});"));
        let calls: String = calls.collect();
        format!("if screen.ticks == {at} {{ back.scroll({x}, 0); {calls} }}")
    });
    let source = format!("system show {{ {} }}", steps.collect::<String>());
    let program = compiled(&source);
    let shown = screen(&program, series.len() + 1);
    for (at, (x, bands, new)) in numbered() {
        let want: [u16; LINES] = std::array::from_fn(|line| {
            let band = bands.iter().find(|(y, h, _)| (*y..y + h).contains(&line));
            band.map_or(*x, |(_, _, x)| *x)
        });
        assert_eq!(shown.frames[at][1], Some(want), "frame {at}");
        assert_eq!(shown.written[at], [false, *new, false], "frame {at}");
    }
}

#[test]
fn bars_and_waves_that_stay_are_written_once() {
    // A wave, a bar and the sky, each new in a frame of its own.
    let source = format!(
        "{BLACK_TO_RED} let W: wave = wave(4, 8);
        system show {{
            let t = screen.ticks;
            screen.gradient(G, if t < 6 {{ 0 }} else {{ 3 }});
            if t != 4 {{ screen.bar(G, if t < 2 {{ 90 }} else {{ 91 }}); }}
            front.wave(0, 50, W, if t < 3 {{ 8 }} else {{ 9 }});
        }}"
    );
    let program = compiled(&source);
    let shown = screen(&program, 8);
    let written = |channel: usize| -> Vec<usize> {
        let frames = shown.written.iter().enumerate();
        frames
            .filter(|(_, w)| w[channel])
            .map(|(at, _)| at)
            .collect()
    };
    assert_eq!((written(0), written(2)), (vec![1, 2, 4, 5, 6], vec![1, 3]));
    let red = |frame: usize| shown.frames[frame][0].expect("colours")[91..93].to_vec();
    assert_eq!([red(1), red(3), red(4)], [[0, 0], [0, 0], [31, 31]]);
}

#[test]
fn a_wave_sways_around_the_scroll() {
    let source = "on start { front.wave(-2, 300, wave(4, 8), 65535); front.scroll(100, 0); }";
    let lines = frames(&compiled(source), 1)[0][2].expect("a wave");
    // It begins two lines above the screen, at the last line of its period.
    let period = [0, 3, 4, 3, 0, -3, -4, -3_i32];
    let want = |y: usize| (100 + period[(y + 2 + 7) % 8]) as u16;
    assert!((0..LINES).all(|y| lines[y] == want(y)), "{lines:?}");
}

#[test]
fn more_than_eight_are_left_out() {
    let source = "let G: gradient = gradient(0, color(255, 0, 0));
        on start { for i in 0..12 { screen.bar(G, i); back.scroll_lines(i, 1, 9); } }";
    let shown = frames(&compiled(source), 1)[0];
    let lit = |channel: usize| {
        shown[channel]
            .expect("lines")
            .iter()
            .filter(|v| **v != 0)
            .count()
    };
    assert_eq!((lit(0), lit(1)), (8, 8));
}

#[test]
fn values_that_were_never_set_show_nothing() {
    let source = "struct NoneYet { look: gradient, sway: wave } let mut none_yet = NoneYet {};
        on start { screen.bar(none_yet.look, 5); screen.gradient(none_yet.look, 0);
            back.wave(0, 9, none_yet.sway, 3); }";
    let lit = frames(&compiled(source), 1)[0];
    let quiet = |lines: Option<[u16; LINES]>| lines.is_none_or(|l| l == [0; LINES]);
    assert!(lit.into_iter().all(quiet));
}

#[test]
fn they_are_values_like_any_other() {
    let declarations = format!(
        "{BLACK_TO_RED} let ALL: [gradient; 2] = [G, gradient(0, color(1, 1, 1))];
        let mut now: gradient = G; struct Sky {{ look: gradient }}"
    );
    let body = "log(G.height as i32); log(ALL[1].height as i32); log((now == G) as i32);
        now = ALL[screen.ticks + 1]; log(now.height as i32); log((now == G) as i32);";
    assert_eq!(logs(&declarations, body), [34, 1, 1, 1, 0]);
}

#[test]
fn the_pool_is_there_only_when_it_is_used() {
    let unused = compiled(BLACK_TO_RED);
    assert!(unused.assets.lines.is_empty());
    let names = |program: &Program| -> Vec<String> {
        program.globals.iter().map(|g| g.name.clone()).collect()
    };
    assert!(!names(&unused).iter().any(|name| name.starts_with("__bar")));
    // Twice the same is there once.
    let source = "on start { screen.gradient(gradient(0, color(1, 1, 1), 9, color(9, 9, 9)), 0);
        screen.gradient(gradient(0, color(1, 1, 1), 9, color(9, 9, 9)), 1); }";
    for target in Target::FLAT {
        let program = try_compile(source, target).expect("it compiles");
        assert!(program.assets.has_valid_lines());
        assert_eq!(program.assets.lines.len(), LINES + 10);
        assert!(
            !names(&program)
                .iter()
                .any(|name| name.starts_with("__band"))
        );
    }
    let most = "on start { back.wave(0, 9, wave(256, 1024), 0); }";
    assert!(compiled(most).assets.lines.len() <= MAX_LINES);
}
