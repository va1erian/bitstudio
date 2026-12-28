//! The level editor: the level of the yard made with it alone, and what else one does there.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use bitstudio_editors::level::Tool;
use bitstudio_editors::{LevelMsg, LevelWindowMsg, PlacedMsg, SettingMsg};
use common::driver::{Driver, Levels, drive_level};
use common::{Scratch, snapshot_path};
use rivet_space::Level;
use rivet_space::level::{Piece, What};
use xui_core::Theme;
use xui_core::backend::Event;
use xui_core::message::{Key, Modifiers, MouseButton};

const PATH: &str = "levels/yard.level";

/// The list of what can be placed: the meshes by their paths, then the things of the code.
const STOCK: [&str; 10] = [
    "models/crate.mesh",
    "models/gem.obj",
    "models/ground.mesh",
    "models/ramp.mesh",
    "models/terrace.mesh",
    "models/walls.mesh",
    "walker",
    "tree",
    "gem",
    "wisp",
];

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/yard")
}

/// The project of the yard, with this for its level.
fn yard(name: &str, level: &str) -> Scratch {
    let scratch = Scratch::new(name);
    for folder in ["gfx", "models", "src"] {
        fs::create_dir_all(scratch.0.join(folder)).unwrap();
        for file in fs::read_dir(example().join(folder)).unwrap() {
            let file = file.unwrap();
            let to = scratch.0.join(folder).join(file.file_name());
            fs::copy(file.path(), to).unwrap();
        }
    }
    fs::create_dir_all(scratch.0.join("levels")).unwrap();
    fs::write(scratch.0.join(PATH), level).unwrap();
    scratch
}

fn wanted() -> Level {
    read(&example())
}

fn read(root: &Path) -> Level {
    Level::parse(&fs::read_to_string(root.join(PATH)).unwrap()).unwrap()
}

/// The lines of what is placed.
fn lines(level: &Level) -> Vec<String> {
    let text = level.to_text();
    let is_placed = |line: &&str| line.starts_with("put ") || line.starts_with("thing ");
    text.lines().filter(is_placed).map(str::to_owned).collect()
}

type Hands<'a, 'b> = Driver<'a, 'b, Levels>;

fn point_at(driver: &Hands<'_, '_>, (x, y): (i32, i32)) {
    let modifiers = Modifiers::NONE;
    driver.stage.inject(Event::MouseMove { x, y, modifiers });
}

/// Chooses a mesh or a kind of thing in the list.
fn take(driver: &Hands<'_, '_>, name: &str) {
    let row = STOCK.iter().position(|known| *known == name).unwrap();
    driver.send(LevelMsg::Stock(row));
}

/// Three decimals are enough to tell all angles apart.
fn degrees(angle: u16) -> String {
    format!("{:.3}", f64::from(angle) * 360.0 / 65536.0)
}

/// Fills in the fields of the next mesh.
fn describe(driver: &Hands<'_, '_>, piece: &Piece) {
    if piece.turn[0] != 0 {
        let turn = LevelMsg::Placed(PlacedMsg::Turn);
        driver.write(turn, 0, &degrees(piece.turn[0]));
    }
    if piece.behind != 0 {
        let behind = (f64::from(piece.behind) / 1000.0).to_string();
        driver.write(LevelMsg::Placed(PlacedMsg::Behind), 0, &behind);
    }
}

fn place_all(driver: &Hands<'_, '_>, level: &Level) {
    for line in &level.placed {
        let [x, high, z] = line.what.at.map(|part| f64::from(part) / 1000.0);
        // One crate is on two others, and one gem on the terrace.
        let floor = match high {
            2.0 => 2.0,
            2.3 => 1.5,
            _ => 0.0,
        };
        match &line.what.what {
            What::Piece(piece) => {
                take(driver, &level.meshes[piece.mesh].what.path);
                describe(driver, piece);
            }
            What::Thing(spec) => {
                take(driver, &spec.kind);
                let names: &[&str] = match spec.kind.as_str() {
                    "tree" => &["high"],
                    "gem" => &["phase"],
                    "wisp" => &["pace", "phase"],
                    _ => &[],
                };
                for (index, name) in names.iter().enumerate() {
                    if let Some(value) = spec.value(name) {
                        let field = LevelMsg::Placed(PlacedMsg::Value(index));
                        driver.write(field, 0, value);
                    }
                }
            }
        }
        if high != floor {
            let lift = format!("{:.1}", high - floor);
            driver.write(LevelMsg::Placed(PlacedMsg::At), 1, &lift);
        }
        let is_fine = line.what.at[0] % 500 != 0;
        driver.send(LevelMsg::Snap(if is_fine { 3 } else { 2 }));
        if is_fine {
            // Over the gap of the two it would fall between them: it is put on one of them, and
            // then moved.
            let on_one = driver.at([x, floor, z - 0.75]);
            driver.click(on_one);
            driver.send(LevelMsg::Tool(Tool::Choose));
            driver.click(on_one);
            driver.write(LevelMsg::Placed(PlacedMsg::At), 2, &z.to_string());
        } else {
            driver.click(driver.at([x, floor, z]));
        }
    }
}

fn light_up(driver: &Hands<'_, '_>) {
    driver.send(LevelMsg::Tool(Tool::Light));
    driver.send(LevelMsg::Setting(SettingMsg::HasLight(true)));
    let write = |msg, number, text: &str| {
        driver.write(LevelMsg::Setting(msg), number, text);
    };
    write(SettingMsg::Way, 0, "51.34");
    write(SettingMsg::Way, 1, "51.32");
    write(SettingMsg::LightColors, 0, "#ffd6aa");
    write(SettingMsg::LightColors, 1, "605c80");
    write(SettingMsg::Backdrop, 0, "#585070");
}

#[test]
fn the_yard_is_made_with_the_editor_alone() {
    let scratch = yard("yard", &Level::begun().to_text());
    let shot = Some("level-made.png".to_string());
    let saves = drive_level(&scratch.0, PATH, Theme::light(), shot, |driver| {
        light_up(driver);
        driver.send(LevelMsg::LookDown);
        place_all(driver, &wanted());
        driver.key(Key::S, true);
        assert!(!driver.view(|view| view.has_unsaved_changes()));
        driver.key(Key::ESCAPE, false);
    });
    assert_eq!(saves, [scratch.0.join(PATH)]);

    let (made, wanted) = (read(&scratch.0), wanted());
    assert_eq!(lines(&made), lines(&wanted));
    let paths = |level: &Level| -> Vec<String> {
        let meshes = level.meshes.iter();
        meshes.map(|line| line.what.path.clone()).collect()
    };
    assert_eq!(paths(&made), paths(&wanted));
    assert_eq!(made.backdrop(), wanted.backdrop());
    let (light, other) = (made.light().unwrap(), wanted.light().unwrap());
    assert_eq!((light.color, light.shade), (other.color, other.shade));
    let long = |way: [i32; 3]| {
        let way = way.map(f64::from);
        way.iter().map(|part| part * part).sum::<f64>().sqrt()
    };
    for axis in 0..3 {
        let part = |way: [i32; 3]| f64::from(way[axis]) / long(way);
        assert!((part(light.way) - part(other.way)).abs() < 0.002);
    }
}

fn text() -> String {
    wanted().to_text()
}

#[test]
fn a_crate_is_dragged_turned_copied_and_taken_away() {
    let scratch = yard("crate", "mesh crate models/crate.mesh\nput crate 0 0 0\n");
    drive_level(&scratch.0, PATH, Theme::light(), None, |driver| {
        driver.send(LevelMsg::LookDown);
        // Held at its upper side, it goes along as high as it is held.
        let (from, to) = (driver.at([0.0, 2.0, 0.0]), driver.at([3.1, 2.0, -1.9]));
        driver.drag(MouseButton::Left, from, to);
        driver.key(Key::R, false);
        driver.key(Key::UP, false);
        driver.key(Key::PAGE_UP, false);
        // The next is like it, and as high over the ground.
        let there = driver.at([3.0, 2.0, -1.5]);
        driver.drag(MouseButton::Right, there, there);
        assert_eq!(driver.view(|view| view.tool()), Tool::Place);
        driver.click(driver.at([-4.0, 0.0, 0.0]));
        driver.key(Key::C, false);
        driver.click(there);
        driver.key(Key::DELETE, false);
        driver.key(Key::S, true);
    });
    assert_eq!(lines(&read(&scratch.0)), ["put crate -4 0.5 0 yaw=8192"]);
}

#[test]
fn a_click_only_chooses_and_a_drag_is_undone_at_once() {
    let scratch = yard("undo", &text());
    drive_level(&scratch.0, PATH, Theme::light(), None, |driver| {
        driver.send(LevelMsg::LookDown);
        let (x, y) = driver.at([1.0, 2.0, -6.5]);
        driver.drag(MouseButton::Left, (x, y), (x + 2, y + 1));
        assert!(!driver.view(|view| view.has_unsaved_changes()));
        driver.drag(MouseButton::Left, (x, y), (x + 60, y + 30));
        assert!(driver.view(|view| view.has_unsaved_changes()));
        driver.key(Key::Z, true);
        assert!(!driver.view(|view| view.has_unsaved_changes()));
    });
}

#[test]
fn numbers_count_when_one_goes_on() {
    let scratch = yard("numbers", &text());
    drive_level(&scratch.0, PATH, Theme::light(), None, |driver| {
        driver.send(LevelMsg::ShowLine(1 + line_of("put terrace")));
        driver.write(LevelMsg::Placed(PlacedMsg::At), 0, "9.25");
        driver.write(LevelMsg::Placed(PlacedMsg::Tint), 0, "#80ff80");
        // These letters are for the field, and no shortcuts.
        driver.write(LevelMsg::Placed(PlacedMsg::Tint), 0, "#ccddee");
        driver.write(LevelMsg::Placed(PlacedMsg::Name), 0, "north_2");
        // The file could not have this one, so the last that it can have stays.
        driver.write(LevelMsg::Placed(PlacedMsg::Name), 0, "gate 2");
        driver.send(LevelMsg::ShowLine(1 + line_of("thing wisp 5")));
        driver.write(LevelMsg::Placed(PlacedMsg::Value(0)), 0, "0.05");
        driver.send(LevelMsg::Save);
    });
    let lines = lines(&read(&scratch.0));
    assert!(lines.contains(&"put terrace 9.25 0 10 tint=#ccddee name=gate".to_string()));
    assert!(lines.contains(&"thing wisp 5 1 11 phase=10 pace=0.05".to_string()));
}

/// The place of a line of the yard's level.
fn line_of(start: &str) -> usize {
    let text = text();
    let found = text.lines().position(|line| line.starts_with(start));
    found.unwrap()
}

#[test]
fn the_light_and_the_fog_come_and_go() {
    let scratch = yard("fog", &text());
    drive_level(&scratch.0, PATH, Theme::light(), None, |driver| {
        driver.send(LevelMsg::Tool(Tool::Light));
        driver.send(LevelMsg::Setting(SettingMsg::HasLight(false)));
        driver.send(LevelMsg::Setting(SettingMsg::HasFog(true)));
        driver.write(LevelMsg::Setting(SettingMsg::Fog), 1, "5");
        driver.write(LevelMsg::Setting(SettingMsg::Near), 0, "25");
        driver.send(LevelMsg::Save);
    });
    let level = read(&scratch.0);
    assert_eq!(level.light(), None);
    // It does not end before it begins.
    assert_eq!(level.fog(), [10_000, 10_000]);
    assert_eq!(level.near(), 25_000);
}

#[test]
fn a_file_that_changed_is_read_again() {
    let scratch = yard("again", &text());
    let path = scratch.0.join(PATH);
    drive_level(&scratch.0, PATH, Theme::light(), None, move |driver| {
        let (before, _) = text().rsplit_once("thing walker").map_or_else(
            || panic!("the yard has a walker"),
            |(before, after)| (before.to_owned(), after.to_owned()),
        );
        fs::write(&path, &before).unwrap();
        driver.stage.emit(LevelWindowMsg::CheckFile);
        let count = |driver: &Hands<'_, '_>| driver.view(|view| view.level().placed.len());
        assert_eq!(count(driver), wanted().placed.len() - 1);
        // What is changed here stays, whatever another program writes.
        driver.send(LevelMsg::ShowLine(1 + line_of("put terrace")));
        driver.key(Key::DELETE, false);
        fs::write(&path, text()).unwrap();
        driver.stage.emit(LevelWindowMsg::CheckFile);
        assert_eq!(count(driver), wanted().placed.len() - 2);
        driver.send(LevelMsg::Save);
        assert!(driver.view(|view| view.has_unsaved_changes()));
        assert_eq!(fs::read_to_string(&path).unwrap(), text());
    });
}

#[test]
fn lamps_are_counted_for_what_the_other_levels_put() {
    // The code has this level too, but its file still puts what is taken away here.
    let gem = "near 40\nmesh gem models/gem.obj\nput gem 0 0 0\nthing gem 2 0 0\n";
    let has_lamps = |scratch: &Scratch, wanted: bool| {
        drive_level(&scratch.0, PATH, Theme::light(), None, move |driver| {
            driver.send(LevelMsg::ShowLine(3));
            driver.key(Key::DELETE, false);
            let budget = driver.view(|view| view.budget());
            assert!(budget.percent > 0, "the gem is seen");
            assert_eq!(budget.lamps.is_some(), wanted);
        });
    };
    let scratch = yard("lamps", gem);
    has_lamps(&scratch, false);
    let code = "let OTHER = level(\"levels/other.level\");\n";
    fs::write(scratch.0.join("src/other.rv"), code).unwrap();
    fs::write(scratch.0.join("levels/other.level"), gem).unwrap();
    has_lamps(&scratch, true);
}

/// Where a field is.
fn field(driver: &Hands<'_, '_>, msg: LevelMsg) -> (i32, i32) {
    let point = driver.view(|view| view.field_point(driver.stage.ui(), msg, 0));
    let (x, y) = point.unwrap();
    (x - 15, y)
}

/// Two crates, one behind the other.
const TWO: &str = "near 40\nmesh crate models/crate.mesh\nput crate 0 0 0\nput crate 0 0 5\n";

#[test]
fn keys_do_not_change_what_is_not_shown_as_chosen() {
    let scratch = yard("unseen", TWO);
    drive_level(&scratch.0, PATH, Theme::light(), None, |driver| {
        driver.send(LevelMsg::ShowLine(3));
        driver.key(Key::P, false);
        driver.key(Key::DELETE, false);
        driver.key(Key::PAGE_UP, false);
        assert!(!driver.view(|view| view.has_unsaved_changes()));
        // The button is still down on the first crate, with the second behind it.
        driver.send(LevelMsg::ShowLine(3));
        let (x, y) = driver.at([0.0, 1.0, 0.0]);
        let (button, modifiers) = (MouseButton::Left, Modifiers::NONE);
        driver.stage.inject(Event::MouseDown {
            x,
            y,
            button,
            modifiers,
        });
        driver.key(Key::DELETE, false);
        driver.send(LevelMsg::Save);
    });
    assert_eq!(lines(&read(&scratch.0)), ["put crate 0 0 5"]);
}

#[test]
fn arrows_choose_in_a_list_and_move_nothing_else() {
    let scratch = yard("list", TWO);
    let saves = |driver: &Hands<'_, '_>| {
        let level = driver.view(|view| view.level());
        lines(&level)[0].clone()
    };
    drive_level(&scratch.0, PATH, Theme::light(), None, move |driver| {
        driver.send(LevelMsg::ShowLine(3));
        let list = field(driver, LevelMsg::Placed(PlacedMsg::Presence(0)));
        driver.click(list);
        driver.key(Key::DOWN, false);
        assert_eq!(saves(driver), "put crate 0 0 0 ghost");
        driver.key(Key::ESCAPE, false);
        driver.key(Key::DOWN, false);
        assert_eq!(saves(driver), "put crate 0 0 0 hidden");
        // After a click on a row, one goes on with what is chosen.
        driver.click(list);
        driver.click((list.0, list.1 + 30));
        let chosen = saves(driver);
        assert_ne!(chosen, "put crate 0 0 0 hidden");
        driver.key(Key::PAGE_UP, false);
        assert_eq!(saves(driver), chosen.replace("0 0 0", "0 0.5 0"));
    });
}

#[test]
fn a_look_into_a_field_changes_nothing() {
    let level = "# Mine.\nlight 0.5 -0.8 0.4 #ffffff #000000\n";
    let scratch = yard("look", level);
    drive_level(&scratch.0, PATH, Theme::light(), None, |driver| {
        driver.send(LevelMsg::Tool(Tool::Light));
        let ground = driver.at([0.0, 0.0, 0.0]);
        for msg in [SettingMsg::Way, SettingMsg::Fog, SettingMsg::Near] {
            driver.click(field(driver, LevelMsg::Setting(msg)));
            driver.click(ground);
        }
        assert!(!driver.view(|view| view.has_unsaved_changes()));
        // An angle keeps the digits that its field does not show.
        driver.write(LevelMsg::Setting(SettingMsg::Way), 0, "51.34");
        driver.write(LevelMsg::Setting(SettingMsg::Way), 1, "20");
        driver.click(ground);
        let light = driver.view(|view| view.level().light()).unwrap();
        let [x, _, z] = light.way.map(f64::from);
        assert!((x.atan2(z).to_degrees() - 51.34).abs() < 0.04);
        // The first line is about the whole file.
        driver.send(LevelMsg::Setting(SettingMsg::HasLight(false)));
        driver.send(LevelMsg::Setting(SettingMsg::HasLight(true)));
        driver.send(LevelMsg::Save);
    });
    let text = fs::read_to_string(scratch.0.join(PATH)).unwrap();
    assert!(text.contains("# Mine.") && !text.contains("near"), "{text}");
}

#[test]
fn one_goes_on_typing_while_another_program_writes() {
    let scratch = yard("typing", TWO);
    let path = scratch.0.join(PATH);
    drive_level(&scratch.0, PATH, Theme::light(), None, move |driver| {
        driver.send(LevelMsg::ShowLine(3));
        driver.key(Key::RIGHT, false);
        fs::write(&path, "near 9\n").unwrap();
        driver.click(field(driver, LevelMsg::Placed(PlacedMsg::At)));
        driver.key(Key::END, false);
        for _ in 0..12 {
            driver.key(Key::BACK, false);
        }
        for letter in "12.75".chars() {
            driver.stage.inject(Event::Char(letter));
            driver.stage.emit(LevelWindowMsg::CheckFile);
        }
        driver.key(Key::RETURN, false);
        let level = driver.view(|view| view.level());
        assert_eq!(lines(&level)[0], "put crate 12.75 0 0");
    });
}

#[test]
fn a_level_whose_files_are_not_there_can_be_edited() {
    let level = "mesh lost models/lost.mesh\nmesh out ../../secret.mesh\nput lost 0 0 0\n\
                 put out 4 0 0\nthing nobody 0 0 4\n";
    let scratch = yard("lost", level);
    let shot = Some("level-lost.png".to_string());
    drive_level(&scratch.0, PATH, Theme::light(), shot, |driver| {
        driver.click(driver.at([0.0, 0.5, 0.0]));
        driver.key(Key::RIGHT, false);
        driver.key(Key::S, true);
    });
    assert_eq!(lines(&read(&scratch.0))[0], "put lost 0.5 0 0");
}

#[test]
fn pictures_of_the_yard() {
    for (theme, name) in [(Theme::light(), "light"), (Theme::dark(), "dark")] {
        let shot = |what: &str| Some(format!("level-{what}-{name}.png"));
        drive_level(&example(), PATH, theme, shot("open"), |driver| {
            driver.click(driver.at([10.0, 1.0, 10.0]));
        });
        drive_level(&example(), PATH, theme, shot("place"), |driver| {
            take(driver, "tree");
            point_at(driver, (700, 400));
        });
        drive_level(&example(), PATH, theme, shot("fog"), |driver| {
            driver.send(LevelMsg::Tool(Tool::Light));
            driver.send(LevelMsg::LookDown);
        });
        assert!(snapshot_path(&format!("level-fog-{name}.png")).exists());
    }
}
