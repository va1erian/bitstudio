//! What a review found: other writers of the files, open editor windows,
//! broken settings and builds that finish late.

use crate::common::{Driver, Fixture, drive, save};
use bitstudio::assets::{AssetEditors, AssetFile};
use bitstudio::ui::{Cmd, Msg};
use bitstudio_editors::{OnMove, Picture};
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use xui::message::Key;
use xui::{Theme, Ui};

fn row(d: &Driver, name: &str) -> usize {
    let files = d.state().files;
    files.iter().position(|f| f == name).unwrap()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn saving_one_closing_tab_leaves_the_others_unsaved() {
    let fixture = Fixture::new("close-one");
    let root = fixture.starter();
    std::fs::write(root.join("src/two.rv"), "// two\n").unwrap();
    let main = root.join("src/main.rv");
    let before = read(&main);
    let two = root.join("src/two.rv");
    let (_, state) = drive(Theme::light(), fixture.config(Some(&root)), |d: &Driver| {
        d.checked();
        d.type_text("//A");
        d.send(Msg::TreeActivate(row(d, "src/two.rv")));
        d.type_text("//B");
        d.send(Msg::Do(Cmd::CloseTab));
        d.send(Msg::FormButton(0));
    });
    assert_eq!(state.tabs, [("src/main.rv".to_owned(), true)]);
    assert_eq!(read(&main), before);
    assert!(read(&two).starts_with("//B"));
}

#[test]
fn a_file_changed_elsewhere_is_reloaded_or_asked_about() {
    let fixture = Fixture::new("external");
    let root = fixture.starter();
    let main = root.join("src/main.rv");
    let path = main.clone();
    drive(Theme::light(), fixture.config(Some(&root)), move |d| {
        d.checked();
        // Clean: the next check sees the new text, and so does the editor.
        std::fs::write(&path, "on start { nope(); }\n").unwrap();
        d.send(Msg::Do(Cmd::TargetSnes));
        d.until("the check", |s| !s.problems.is_empty() && !s.checking);
        // Dirty: saving asks, and Cancel writes nothing.
        d.type_text("//x\n");
        std::fs::write(&path, "// theirs\n").unwrap();
        d.shortcut(Key::S, true, false);
        assert_eq!(d.state().form.as_deref(), Some("Changed on disk"));
        d.key(Key::ESCAPE, true);
        assert_eq!(read(&path), "// theirs\n");
        d.send(Msg::Do(Cmd::Build));
        assert_eq!(d.state().form.as_deref(), Some("Changed on disk"));
        d.send(Msg::FormButton(0));
        assert!(read(&path).starts_with("//x\non start"), "overwritten");
        d.send(Msg::TreeActivate(row(d, "src/main.rv")));
        d.type_text("//y\n");
        std::fs::write(&path, "// theirs again\n").unwrap();
        d.shortcut(Key::S, true, false);
        assert_eq!(d.state().form.as_deref(), Some("Changed on disk"));
        d.send(Msg::FormButton(1));
        assert_eq!(d.state().tabs, [("src/main.rv".to_owned(), false)]);
        d.shortcut(Key::S, true, false);
        assert_eq!(read(&path), "// theirs again\n");
    });
}

#[test]
fn a_conflict_is_shown() {
    for (name, theme) in [("light", Theme::light()), ("dark", Theme::dark())] {
        let fixture = Fixture::new("conflict-shot");
        let root = fixture.starter();
        let main = root.join("src/main.rv");
        let (image, _) = drive(theme, fixture.config(Some(&root)), move |d| {
            d.checked();
            d.type_text("x");
            std::fs::write(&main, "// theirs\n").unwrap();
            d.shortcut(Key::S, true, false);
        });
        save(&image, &format!("conflict-{name}"));
    }
}

#[test]
fn a_broken_setting_keeps_the_rest_and_is_told() {
    let fixture = Fixture::new("broken-settings");
    let root = fixture.starter();
    let path = fixture.folder.path().join("settings.toml");
    let broken = "theme = \"blue\"\nsound = false\nrecent = ['C:/a']\n";
    std::fs::write(&path, broken).unwrap();
    let (image, state) = drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
    });
    save(&image, "broken-settings-light");
    assert_eq!(state.form.as_deref(), Some("Settings"));
    assert_eq!(read(&path.with_extension("toml.bad")), broken);
    let now = read(&path);
    assert!(
        now.contains("C:/a") && now.contains("sound = false"),
        "{now}"
    );
}

/// Editors with one window, which holds changes once `dirty` is set.
#[derive(Clone, Default)]
struct OneWindow {
    dirty: Rc<Cell<bool>>,
}

impl AssetEditors for OneWindow {
    fn show_picture(&mut self, _: &Ui<Msg>, _: &Picture, _: OnMove) -> Result<(), String> {
        Ok(())
    }

    fn open_window(&mut self, _: &Ui<Msg>, _: AssetFile) -> Result<(), String> {
        Ok(())
    }

    fn close_unsaved(&mut self) -> bool {
        self.dirty.get()
    }

    fn is_open(&self, path: &Path) -> bool {
        Path::new("gfx/ship.png").ends_with(path.file_name().unwrap()) || path.ends_with("gfx")
    }

    fn reload_assets(&mut self) {}
}

#[test]
fn editor_windows_are_asked_again_and_keep_their_files() {
    let fixture = Fixture::new("windows");
    let root = fixture.starter();
    let windows = OneWindow::default();
    let dirty = windows.dirty.clone();
    let mut config = fixture.config(Some(&root));
    config.editors = Box::new(windows);
    let folder = root.clone();
    drive(Theme::light(), config, move |d| {
        d.checked();
        for name in ["gfx/ship.png", "gfx"] {
            d.send(Msg::TreeSelect(row(d, name)));
            d.send(Msg::Do(Cmd::Rename));
            d.send(Msg::FieldText(0, "moved".to_owned()));
            d.send(Msg::FormButton(0));
            assert_eq!(d.state().form.as_deref(), Some("Rename"), "{name}");
            d.key(Key::ESCAPE, true);
        }
        d.send(Msg::TreeSelect(row(d, "gfx/ship.png")));
        d.send(Msg::Do(Cmd::Delete));
        d.send(Msg::FormButton(0));
        assert!(folder.join("gfx/ship.png").is_file());
        d.key(Key::ESCAPE, true);

        d.send(Msg::TreeActivate(row(d, "src/main.rv")));
        d.type_text("x");
        d.send(Msg::Do(Cmd::CloseProject));
        assert_eq!(d.state().form.as_deref(), Some("Unsaved changes"));
        // A picture changes while the question is open.
        dirty.set(true);
        d.send(Msg::FormButton(1));
        assert_eq!(d.state().project.as_deref(), Some("Star catcher"));
    });
}

#[test]
fn stop_cancels_a_run_and_a_form_keeps_the_keyboard() {
    let fixture = Fixture::new("late-build");
    let root = fixture.starter();
    let source = "system s {\n if pad.pressed.a { log(42); }\n}\n";
    std::fs::write(root.join("src/main.rv"), source).unwrap();
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.send(Msg::Do(Cmd::Run));
        d.send(Msg::Do(Cmd::Stop));
        d.until("the build", |s| !s.building);
        assert_eq!(d.state().frames, None);
        d.send(Msg::Do(Cmd::Run));
        d.send(Msg::Do(Cmd::NewFile));
        d.until("frames", |s| s.frames.is_some_and(|f| f > 2));
        d.key(Key::Z, true);
        d.until("more", |s| s.frames.is_some_and(|f| f > 20));
        assert!(!d.state().console.contains(&"42".to_owned()));
        assert_eq!(d.state().form.as_deref(), Some("New file"));
    });
}

#[test]
fn the_emulator_of_the_built_machine_is_used() {
    let fixture = Fixture::new("late-emulator");
    let root = fixture.starter();
    let mut store = fixture.store();
    let mut settings = store.load().0;
    for target in ["md", "snes"] {
        let line = format!("no-such-emulator-{target} {{rom}}");
        settings.emulators.insert(target.into(), line);
    }
    settings.target = "md".into();
    store.save(&settings).unwrap();
    let (_, state) = drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        // The target is changed and a form opened while it is being built. With
        // a form open the failure to start goes to the console.
        d.at_once([
            Msg::Do(Cmd::Emulator),
            Msg::Do(Cmd::TargetSnes),
            Msg::Do(Cmd::About),
        ]);
        d.until("the build", |s| !s.building);
    });
    let told = state.console.iter().any(|l| l.contains("emulator-md"));
    assert!(told, "{:?}", state.console);
}

#[test]
fn the_settings_form_leaves_an_edited_manifest_alone_and_keeps_comments() {
    let fixture = Fixture::new("manifest-tab");
    let root = fixture.starter();
    let manifest = root.join("rivet.toml");
    let text = read(&manifest);
    std::fs::write(&manifest, format!("# my notes\n{text}")).unwrap();
    let path = manifest.clone();
    drive(Theme::light(), fixture.config(Some(&root)), move |d| {
        d.checked();
        d.send(Msg::TreeActivate(row(d, "rivet.toml")));
        d.type_text("# x\n");
        d.send(Msg::Do(Cmd::ProjectSettings));
        assert_eq!(d.state().form.as_deref(), Some("Project settings"));
        // Only a message: nothing to fill in.
        d.send(Msg::FieldText(1, "Someone".into()));
        d.send(Msg::FormButton(0));
        assert!(!read(&path).contains("Someone"));
        d.send(Msg::Do(Cmd::Save));
        d.send(Msg::Do(Cmd::ProjectSettings));
        d.send(Msg::FieldText(1, "Someone".into()));
        d.send(Msg::FormButton(0));
        let written = read(&path);
        for part in ["# x", "# my notes", "Someone"] {
            assert!(written.contains(part), "{written}");
        }
        // The clean tab took the new text up: saving again keeps it.
        assert!(d.state().tabs.iter().all(|(_, dirty)| !dirty));
        d.send(Msg::Do(Cmd::SaveAll));
        assert_eq!(read(&path), written);
    });
}

#[test]
fn pasted_line_ends_are_the_files_own() {
    let fixture = Fixture::new("paste");
    let root = fixture.starter();
    std::fs::write(root.join("from.txt"), "a\r\r\nb\r\r\n").unwrap();
    std::fs::write(root.join("into.txt"), "x\r\ny\r\n").unwrap();
    let into = root.join("into.txt");
    drive(Theme::light(), fixture.config(Some(&root)), move |d| {
        d.checked();
        d.send(Msg::TreeActivate(row(d, "from.txt")));
        d.send(Msg::Do(Cmd::SelectAll));
        d.send(Msg::Do(Cmd::Copy));
        d.send(Msg::TreeActivate(row(d, "into.txt")));
        d.send(Msg::Do(Cmd::Paste));
        d.send(Msg::Do(Cmd::Save));
        let text = read(&into);
        assert!(
            text.starts_with("a\r\n") && !text.contains("\r\r"),
            "{text:?}"
        );
    });
}

#[test]
fn a_screenshot_is_named_after_the_running_machine() {
    let fixture = Fixture::new("shot-name");
    let root = fixture.starter();
    let folder = root.join("build/screenshots");
    drive(Theme::light(), fixture.config(Some(&root)), |d| {
        d.checked();
        d.send(Msg::Do(Cmd::Run));
        d.until("frames", |s| s.frames.is_some_and(|f| f > 2));
        d.send(Msg::Do(Cmd::TargetSnes));
        d.send(Msg::Do(Cmd::Screenshot));
        d.until("the picture", |s| {
            s.console.iter().any(|l| l.starts_with("Saved "))
        });
    });
    let names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names[0].contains("-pc-"), "{names:?}");
}
