//! The songs of the examples do not come around again too soon: one hears them for as long
//! as one plays.

use bitstudio_sound::{Book, Kind};
use rivet_project::{Project, Target, Unsaved};

/// The least seconds until a song repeats.
const LEAST: u32 = 45;

#[test]
fn every_song_of_the_examples_lasts() {
    let examples = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples");
    let mut songs = 0;
    let mut short = Vec::new();
    for entry in std::fs::read_dir(examples).expect("the examples") {
        let Ok(project) = Project::open(entry.expect("an example").path()) else {
            continue;
        };
        let sources = project.sources(Target::Pc, &Unsaved::new());
        let sources = sources.expect("sources");
        let kind = project.manifest.targets.kind();
        let book = Book::read(kind, &sources, &project.files(&Unsaved::new()));
        let pieces = sources.iter().flat_map(|source| book.pieces(&source.name));
        for song in pieces.filter(|piece| piece.kind == Kind::Song) {
            songs += 1;
            // The other tracks go on beside the longest one.
            let frames = song.tracks.iter().map(|track| track.frames()).max();
            let frames = frames.unwrap_or(0);
            if frames < LEAST * 60 {
                let seconds = frames / 60;
                short.push(format!(
                    "{}: {} {seconds} s",
                    project.manifest.title, song.name
                ));
            }
        }
    }
    assert!(songs > 40, "only {songs} songs were found");
    assert!(short.is_empty(), "{short:#?}");
}
