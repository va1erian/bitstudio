//! Textures that move show the same frames for as long on both machines.

use rivet_machine::{Pad, encode_png};
use rivet_project::{MANIFEST, Target, Unsaved};

use crate::common::machine;

/// The sides of a frame, and how many there are.
const SIDE: usize = 16;
const ACROSS: usize = 2;
const DOWN: usize = 3;
/// For how many 60ths of a second each is seen.
const PACE: usize = 6;

/// The colour of a frame in one of its quarters, in steps of 32.
fn color(frame: usize, quarter: usize) -> [usize; 3] {
    [frame + 1, quarter * 2, 7 - frame]
}

/// Six frames whose quarters have other colours each: more than 15 together. With `few`,
/// all quarters of one are alike.
fn picture(few: bool) -> Vec<u8> {
    let (width, height) = (SIDE * ACROSS, SIDE * DOWN);
    let pixel = |at: usize| {
        let (x, y) = (at % width, at / width);
        let frame = y / SIDE * ACROSS + x / SIDE;
        let quarter = y % SIDE / (SIDE / 2) * 2 + x % SIDE / (SIDE / 2);
        let [r, g, b] = color(frame, if few { 1 } else { quarter });
        [r, g, b, 7].map(|part| (part * 32 + 16).min(255) as u8 | if part == 7 { 31 } else { 0 })
    };
    let pixels: Vec<u8> = (0..width * height).flat_map(pixel).collect();
    encode_png(width as u32, height as u32, &pixels).expect("a picture")
}

const SQUARE: &str = "point a -1 1 0\npoint b 1 1 0\npoint c 1 -1 0\npoint d -1 -1 0
    face a:0,0 b:16,0 c:16,16 d:0,16 texture=t\n";

fn files() -> Unsaved {
    let mut files = Unsaved::from([(
        MANIFEST.into(),
        "title = \"Test\"\nkind = \"3d\"\nrate = 30\n".into(),
    )]);
    for (name, few) in [("many", false), ("few", true)] {
        files.insert(format!("{name}.png"), picture(few));
        let mesh = format!("texture t {name}.png 16 16 {PACE}\n{SQUARE}");
        files.insert(format!("{name}.mesh"), mesh.into_bytes());
    }
    files
}

/// Which frame a square with its middle at `x` shows, by the colours of its quarters. A
/// frame of the picture may be black, before the program has drawn anything.
fn shown(picture: &[[u8; 4]], x: usize, few: bool) -> Option<usize> {
    let quarters: Vec<[usize; 3]> = [(0, 0), (1, 0), (0, 1), (1, 1)]
        .iter()
        .map(|(right, down)| (100 + down * 40) * 320 + x - 20 + right * 40)
        .map(|at| [0, 1, 2].map(|part| usize::from(picture[at][part]) / 32))
        .collect();
    if quarters.iter().all(|quarter| *quarter == [0; 3]) {
        return None;
    }
    let is_it = |frame: &usize| {
        let wanted = |quarter: usize| color(*frame, if few { 1 } else { quarter });
        (0..4).all(|quarter| quarters[quarter] == wanted(quarter))
    };
    let frame = (0..ACROSS * DOWN).find(is_it);
    Some(frame.unwrap_or_else(|| panic!("no frame has {quarters:?}")))
}

/// Checks that the frames follow each other and last as long as they should.
fn check(frames: &[usize], target: Target) {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for frame in frames {
        match runs.last_mut() {
            Some((last, long)) if last == frame => *long += 1,
            _ => runs.push((*frame, 1)),
        }
    }
    assert_eq!(runs[0].0, 0, "on {}: {runs:?}", target.title());
    assert!(runs.len() > 8, "on {}: {runs:?}", target.title());
    for two in runs.windows(2) {
        assert_eq!(two[1].0, (two[0].0 + 1) % (ACROSS * DOWN), "{runs:?}");
    }
    // The first and the last are not seen for all of their time.
    for (_, long) in &runs[1..runs.len() - 1] {
        assert!(long.abs_diff(PACE) <= 1, "on {}: {runs:?}", target.title());
    }
}

#[test]
fn frames_follow_each_other() {
    let source = "let MANY = mesh(\"many.mesh\"); let FEW = mesh(\"few.mesh\");
        let WHITE = color(255, 255, 255);
        system show {
            space.draw(MANY, vec(-1.2, 0.0, 6.0), 0, 0, 0, WHITE);
            space.draw(FEW, vec(1.2, 0.0, 6.0), 0, 0, 0, WHITE);
        }";
    for target in Target::SPACE {
        let mut machine = machine(source, &files(), target);
        let mut frames = [Vec::new(), Vec::new()];
        for _ in 0..90 {
            machine.step([Pad(0); 2]).expect("it runs");
            let picture = machine.picture().as_chunks::<4>().0;
            frames[0].extend(shown(picture, 109, false));
            frames[1].extend(shown(picture, 211, true));
        }
        check(&frames[0], target);
        assert_eq!(frames[0], frames[1], "they move together");
    }
}

#[test]
fn a_stage_brings_its_own_and_begins_with_the_first_frame() {
    let source = "let MANY = mesh(\"many.mesh\"); let FEW = mesh(\"few.mesh\");
        let WHITE = color(255, 255, 255);
        let ONE = stage(MANY); let TWO = stage(FEW);
        let mut n: u16 = 0;
        system show {
            n += 1;
            if n == 50 { screen.stage(TWO); }
            space.draw(MANY, vec(-1.2, 0.0, 6.0), 0, 0, 0, WHITE);
            space.draw(FEW, vec(1.2, 0.0, 6.0), 0, 0, 0, WHITE);
        }";
    for target in Target::SPACE {
        let mut machine = machine(source, &files(), target);
        let mut late = Vec::new();
        for _ in 0..400 {
            machine.step([Pad(0); 2]).expect("it runs");
            let picture = machine.picture().as_chunks::<4>().0;
            // Each is alone in its stage.
            if let Some(frame) = shown(picture, 211, true) {
                assert_eq!(shown(picture, 109, false), None);
                late.push(frame);
            }
        }
        late.dedup();
        assert!(late.len() > 8, "on {}: {late:?}", target.title());
        // From the first it goes to where the others are by now.
        assert_eq!(late[0], 0, "on {}: {late:?}", target.title());
        for two in late[1..].windows(2) {
            assert_eq!(two[1], (two[0] + 1) % (ACROSS * DOWN), "{late:?}");
        }
    }
}

#[test]
fn a_stage_that_is_there_already_changes_no_texture() {
    let source = "let MANY = mesh(\"many.mesh\"); let FEW = mesh(\"few.mesh\");
        let WHITE = color(255, 255, 255);
        let ONE = stage(MANY); let TWO = stage(FEW);
        let mut n: u16 = 0;
        system show {
            n += 1;
            if n % 7 == 0 { screen.stage(ONE); }
            space.draw(MANY, vec(-1.2, 0.0, 6.0), 0, 0, 0, WHITE);
        }";
    for target in Target::SPACE {
        let mut machine = machine(source, &files(), target);
        let mut frames = Vec::new();
        for _ in 0..150 {
            machine.step([Pad(0); 2]).expect("it runs");
            let picture = machine.picture().as_chunks::<4>().0;
            frames.extend(shown(picture, 109, false));
        }
        frames.dedup();
        assert!(frames.len() > 8, "on {}: {frames:?}", target.title());
        for two in frames.windows(2) {
            let next = (two[0] + 1) % (ACROSS * DOWN);
            assert_eq!(two[1], next, "on {}: {frames:?}", target.title());
        }
    }
}

#[test]
fn as_many_as_there_may_be_move_when_a_frame_is_full() {
    let mut files = files();
    let mut source = String::from("let WHITE = color(255, 255, 255);\n");
    // The same picture with another time is another texture. The last has the time that is
    // looked for.
    for n in 0..16 {
        let pace = if n == 15 { PACE } else { 20 + n };
        let mesh = format!("texture t many.png 16 16 {pace}\n{SQUARE}");
        files.insert(format!("m{n}.mesh"), mesh.into_bytes());
        source += &format!("let M{n} = mesh(\"m{n}.mesh\");\n");
    }
    // More squares than the 16384 words of a frame have room for, at 10 words each. They are
    // small, as only the room matters.
    source += "system show {
            space.draw(M15, vec(-1.2, 0.0, 6.0), 0, 0, 0, WHITE);
            for n in 0..1700 { space.draw(M0, vec(12.0, 0.0, 60.0), 0, 0, 0, WHITE); }
        }";
    for target in Target::SPACE {
        let mut machine = machine(&source, &files, target);
        let mut frames = Vec::new();
        for _ in 0..240 {
            machine.step([Pad(0); 2]).expect("it runs");
            let picture = machine.picture().as_chunks::<4>().0;
            frames.extend(shown(picture, 109, false));
        }
        // So much takes longer than the time of a frame, so some may be left out.
        frames.dedup();
        assert!(frames.len() > 8, "on {}: {frames:?}", target.title());
    }
}
