//! What is heard: a jingle to its end, whatever ticks beside it, and music as loud as the
//! menu says.

use rivet_machine::{Button, Pad, SAMPLE_RATE};
use rivet_project::Target;

use super::opens_with;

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
