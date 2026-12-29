//! The menu bar, the toolbar and the keyboard shortcuts.

use super::msg::{COMMANDS, Cmd, Msg};
use super::outside::PROGRAMS;
use xui::arrange::{Build, menu_bar, toolbar};
use xui::icon::Lucide;
use xui::message::{Key, Modifiers};
use xui::widget::{Menu, MenuId, MenuScope, Toolbar};

/// A button's command, icon, tooltip and label.
type Tool = (Cmd, Lucide, &'static str, Option<&'static str>);

/// The toolbar's buttons, left to right; `None` is a separator.
const TOOLS: [Option<Tool>; 12] = [
    Some((
        Cmd::NewProject,
        Lucide::FilePlus,
        "New project (Ctrl+N)",
        None,
    )),
    Some((
        Cmd::OpenProject,
        Lucide::FolderOpen,
        "Open project (Ctrl+O)",
        None,
    )),
    Some((Cmd::Save, Lucide::Save, "Save (Ctrl+S)", None)),
    Some((
        Cmd::SaveAll,
        Lucide::SaveAll,
        "Save all (Ctrl+Shift+S)",
        None,
    )),
    None,
    Some((Cmd::Run, Lucide::Play, "Build and run (F5)", Some("Run"))),
    Some((Cmd::Debug, Lucide::Bug, "Debug (Ctrl+F5)", Some("Debug"))),
    Some((Cmd::Stop, Lucide::Square, "Stop (Shift+F5)", Some("Stop"))),
    None,
    Some((Cmd::Build, Lucide::Package, "Build (F7)", Some("Build"))),
    Some((
        Cmd::BuildAll,
        Lucide::Layers,
        "Build every machine",
        Some("Build all"),
    )),
    Some((
        Cmd::Export,
        Lucide::Download,
        "Export a PC program",
        Some("Export"),
    )),
];

/// The toolbar.
pub fn tools() -> Build<Toolbar<Msg>, Msg> {
    let mut bar = toolbar();
    let mut commands = Vec::new();
    for tool in TOOLS {
        bar = match tool {
            Some((command, icon, tip, text)) => {
                commands.push(command);
                match text {
                    Some(text) => bar.item_with_text(icon, tip, text),
                    None => bar.item(icon, tip),
                }
            }
            None => bar.separator(),
        };
    }
    bar.then(move |bar| bar.on_click(move |index| commands.get(index).map(|&c| Msg::Do(c))))
}

/// The menu number of a command.
pub fn menu_id(command: Cmd) -> MenuId {
    let index = COMMANDS.iter().position(|c| *c == command);
    MenuId::new(index.unwrap_or_default() + 1)
}

fn item(menu: &mut MenuScope<'_>, command: Cmd, text: &str, icon: Option<Lucide>) {
    menu.item(menu_id(command), text);
    if let Some(icon) = icon {
        menu.icon(icon);
    }
}

/// The menu bar.
pub fn menus() -> Build<Menu<Msg>, Msg> {
    menu_bar(|bar| {
        bar.submenu(MenuId::new(100), "&File", file_menu);
        bar.submenu(MenuId::new(101), "&Edit", |m| {
            item(m, Cmd::Undo, "&Undo  (Ctrl+Z)", Some(Lucide::Undo2));
            item(m, Cmd::Redo, "&Redo  (Ctrl+Y)", Some(Lucide::Redo2));
            m.separator();
            item(m, Cmd::Cut, "Cu&t  (Ctrl+X)", Some(Lucide::Scissors));
            item(m, Cmd::Copy, "&Copy  (Ctrl+C)", Some(Lucide::Copy));
            item(
                m,
                Cmd::Paste,
                "&Paste  (Ctrl+V)",
                Some(Lucide::ClipboardPaste),
            );
            item(m, Cmd::SelectAll, "Select &all  (Ctrl+A)", None);
            item(
                m,
                Cmd::RenameSound,
                "Rena&me sound…  (F2)",
                Some(Lucide::Tag),
            );
            m.separator();
            item(m, Cmd::Find, "&Find…  (Ctrl+F)", None);
            item(m, Cmd::FindNext, "Find &next  (F3)", None);
            item(m, Cmd::Definition, "&Go to definition  (F12)", None);
        });
        bar.submenu(MenuId::new(102), "&Project", |m| {
            item(
                m,
                Cmd::ProjectSettings,
                "&Settings…",
                Some(Lucide::Settings),
            );
            if PROGRAMS {
                item(
                    m,
                    Cmd::Emulators,
                    "External &emulators…",
                    Some(Lucide::ExternalLink),
                );
                item(m, Cmd::OpenFolder, "&Open folder", Some(Lucide::Folder));
            } else {
                item(
                    m,
                    Cmd::OpenFolder,
                    "&Download project",
                    Some(Lucide::Download),
                );
            }
        });
        bar.submenu(MenuId::new(103), "&Build", |m| {
            item(m, Cmd::Build, "&Build  (F7)", Some(Lucide::Package));
            item(m, Cmd::BuildAll, "Build &all", Some(Lucide::Layers));
            item(m, Cmd::Export, "&Export PC program", Some(Lucide::Download));
            item(
                m,
                Cmd::ExportWeb,
                "Export &web page",
                Some(Lucide::AppWindow),
            );
            m.separator();
            item(m, Cmd::Memory, "&Memory use", None);
        });
        bar.submenu(MenuId::new(104), "&Run", run_menu);
        bar.submenu(MenuId::new(105), "&View", |m| {
            item(
                m,
                Cmd::SwitchFace,
                "Code or &sound  (F6)",
                Some(Lucide::Volume2),
            );
            item(m, Cmd::DetachTab, "D&etach tab", Some(Lucide::AppWindow));
            m.separator();
            m.check(menu_id(Cmd::ShowExplorer), "E&xplorer", true);
            m.check(menu_id(Cmd::ShowGame), "&Game", true);
            m.check(menu_id(Cmd::ShowDebugger), "De&bugger", false);
            item(m, Cmd::ResetPanels, "&Reset panels", None);
            m.separator();
            m.radio(menu_id(Cmd::Light), "&Light", false);
            m.radio(menu_id(Cmd::Dark), "&Dark", false);
        });
        bar.submenu(MenuId::new(106), "&Help", |m| {
            item(m, Cmd::Guide, "&Guide  (F1)", Some(Lucide::BookOpen));
            item(m, Cmd::About, "&About BitStudio", Some(Lucide::Info));
        });
    })
    .then(|menu| {
        menu.on_select(|id| {
            let command = COMMANDS.get(id_number(id)?.checked_sub(1)?)?;
            Some(Msg::Do(*command))
        })
    })
}

/// The number inside a [`MenuId`] made by [`menu_id`].
fn id_number(id: MenuId) -> Option<usize> {
    (0..=COMMANDS.len()).find(|&n| MenuId::new(n) == id)
}

fn file_menu(m: &mut MenuScope<'_>) {
    item(
        m,
        Cmd::NewProject,
        "New &project…  (Ctrl+N)",
        Some(Lucide::FilePlus),
    );
    item(
        m,
        Cmd::OpenProject,
        "&Open project…  (Ctrl+O)",
        Some(Lucide::FolderOpen),
    );
    #[cfg(target_arch = "wasm32")]
    item(m, Cmd::Upload, "&Upload project…", Some(Lucide::Upload));
    item(m, Cmd::CloseProject, "Close project", None);
    m.separator();
    item(m, Cmd::NewFile, "&New file…", Some(Lucide::File));
    item(m, Cmd::NewPicture, "New p&icture…", Some(Lucide::Image));
    item(m, Cmd::NewMap, "New &map…", Some(Lucide::Grid3x3));
    item(m, Cmd::NewLevel, "New le&vel…", Some(Lucide::Box));
    item(m, Cmd::NewMesh, "New mes&h…", Some(Lucide::Package));
    item(m, Cmd::OpenAsText, "Open as &text", None);
    item(m, Cmd::Rename, "Rena&me…", None);
    item(m, Cmd::Delete, "&Delete…", Some(Lucide::Trash2));
    m.separator();
    item(m, Cmd::Save, "&Save  (Ctrl+S)", Some(Lucide::Save));
    item(
        m,
        Cmd::SaveAll,
        "Save a&ll  (Ctrl+Shift+S)",
        Some(Lucide::SaveAll),
    );
    item(m, Cmd::CloseTab, "&Close tab  (Ctrl+W)", Some(Lucide::X));
    // A page is closed with its tab.
    if PROGRAMS {
        m.separator();
        item(m, Cmd::Exit, "E&xit", None);
    }
}

fn run_menu(m: &mut MenuScope<'_>) {
    item(m, Cmd::Run, "&Run  (F5)", Some(Lucide::Play));
    item(m, Cmd::Debug, "&Debug  (Ctrl+F5)", Some(Lucide::Bug));
    item(m, Cmd::Stop, "&Stop  (Shift+F5)", Some(Lucide::Square));
    item(m, Cmd::Pause, "&Pause / resume", Some(Lucide::Pause));
    item(m, Cmd::StepOver, "Step o&ver  (F10)", None);
    item(m, Cmd::StepInto, "Step &into  (F11)", None);
    item(m, Cmd::StepOut, "Step o&ut  (Shift+F11)", None);
    item(m, Cmd::Step, "Step one &frame", Some(Lucide::SkipForward));
    item(m, Cmd::Reset, "Rese&t", Some(Lucide::RefreshCw));
    item(m, Cmd::Screenshot, "Save s&creenshot", Some(Lucide::Image));
    let (emulator, icon) = match PROGRAMS {
        true => ("Open ROM in &external emulator", Lucide::ExternalLink),
        false => ("Do&wnload ROM", Lucide::Download),
    };
    item(m, Cmd::Emulator, emulator, Some(icon));
    m.separator();
    item(
        m,
        Cmd::ToggleBreakpoint,
        "Toggle &breakpoint  (F9)",
        Some(Lucide::CircleDot),
    );
    item(
        m,
        Cmd::BreakpointCondition,
        "Breakpoint co&ndition…  (Shift+F9)",
        None,
    );
    item(m, Cmd::RemoveBreakpoints, "Remove all breakpoints", None);
    m.separator();
    m.radio(menu_id(Cmd::TargetPc), "Target: PC", false);
    m.radio(menu_id(Cmd::TargetMegaDrive), "Target: Mega Drive", false);
    m.radio(menu_id(Cmd::TargetSnes), "Target: Super Nintendo", false);
    m.radio(menu_id(Cmd::TargetPs1), "Target: PlayStation", false);
    m.radio(menu_id(Cmd::TargetNintendo64), "Target: Nintendo 64", false);
    m.separator();
    item(
        m,
        Cmd::Listen,
        "Play or stop the s&ong  (F8)",
        Some(Lucide::Volume2),
    );
    m.check(menu_id(Cmd::Sound), "Sound", true);
}

/// The command of a shortcut key.
pub fn shortcut(key: Key, modifiers: Modifiers) -> Option<Cmd> {
    if modifiers.alt {
        return None;
    }
    let (ctrl, shift) = (modifiers.ctrl, modifiers.shift);
    Some(match (key, ctrl, shift) {
        (Key::S, true, false) => Cmd::Save,
        (Key::S, true, true) => Cmd::SaveAll,
        (Key::N, true, false) => Cmd::NewProject,
        (Key::O, true, false) => Cmd::OpenProject,
        (Key::W, true, false) => Cmd::CloseTab,
        (Key::F, true, false) => Cmd::Find,
        (Key::F1, false, false) => Cmd::Guide,
        (Key::F2, false, false) => Cmd::RenameSound,
        (Key::F3, false, false) => Cmd::FindNext,
        (Key::F5, false, false) => Cmd::Run,
        (Key::F5, true, false) => Cmd::Debug,
        // Windows gives F10 to the menu bar unless it is taken here.
        (Key::F10, false, false) => Cmd::StepOver,
        (Key::F11, false, false) => Cmd::StepInto,
        (Key::F11, false, true) => Cmd::StepOut,
        (Key::F5, false, true) => Cmd::Stop,
        (Key::F6, false, false) => Cmd::SwitchFace,
        (Key::F7, false, false) => Cmd::Build,
        (Key::F8, false, false) => Cmd::Listen,
        (Key::F9, false, false) => Cmd::ToggleBreakpoint,
        (Key::F9, false, true) => Cmd::BreakpointCondition,
        (Key::F12, false, false) => Cmd::Definition,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_numbers_find_their_commands_again() {
        for &command in COMMANDS {
            let number = id_number(menu_id(command)).unwrap();
            assert_eq!(COMMANDS[number - 1], command);
        }
    }

    #[test]
    fn shortcuts_leave_the_editor_its_keys() {
        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        };
        assert_eq!(shortcut(Key::S, ctrl), Some(Cmd::Save));
        assert_eq!(shortcut(Key::C, ctrl), None);
        assert_eq!(shortcut(Key::Z, ctrl), None);
        assert_eq!(shortcut(Key::UP, Modifiers::NONE), None);
    }
}
