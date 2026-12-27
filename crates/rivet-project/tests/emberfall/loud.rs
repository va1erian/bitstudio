//! What is heard: a jingle to its end, whatever ticks beside it, and music and effects as loud
//! as the menu says.

use rivet_machine::{Button, Machine, Pad, SAMPLE_RATE};
use rivet_project::Target;

use super::{main_file, opens_with};

const MACHINES: [Target; 3] = [Target::Pc, Target::MegaDrive, Target::Snes];
const FRAME: usize = SAMPLE_RATE as usize / 60;
/// Every machine has begun to play by then.
const FRAMES: usize = 420;

/// How loud each frame of the game with this opening is, while `held` is.
fn heard(target: Target, opening: &str, held: Option<Button>) -> Vec<f32> {
    let opening = format!(
        "set_volumes(); enter_area(Area::Village, 21, 17, Dir::Up); lights_on(); {opening}"
    );
    let mut machine = opens_with(target, &opening, "");
    let mut pad = Pad(0);
    held.into_iter().for_each(|button| pad.set(button, true));
    let mut audio = Vec::new();
    for _ in 0..FRAMES {
        machine.step([pad, Pad(0)]).expect("it runs");
        machine.take_audio(&mut audio);
    }
    audio.chunks(FRAME).map(loudness).collect()
}

/// A console may rest at a level other than 0, which is not heard.
fn loudness(samples: &[[f32; 2]]) -> f32 {
    let count = samples.len() as f32;
    let middle = samples.iter().map(|s| s[0]).sum::<f32>() / count;
    let power = samples.iter().map(|s| (s[0] - middle).powi(2)).sum::<f32>() / count;
    power.sqrt()
}

/// How many frames are at least a tenth as loud as the loudest.
fn lasts(frames: &[f32]) -> usize {
    let most = frames.iter().copied().fold(0.0, f32::max);
    assert!(most > 0.0, "nothing is heard");
    frames.iter().filter(|&&frame| frame * 10.0 > most).count()
}

/// Whoever holds the button hears a tick in every frame, which once ended the jingle at once.
#[test]
fn a_chest_is_heard_to_its_end_while_the_text_ticks() {
    for target in MACHINES {
        let quiet = "stop_music(); wait(60);";
        let alone = heard(target, &format!("{quiet} play(CHEST); wait(600);"), None);
        let opened = heard(
            target,
            &format!("{quiet} give(Item::Herb);"),
            Some(Button::A),
        );
        let (alone, opened) = (lasts(&alone), lasts(&opened));
        let name = target.title();
        assert!(alone >= 50, "{name}: the jingle lasts {alone} frames");
        assert!(opened >= alone - 3, "{name}: {opened} of {alone} frames");
    }
}

/// The song of the village, in the last seconds.
fn song(target: Target, step: i16) -> f32 {
    let opening = format!("loudness.music = {step}; set_volumes(); wait(900);");
    let frames = heard(target, &opening, None);
    let end = &frames[FRAMES - 180..];
    (end.iter().map(|frame| frame * frame).sum::<f32>() / 180.0).sqrt()
}

#[test]
fn each_step_of_the_music_is_heard() {
    for target in MACHINES {
        let [silent, quiet, loud] = [0, 5, 10].map(|step| song(target, step));
        let name = target.title();
        assert!(silent < quiet / 50.0, "{name}: {silent} of {quiet}");
        // Five steps of 2 dB.
        let apart = 20.0 * (loud / quiet).log10();
        assert!((apart - 10.0).abs() < 1.5, "{name}: {apart} dB");
    }
}

fn numbers(machine: &mut dyn Machine) -> Vec<i32> {
    let lines = machine.take_log();
    lines.iter().filter_map(|line| line.parse().ok()).collect()
}

#[test]
fn the_menu_sets_both() {
    let opening = "enter_area(Area::GateRoad, 22, 14, Dir::Up); lights_on(); menu_options();
        log(loudness.music as i32); log(loudness.effects as i32); wait(30000);";
    let mut machine = opens_with(Target::Pc, opening, "");
    let mut press = |button: Option<Button>| {
        let mut pad = Pad(0);
        button.into_iter().for_each(|button| pad.set(button, true));
        for pad in [pad, Pad(0)] {
            for _ in 0..4 {
                machine.step([pad, Pad(0)]).expect("it runs");
            }
        }
    };
    (0..30).for_each(|_| press(None));
    // From 8 to 5; the effects past their end, and two back.
    (0..3).for_each(|_| press(Some(Button::Left)));
    press(Some(Button::Down));
    (0..4).for_each(|_| press(Some(Button::Right)));
    (0..2).for_each(|_| press(Some(Button::Left)));
    press(Some(Button::B));
    assert_eq!(numbers(machine.as_mut()), [5, 8]);
}

/// Journeys from before there were options end where these begin.
#[test]
fn an_older_journey_goes_on_as_loud_as_the_game_is() {
    let script = "fn opening() {
            loudness.music = 3;
            loudness.effects = 6;
            save.begin(0, SAVE_VERSION);
            for i in 0..322 { save.byte(1); }
            save.end();
            log(recall(0) as i32);
            log(loudness.music as i32);
            log(loudness.effects as i32);
        }
        fn first_opening() {";
    let main = main_file().replace("fn opening() {", script);
    let mut machine = super::game(Target::Pc, main);
    for _ in 0..10 {
        machine.step([Pad(0); 2]).expect("it runs");
    }
    assert_eq!(numbers(machine.as_mut()), [1, 3, 6]);
}
