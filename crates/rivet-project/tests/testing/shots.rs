//! Tours: tests that take pictures, which are put together to maps.

use rivet_machine::Panorama;
use rivet_pc::debug::{Report, TestOptions};
use rivet_project::run_tours;

use super::super::{Folder, lines, passes};

/// A backdrop that is red at first, and black when a test wants it to be.
const GAME: &str = "let mut lit: bool = true; let mut frames: i16 = 0;
    system paint {
        if lit { screen.backdrop(color(255, 0, 0)); } else { screen.backdrop(color(0, 0, 0)); }
        frames += 1;
    }";

fn tours(text: &str) -> Vec<(Report, Panorama)> {
    let folder = Folder::with(&[("src/main.rv", GAME), ("tours/main.rv", text)]);
    let image = folder.project().build_tours();
    let image = image.unwrap_or_else(|problems| panic!("{:#?}", lines(&problems)));
    run_tours(&image, None, &TestOptions::default())
}

/// The red of a pixel of a map, or `None` where nothing was seen.
fn red(map: &Panorama, x: usize, y: usize) -> Option<u8> {
    let at = (y * map.size().0 as usize + x) * 4;
    let pixel = &map.pixels()[at..at + 4];
    (pixel[3] == 255).then_some(pixel[0])
}

#[test]
fn a_tour_puts_its_pictures_where_it_says() {
    let text = "test \"t\" {
        lit = false; wait(2); shot(-10, 5);
        lit = true; wait(2); shot(310, 105);
    }";
    let [(report, map)] = &tours(text)[..] else {
        panic!("there is one tour");
    };
    assert!(report.failure.is_none(), "{report}");
    assert_eq!(map.size(), (640, 324));
    assert_eq!(red(map, 0, 0), Some(0));
    assert_eq!(red(map, 319, 223), Some(0));
    assert_eq!(red(map, 320, 100), Some(255));
    assert_eq!(red(map, 639, 323), Some(255));
    assert_eq!((red(map, 0, 224), red(map, 320, 99)), (None, None));
}

/// A picture is that of the frame before, and nothing of an `expect` gets in between.
#[test]
fn only_a_shot_takes_a_picture() {
    let seen = tours("test \"t\" { expect(lit && frames == 0); wait(3); press(a); }");
    assert!(seen[0].0.failure.is_none(), "{}", seen[0].0);
    assert!(seen[0].1.is_empty());
}

#[test]
fn a_shot_in_a_test_is_a_frame() {
    passes(
        GAME,
        "test \"t\" { shot(0, 0); shot(9, 9); expect(frames == 2); }",
    );
}

/// Neither a build nor the tests read the tours.
#[test]
fn only_maps_read_the_tours() {
    let folder = Folder::with(&[
        ("src/main.rv", GAME),
        ("tests/main.rv", "test \"t\" {}"),
        ("tours/main.rv", "test"),
    ]);
    let project = folder.project();
    let target = project.manifest.targets.first();
    assert!(project.build(target).is_ok() && project.build_tests().is_ok());
    assert!(project.build_tours().is_err());
}

#[test]
fn a_project_without_tours_says_so() {
    let folder = Folder::with(&[("src/main.rv", GAME)]);
    let problems = folder.project().build_tours().expect_err("there are none");
    assert!(lines(&problems)[0].contains("the project has no tours"));
}
