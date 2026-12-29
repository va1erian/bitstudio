//! `rivet map` has a picture of every area, as large as the area.

use rivet_pc::debug::TestOptions;
use rivet_project::{Project, run_tours};

use super::ROOT;
use super::console::members;

#[test]
fn the_tours_show_every_area() {
    let source = std::fs::read_to_string(format!("{ROOT}/tours/areas.rv")).expect("the tours");
    let tours: String = source
        .lines()
        .filter(|line| line.contains("first_visit(") || line.contains("houses("))
        .collect();
    for area in members("world.rv", "Area") {
        let ends = [')', ','].map(|end| format!("Area::{area}{end}"));
        assert!(
            ends.iter().any(|end| tours.contains(end)),
            "no tour of {area}"
        );
    }
}

#[test]
fn the_tours_go_over_whole_areas() {
    let project = Project::open(ROOT).expect("the project");
    let image = project.build_tours().unwrap_or_else(|p| panic!("{p:#?}"));
    let seen = run_tours(&image, None, &TestOptions::default());
    for (report, map) in &seen {
        assert!(report.failure.is_none(), "{report}");
        // No gap between the pictures.
        let gaps = map
            .pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] != 255);
        assert_eq!(gaps.count(), 0, "{}", report.name);
    }
    let size = |name: &str| {
        let found = seen.iter().find(|(report, _)| report.name == name);
        found.expect("a tour").1.size()
    };
    assert_eq!(size("Emberfall"), (88 * 8, 80 * 8));
    assert_eq!(size("Tower"), (40 * 8, 192 * 8));
    // As far as the camera goes: below it the map has the lower town once more.
    assert_eq!(size("Brightholm"), (80 * 8, 768));
    assert_eq!(size("Houses of Oster"), (7 * 320, 224));
}
