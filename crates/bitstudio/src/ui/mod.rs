//! The window: its widgets, its state and what each message does.

mod breakpoints;
mod center;
mod chrome;
mod clipboard;
mod custom;
mod debugger;
mod documents;
#[cfg(any(test, target_arch = "wasm32"))]
mod enlarged;
mod explorer;
mod form;
mod game_view;
mod guide;
mod jumping;
mod layout;
mod msg;
#[cfg_attr(target_arch = "wasm32", path = "outside/web.rs")]
#[cfg_attr(not(target_arch = "wasm32"), path = "outside/desktop.rs")]
mod outside;
mod panels;
mod pictures;
mod pointing;
mod problems;
mod projects;
mod running;
mod saving;
mod settings_forms;
mod sound;
mod state;
mod tab;
mod targets;
mod wave;

pub use clipboard::Clipboard;
pub use debugger::DebuggerMsg;
pub use guide::{GuideMsg, GuideNews};
pub use msg::{Cmd, Msg, Purpose};
pub use state::{Config, Studio};

use crate::model::settings::ThemeChoice;
use rivet_pc::debug::Go;
use sound::Faces;
use xui::widget::HasText;
use xui::{App, Theme, Ui};

impl App for Studio {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ui: &mut Ui<Msg>) {
        match msg {
            Msg::Do(command) => self.command(command, ui),
            Msg::Open(path) => self.ask_to_open(path, ui),
            Msg::OpenRecent(row) => {
                if let Some(path) = self.settings.recent.get(row).cloned() {
                    self.ask_to_open(path, ui);
                }
            }
            Msg::TreeSelect(row) => self.select_entry(row),
            Msg::TreeActivate(row) => self.activate_entry(row, ui),
            Msg::TreeToggle(row, open) => self.toggle_folder(row, open),
            Msg::TabSelected(_) => self.tab_changed(),
            Msg::TabPulled(index) => self.tab_pulled(index),
            Msg::TabMiddleClicked(index) => self.ask_to_close_tab(index, ui),
            Msg::PanelsMoved => self.panels_moved(),
            Msg::DividerMoved => self.widgets.center.get().keep_below(),
            Msg::Guide(message) => self.guide_message(message),
            Msg::GuideNews(news) => self.guide_news(news),
            Msg::Edited(id) => self.edited(id),
            Msg::GutterClicked(id, line) => self.gutter_clicked(id, line),
            Msg::SymbolClicked(id, offset) => self.follow_name(id, offset),
            Msg::SymbolMenu(id, offset, at) => self.offer_name(id, offset, at),
            Msg::SymbolMenuChosen => self.follow_pointed(),
            Msg::PictureChanged(id) => self.picture_changed(id),
            Msg::PictureClosed(id) => self.picture_closed(id),
            Msg::PicturesMoved => self.pictures_moved(ui),
            Msg::Tick => self.tick(),
            Msg::Debugger(message) => self.debugger_message(message),
            Msg::Checked(result) => self.checked(*result),
            Msg::Measured(measured) => self.measured(measured),
            Msg::Built(outcome) => self.built(*outcome, ui),
            Msg::Problem(row) => self.go_to_problem(row, ui),
            Msg::ConsoleLine(row) => self.go_to_console_line(row, ui),
            Msg::FieldText(field, value) => self.field_text(field, value),
            Msg::FieldChoice(field, choice) => self.field_choice(field, choice),
            Msg::FormButton(button) => self.form_button(button, ui),
            Msg::Game(run, signal) => self.game_signal(run, signal),
            Msg::PadKey(key, down) => self.pad_key(key, down),
            Msg::PadsReleased => self.release_pads(),
            Msg::FocusGame => self.widgets.game.get().focus(),
            Msg::Face(sound) => self.show_face(sound),
            Msg::Sound(message) => self.sound_message(message),
            Msg::SoundNews => self.sound_news(),
            Msg::Wave(id, message) => self.wave_message(id, message),
            Msg::WaveNews => self.wave_news(),
            Msg::AssetSaved => self.asset_saved(),
            Msg::Notice(text) => {
                self.open_form(form::Form::message("Settings", &text), ui);
            }
        }
        self.publish();
    }
}

impl Studio {
    fn command(&mut self, command: Cmd, ui: &mut Ui<Msg>) {
        // The menu bar stays usable over a form: choosing a command drops it.
        if self.form.take().is_some() {
            self.show_form(false);
        }
        match command {
            Cmd::Find => self.find_form(ui),
            Cmd::FindNext => self.find_next(ui),
            Cmd::Definition => self.go_to_definition(),
            Cmd::NewProject => self.new_project_form(ui),
            Cmd::OpenProject => self.open_dialog.open(),
            #[cfg(target_arch = "wasm32")]
            Cmd::Upload => {
                if let Err(problem) = outside::upload(ui) {
                    self.open_form(form::Form::message("Upload project", &problem), ui);
                }
            }
            Cmd::CloseProject => self.ask_to_close_project(ui),
            Cmd::NewFile => self.new_file_form(ui),
            Cmd::NewPicture => self.new_picture_form(ui),
            Cmd::NewMap => self.new_map_form(ui),
            Cmd::NewLevel => self.new_level_form(ui),
            Cmd::NewMesh => self.new_mesh_form(ui),
            Cmd::OpenAsText => self.open_as_text(),
            Cmd::Rename => self.rename_form(ui),
            Cmd::Delete => self.delete_form(ui),
            Cmd::Save => {
                self.save_current(ui);
            }
            Cmd::SaveAll => {
                self.save_all(ui);
            }
            Cmd::CloseTab => {
                if let Some(index) = self.current_index() {
                    self.ask_to_close_tab(index, ui);
                }
            }
            Cmd::DetachTab => self.detach_tab(),
            Cmd::Exit => self.ask_to_exit(ui),
            Cmd::Undo | Cmd::Redo | Cmd::Cut | Cmd::Copy | Cmd::Paste | Cmd::SelectAll => {
                self.edit_command(command);
            }
            Cmd::ProjectSettings => self.settings_form(ui),
            Cmd::Emulators => self.emulators_form(ui),
            Cmd::OpenFolder => self.open_folder(ui),
            Cmd::Build | Cmd::BuildAll => self.build_games(command == Cmd::BuildAll, ui),
            Cmd::Export => self.export_program(ui),
            Cmd::ExportWeb => self.export_web_page(ui),
            Cmd::Memory => self.widgets.bottom.get().select(2),
            Cmd::Run if self.debug_stopped() => self.debug_go(Go::Continue),
            Cmd::Run => self.run_game(ui),
            Cmd::Debug => self.debug_game(),
            Cmd::Continue => self.debug_go(Go::Continue),
            Cmd::Break => self.debug_go(Go::Pause),
            Cmd::StepOver => self.debug_go(Go::Over),
            Cmd::StepInto => self.debug_go(Go::Into),
            Cmd::StepOut => self.debug_go(Go::Out),
            Cmd::Stop => self.stop_game(),
            // While debugging, the game's own buttons order the debugger.
            Cmd::Pause if self.debug_stopped() => self.debug_go(Go::Continue),
            Cmd::Pause if self.debugging() => self.debug_go(Go::Pause),
            Cmd::Pause => self.pause_game(),
            Cmd::Step if self.debugging() => self.debug_frame(),
            Cmd::Step => self.step_game(),
            Cmd::Reset => self.reset_game(),
            Cmd::Screenshot => self.screenshot(),
            Cmd::Emulator => self.external_emulator(ui),
            Cmd::TargetPc
            | Cmd::TargetMegaDrive
            | Cmd::TargetSnes
            | Cmd::TargetPs1
            | Cmd::TargetNintendo64 => {
                self.choose_target(command);
            }
            Cmd::Light => self.choose_theme(ThemeChoice::Light, ui),
            Cmd::Dark => self.choose_theme(ThemeChoice::Dark, ui),
            Cmd::Sound => {
                self.settings.sound = !self.settings.sound;
                self.keep_settings();
            }
            Cmd::SwitchFace => self.switch_face(),
            Cmd::Listen => self.sound_message(bitstudio_sound::SoundMsg::Play),
            Cmd::RenameSound => self.ask_about_sound(bitstudio_sound::Question::Name),
            Cmd::ShowExplorer => self.toggle_panel(panels::EXPLORER),
            Cmd::ShowGame => self.toggle_panel(panels::GAME),
            Cmd::ShowDebugger => self.toggle_panel(panels::DEBUGGER),
            Cmd::ResetPanels => self.reset_panels(),
            Cmd::Guide => self.open_guide(),
            Cmd::ToggleBreakpoint => self.toggle_breakpoint(),
            Cmd::BreakpointCondition => self.condition_form(ui),
            Cmd::RemoveBreakpoints => self.remove_breakpoints(),
            Cmd::About => self.open_form(
                form::Form::message(
                    "BitStudio",
                    &format!(
                        "Version {}\nAn IDE for Rivet, a small language for 2D games on PC, \
                         Mega Drive and Super Nintendo.",
                        env!("CARGO_PKG_VERSION")
                    ),
                ),
                ui,
            ),
        }
    }

    fn choose_theme(&mut self, choice: ThemeChoice, ui: &mut Ui<Msg>) {
        self.settings.theme = choice;
        match choice {
            ThemeChoice::Light => ui.set_theme(Theme::light()),
            ThemeChoice::Dark => ui.set_theme(Theme::dark()),
            ThemeChoice::System => {}
        }
        self.guide.set_theme(ui.theme());
        self.sync_menu(ui);
        self.keep_settings();
    }

    /// The periodic work: checking after a pause in typing, and the caret's
    /// position.
    fn tick(&mut self) {
        if self.debounce.fire(rivet_files::time::Instant::now()) {
            self.request_check();
        }
        self.show_caret();
    }

    pub(super) fn show_caret(&self) {
        let tab = self.current_tab();
        let sounds = tab.and_then(|tab| tab.text()?.faces.as_ref());
        let editor = tab
            .filter(|_| !sounds.is_some_and(Faces::open))
            .and_then(|tab| tab.editor());
        let text = editor.map_or(String::new(), |editor| {
            let (line, column) = editor.get().caret_line_col();
            format!("Ln {}, Col {}", line + 1, column + 1)
        });
        let status = self.widgets.status.get();
        if status.text(1).is_none_or(|old| old != text) {
            status.set_text(1, &text);
        }
    }

    /// Writes `text` in the first part of the status bar.
    fn say(&self, text: &str) {
        self.widgets.status.get().set_text(0, text);
    }

    fn set_game_status(&self, text: &str) {
        self.widgets.game_status.get().set_text(text);
    }
}
