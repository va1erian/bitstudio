//! The application's messages.

use super::debugger::DebuggerMsg;
use super::guide::{GuideMsg, GuideNews};
use crate::game::Signal;
use crate::jobs::{BuildOutcome, CheckResult, Measured};
use bitstudio_sound::{SoundMsg, WaveMsg};
use rivet_machine::keys::Key;
use std::path::PathBuf;
use xui::geometry::Point;

/// What menus, buttons and shortcuts do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Start a new project.
    NewProject,
    /// Pick a project to open.
    OpenProject,
    /// Take a project from the user's computer into the page.
    #[cfg(target_arch = "wasm32")]
    Upload,
    /// Return to the start page.
    CloseProject,
    /// New text file.
    NewFile,
    /// New picture.
    NewPicture,
    /// New map.
    NewMap,
    /// New level of a 3D project.
    NewLevel,
    /// New mesh of a 3D project.
    NewMesh,
    /// Open the file selected in the explorer in the code editor.
    OpenAsText,
    /// Rename the file selected in the explorer.
    Rename,
    /// Delete the file selected in the explorer.
    Delete,
    /// Save the current file.
    Save,
    /// Save every changed file.
    SaveAll,
    /// Close the current tab.
    CloseTab,
    /// Move the current tab's picture, or the guide, to a window of its own.
    DetachTab,
    /// Quit.
    Exit,
    /// Undo in the current editor.
    Undo,
    /// Redo in the current editor.
    Redo,
    /// Cut in the current editor.
    Cut,
    /// Copy in the current editor.
    Copy,
    /// Paste in the current editor.
    Paste,
    /// Select all in the current editor.
    SelectAll,
    /// Find text in the current editor.
    Find,
    /// Find the same text again.
    FindNext,
    /// Go to where the word at the caret is declared or explained.
    Definition,
    /// Edit the project's settings.
    ProjectSettings,
    /// Set the external emulators.
    Emulators,
    /// Show the project's folder in the file manager, or download it from a page.
    OpenFolder,
    /// Build the chosen machine.
    Build,
    /// Build every machine.
    BuildAll,
    /// Make a PC program.
    Export,
    /// Make a web page.
    ExportWeb,
    /// Show what the game takes of the consoles' memories.
    Memory,
    /// Build and run.
    Run,
    /// Stop the game.
    Stop,
    /// Pause or resume.
    Pause,
    /// Run one frame.
    Step,
    /// Start the game again.
    Reset,
    /// Save the game's picture.
    Screenshot,
    /// Open the built ROM in another emulator, or download it from a page.
    Emulator,
    /// Run for PC.
    TargetPc,
    /// Run for Mega Drive.
    TargetMegaDrive,
    /// Run for Super Nintendo.
    TargetSnes,
    /// Run for PlayStation.
    TargetPs1,
    /// Run for Nintendo 64.
    TargetNintendo64,
    /// Light theme.
    Light,
    /// Dark theme.
    Dark,
    /// Turn the game's sound on or off.
    Sound,
    /// Show the current source as text or its sounds.
    SwitchFace,
    /// Play or stop the chosen song or effect.
    Listen,
    /// Give what is chosen on the Sound face another name.
    RenameSound,
    /// Open or close the explorer.
    ShowExplorer,
    /// Open or close the game's panel.
    ShowGame,
    /// Put the panels back where they were at first.
    ResetPanels,
    /// Open the guide.
    Guide,
    /// About the program.
    About,
    /// Make or remove a breakpoint on the caret's line.
    ToggleBreakpoint,
    /// Say when the breakpoint on the caret's line stops.
    BreakpointCondition,
    /// Remove every breakpoint.
    RemoveBreakpoints,
    /// Build the PC game and run it under the debugger.
    Debug,
    /// Let a stopped game go on.
    Continue,
    /// Stop a debugged game where it is.
    Break,
    /// Step to the next line.
    StepOver,
    /// Step, into a function too.
    StepInto,
    /// Run until the function is done.
    StepOut,
    /// Open or close the debugger's panel.
    ShowDebugger,
}

/// Every command, so that a menu's number can be turned back into one.
pub const COMMANDS: &[Cmd] = &[
    Cmd::NewProject,
    Cmd::OpenProject,
    #[cfg(target_arch = "wasm32")]
    Cmd::Upload,
    Cmd::CloseProject,
    Cmd::NewFile,
    Cmd::NewPicture,
    Cmd::NewMap,
    Cmd::NewLevel,
    Cmd::NewMesh,
    Cmd::OpenAsText,
    Cmd::Rename,
    Cmd::Delete,
    Cmd::Save,
    Cmd::SaveAll,
    Cmd::CloseTab,
    Cmd::DetachTab,
    Cmd::Exit,
    Cmd::Undo,
    Cmd::Redo,
    Cmd::Cut,
    Cmd::Copy,
    Cmd::Paste,
    Cmd::SelectAll,
    Cmd::Find,
    Cmd::FindNext,
    Cmd::Definition,
    Cmd::ProjectSettings,
    Cmd::Emulators,
    Cmd::OpenFolder,
    Cmd::Build,
    Cmd::BuildAll,
    Cmd::Export,
    Cmd::ExportWeb,
    Cmd::Memory,
    Cmd::Run,
    Cmd::Stop,
    Cmd::Pause,
    Cmd::Step,
    Cmd::Reset,
    Cmd::Screenshot,
    Cmd::Emulator,
    Cmd::TargetPc,
    Cmd::TargetMegaDrive,
    Cmd::TargetSnes,
    Cmd::TargetPs1,
    Cmd::TargetNintendo64,
    Cmd::Light,
    Cmd::Dark,
    Cmd::Sound,
    Cmd::SwitchFace,
    Cmd::Listen,
    Cmd::RenameSound,
    Cmd::ShowExplorer,
    Cmd::ShowGame,
    Cmd::ResetPanels,
    Cmd::Guide,
    Cmd::About,
    Cmd::ToggleBreakpoint,
    Cmd::BreakpointCondition,
    Cmd::RemoveBreakpoints,
    Cmd::Debug,
    Cmd::Continue,
    Cmd::Break,
    Cmd::StepOver,
    Cmd::StepInto,
    Cmd::StepOut,
    Cmd::ShowDebugger,
];

/// What a build is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Only to see that it builds, or to export.
    Build,
    /// To run it in the game view.
    Run,
    /// To run it under the debugger.
    Debug,
    /// To open it in another emulator.
    Emulator,
}

/// Everything that can happen.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A menu, button or shortcut.
    Do(Cmd),
    /// Open the project at a folder or manifest.
    Open(PathBuf),
    /// Open the recent project in a row of the start page.
    OpenRecent(usize),
    /// A row of the explorer was selected.
    TreeSelect(usize),
    /// A row of the explorer was double clicked.
    TreeActivate(usize),
    /// A folder of the explorer was opened or closed.
    TreeToggle(usize, bool),
    /// A tab was selected.
    TabSelected(usize),
    /// A tab was clicked with the middle button.
    TabMiddleClicked(usize),
    /// The user moved, resized or closed a panel.
    PanelsMoved,
    /// The user moved the divider under the editors.
    DividerMoved,
    /// Something was clicked in the guide.
    Guide(GuideMsg),
    /// The guide's own window has something to say.
    GuideNews(GuideNews),
    /// A tab was dragged out of the strip.
    TabPulled(usize),
    /// The picture in the tab with this number got or lost unsaved changes.
    PictureChanged(u64),
    /// The picture editor in the tab with this number closed itself.
    PictureClosed(u64),
    /// Pictures wait to be shown in a window or a tab instead.
    PicturesMoved,
    /// The text in the editor with this number changed.
    Edited(u64),
    /// The margin of the editor with this number was clicked beside this line,
    /// counting from 0.
    GutterClicked(u64, usize),
    /// A name was Ctrl+clicked in the editor with this number, starting at this
    /// character.
    SymbolClicked(u64, usize),
    /// The same for a right click, with the pointer's place in that editor.
    SymbolMenu(u64, usize, Point),
    /// "Go to definition" was chosen in the menu of a name.
    SymbolMenuChosen,
    /// Time passed.
    Tick,
    /// A check finished.
    Checked(Box<CheckResult>),
    /// What the game takes of the consoles' memories is known.
    Measured(Measured),
    /// A build finished.
    Built(Box<BuildOutcome>),
    /// A row of the problems list was chosen.
    Problem(usize),
    /// A row of the console was double clicked.
    ConsoleLine(usize),
    /// The text of a field of the open form changed.
    FieldText(usize, String),
    /// The choice of a field of the open form changed.
    FieldChoice(usize, usize),
    /// A button of the open form: the accept button is 0.
    FormButton(usize),
    /// News from the game with this number.
    Game(u64, Signal),
    /// A key of a pad went down or up in the game view.
    PadKey(Key, bool),
    /// The game view lost the keyboard.
    PadsReleased,
    /// The game view was clicked.
    FocusGame,
    /// Something the user has to be told.
    Notice(String),
    /// Show the current source as text (false) or its sounds.
    Face(bool),
    /// Something was done on a Sound face.
    Sound(SoundMsg),
    /// The preview of a song or an effect has news.
    SoundNews,
    /// Something was done in the previewer of the WAV file in the tab with this
    /// number.
    Wave(u64, WaveMsg),
    /// The recording that plays has come further.
    WaveNews,
    /// A picture or map editor wrote its file.
    AssetSaved,
    /// Something was done on the Debugger panel.
    Debugger(DebuggerMsg),
}
