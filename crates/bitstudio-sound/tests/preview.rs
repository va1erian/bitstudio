//! The thread that plays, without a sound device.

use bitstudio_sound::{Book, News, Preview, Progress, Recordings, Request, Script, Voice};
use rivet_compiler::Source;
use rivet_project::{Kind, Target};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

fn book(text: &str) -> Book {
    Book::read(
        Kind::Flat,
        &[Source {
            name: "a.snd".into(),
            text: text.into(),
        }],
        &Recordings::default(),
    )
}

fn script(text: &str, from: u32) -> Script {
    let book = book(text);
    book.script(&book.pieces("a.snd")[0], from, &[])
}

const EFFECT: &str = "sound S { notes: \"C4 E4\" }";
const SONG: &str = "music M { track { notes: \"C4 E4\" } }";

fn preview() -> (Preview, Receiver<()>) {
    let (send, told) = mpsc::channel();
    let notify = move || {
        let _ = send.send(());
    };
    (Preview::new(Target::Pc, notify), told)
}

/// The first news that `wanted` accepts.
fn wait(preview: &Preview, told: &Receiver<()>, wanted: impl Fn(&News) -> bool) -> News {
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        told.recv_timeout(Duration::from_secs(20)).expect("news");
        let news = preview.news();
        if wanted(&news) {
            return news;
        }
    }
    panic!("the news did not come: {:?}", preview.news());
}

fn frame(news: &News) -> u32 {
    match news.progress {
        Progress::Playing(frame) => frame,
        Progress::Preparing | Progress::Over => 0,
    }
}

#[test]
fn an_effect_is_over_and_a_song_goes_on_until_another() {
    let (mut preview, told) = preview();
    let effect = preview.play(Request::piece(script(EFFECT, 0), 0, false));
    let news = wait(&preview, &told, |news| news.progress == Progress::Over);
    assert_eq!((news.run, news.problems.len()), (effect, 0));
    assert!(!news.no_device);

    let song = || Request::piece(script(SONG, 0), 0, false);
    let first = preview.play(song());
    wait(&preview, &told, |news| {
        news.run == first && frame(news) > 80
    });
    preview.hear(Target::Snes);
    let next = preview.play(song());
    wait(&preview, &told, |news| news.run == next && frame(news) > 0);
    preview.stop();
    preview.play(song());
}

#[test]
fn a_changed_song_goes_on_where_it_was() {
    let (mut preview, told) = preview();
    preview.play(Request::piece(script(SONG, 600), 600, false));
    let news = wait(&preview, &told, |news| frame(news) > 0);
    assert!((600..700).contains(&frame(&news)), "{news:?}");
    let at = frame(&news);
    let other = SONG.replace("E4", "G4");
    let changed = preview.change(Request::piece(script(&other, at), at, false));
    let last = std::cell::Cell::new((at, Instant::now()));
    // No frame is left out or played twice on the way, however long a slow
    // computer takes to build the other program.
    let news = wait(&preview, &told, |news| {
        let ((from, since), now) = (last.get(), Instant::now());
        let passed = ((now - since).as_secs_f32() * 60.0) as u32;
        assert!(
            (from..from + passed + 60).contains(&frame(news)),
            "{news:?}"
        );
        last.set((frame(news), now));
        news.run == changed
    });
    assert!(news.levels.iter().all(|level| *level > 0.0), "{news:?}");
}

#[test]
fn keys_are_heard_and_forgotten_after_a_while() {
    let (mut preview, told) = preview();
    let keyboard = |instrument| {
        let script = Book::default().keyboard(&Voice::plain(instrument));
        Request::keyboard(script, 36, false)
    };
    let loud = |news: &News| news.levels.iter().all(|level| *level > 0.01);
    preview.play(keyboard("organ"));
    // Even a tap that was over before the program was built.
    preview.key(Some(40));
    preview.key(None);
    wait(&preview, &told, loud);
    wait(&preview, &told, |news| !loud(news));
    // A changed instrument is heard at once, and measured.
    let run = preview.change(keyboard("piano"));
    wait(&preview, &told, |news| news.run == run && loud(news));
    let news = wait(&preview, &told, |news| news.balance.is_some());
    assert!(
        news.balance.iter().flatten().all(|l| l.unwrap() > 0.01),
        "{news:?}"
    );
    wait(&preview, &told, |news| news.progress == Progress::Over);
}

#[test]
fn a_program_that_cannot_be_built_is_over_with_the_reasons() {
    let (mut preview, told) = preview();
    let mut wrong = script(EFFECT, 0);
    wrong.code = "on start { nope(); }".into();
    preview.play(Request::piece(wrong.clone(), 0, false));
    let news = wait(&preview, &told, |news| news.progress == Progress::Over);
    assert_eq!(news.problems.len(), 3);
    assert!(news.problems[0].1.contains("nope"), "{:?}", news.problems);
    // What plays already plays on.
    preview.play(Request::piece(script(SONG, 0), 0, false));
    wait(&preview, &told, |news| frame(news) > 0);
    let run = preview.change(Request::piece(wrong, 0, false));
    let news = wait(&preview, &told, |news| news.run == run);
    assert!(frame(&news) > 0 && news.problems.len() == 3, "{news:?}");
}
