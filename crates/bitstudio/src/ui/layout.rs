//! The widgets of the window and where they sit. Three layers share the space
//! under the toolbar: the workbench, the start page and the open form.

use super::chrome;
use super::custom::Canvas;
use super::debugger;
use super::game_view::GameView;
use super::msg::{Cmd, Msg};
use super::panels;
use rivet_project::Target;
use xui::arrange::Align;
use xui::arrange::{
    Build, Handle, Layout, LayoutExt, build, button, column, combo_box, dock_area, dock_panel,
    label, list, panel, row, split, stack, status_bar, tabs, toolbar, tree_view,
};
use xui::backend::Result;
use xui::icon::Lucide;
use xui::widget::{
    Button, ComboBox, DockArea, DockLength, DockSide, Fill, Label, ListView, Menu, Panel,
    PartWidth, StatusBar, Tabs, TreeView,
};
use xui::{Dip, Ui};

/// The widgets the application changes while it runs.
#[derive(Default)]
pub struct Widgets {
    /// The menu bar.
    pub menu: Handle<Menu<Msg>>,
    /// The target chooser of the toolbar.
    pub target: Handle<ComboBox<Msg>>,
    /// The page with the explorer, the editors and the game.
    pub workbench: Handle<Panel<Msg>>,
    /// The panels around the editors.
    pub dock: Handle<DockArea<Msg>>,
    /// The page shown without a project.
    pub start: Handle<Panel<Msg>>,
    /// The recent projects on the start page.
    pub recent: Handle<ListView<Msg>>,
    /// The dimmed layer behind a form.
    pub scrim: Handle<Canvas<Msg>>,
    /// The card a form is built in.
    pub form: Handle<Panel<Msg>>,
    /// The explorer.
    pub tree: Handle<TreeView<Msg>>,
    /// The editors, one page each.
    pub editors: Handle<Tabs<Msg>>,
    /// The frame around the editors, hidden while nothing is open.
    pub editor_area: Handle<Panel<Msg>>,
    /// The hint shown while no file is open.
    pub no_file: Handle<Panel<Msg>>,
    /// The problems and console tabs.
    pub bottom: Handle<Tabs<Msg>>,
    /// The problems.
    pub problems: Handle<ListView<Msg>>,
    /// The output.
    pub console: Handle<ListView<Msg>>,
    /// What the game takes of the consoles' memories.
    pub memory: Handle<ListView<Msg>>,
    /// The game's screen.
    pub game: Handle<GameView>,
    /// Frames and speed.
    pub game_status: Handle<Label<Msg>>,
    /// The pause button of the game pane.
    pub pause: Handle<Button<Msg>>,
    /// The status bar.
    pub status: Handle<StatusBar<Msg>>,
    /// The Debugger panel's.
    pub(super) debugger: debugger::Widgets,
}

/// The names of the targets in the toolbar's chooser, in [`Target::ALL`]'s
/// order.
pub fn target_names() -> [&'static str; 3] {
    Target::ALL.map(Target::title)
}

/// Creates the window's widgets.
pub fn mount(ui: &Ui<Msg>, widgets: &Widgets) -> Result<()> {
    ui.root(
        column().children((
            chrome::menus().bind(&widgets.menu).height(30),
            tool_row(widgets).fixed(40),
            stack()
                .children((
                    panel(workbench(widgets))
                        .plain()
                        .bind(&widgets.workbench)
                        .fill(1),
                    panel(start_page(widgets))
                        .plain()
                        .bind(&widgets.start)
                        .fill(1),
                    build(Canvas::scrim).bind(&widgets.scrim),
                    column()
                        .justify(Align::Center)
                        .align(Align::Center)
                        .child(panel(column()).bind(&widgets.form).width(480)),
                ))
                .fill(1),
            status_bar(&["", "", "", ""])
                .widths(&[
                    PartWidth::Fill(1),
                    PartWidth::Fixed(Dip(110.0)),
                    PartWidth::Fixed(Dip(120.0)),
                    PartWidth::Fixed(Dip(140.0)),
                ])
                .bind(&widgets.status),
        )),
    )
}

fn tool_row(widgets: &Widgets) -> Layout<Msg> {
    row().gap(8).padding(4).align(Align::Center).children((
        chrome::tools().fill(1),
        label("Target").width(44),
        combo_box(&target_names())
            .on_select(|i| Msg::Do(target_command(i)))
            .bind(&widgets.target)
            .width(150),
    ))
}

/// The command that chooses the target in row `index` of the chooser.
pub fn target_command(index: usize) -> Cmd {
    match Target::ALL.get(index) {
        Some(Target::MegaDrive) => Cmd::TargetMegaDrive,
        Some(Target::Snes) => Cmd::TargetSnes,
        _ => Cmd::TargetPc,
    }
}

fn workbench(widgets: &Widgets) -> Layout<Msg> {
    let center = split(editors(widgets), bottom(widgets))
        .stacked()
        .position(520)
        .min(120, 80)
        .fill(1);
    let explorer = dock_panel(panels::EXPLORER, "Explorer", explorer(widgets));
    let game = dock_panel(panels::GAME, "Game", game(widgets));
    let debugger = dock_panel(
        panels::DEBUGGER,
        "Debugger",
        debugger::panel(&widgets.debugger),
    );
    column().child(
        dock_area(column().child(center))
            .panel(explorer.size(210, 480))
            // Under the explorer, and most of that side while it is open.
            .panel(
                debugger
                    .size(350, 600)
                    .length(DockLength::Fill(3.0))
                    .closed(),
            )
            // Wide enough for a picture of twice its size.
            .panel(game.side(DockSide::Right).size(660, 560))
            .on_change(Msg::PanelsMoved)
            .bind(&widgets.dock)
            .fill(1),
    )
}

/// The small buttons above the explorer's tree.
fn file_buttons() -> Layout<Msg> {
    const BUTTONS: [(Lucide, &str, Cmd); 4] = [
        (Lucide::FilePlus, "New file", Cmd::NewFile),
        (Lucide::Image, "New picture", Cmd::NewPicture),
        (Lucide::Grid3x3, "New map", Cmd::NewMap),
        (Lucide::Trash2, "Delete", Cmd::Delete),
    ];
    let mut bar = toolbar();
    for (icon, tip, _) in BUTTONS {
        bar = bar.item(icon, tip);
    }
    let clicked = |i: usize| BUTTONS.get(i).map(|&(_, _, command)| Msg::Do(command));
    row().padding(4).child(
        bar.then(move |bar| bar.on_click(clicked))
            .height(28)
            .fill(1),
    )
}

fn explorer(widgets: &Widgets) -> Layout<Msg> {
    column().children((
        file_buttons(),
        tree_view()
            .on_select(Msg::TreeSelect)
            .on_activate(Msg::TreeActivate)
            .then(|tree| tree.on_toggle(|row, open| Some(Msg::TreeToggle(row, open))))
            .bind(&widgets.tree)
            .fill(1),
    ))
}

fn editors(widgets: &Widgets) -> Layout<Msg> {
    stack().children((
        panel(
            column().child(
                tabs()
                    .on_change(Msg::TabSelected)
                    .on_pull(Msg::TabPulled)
                    .on_middle_click(Msg::TabMiddleClicked)
                    .bind(&widgets.editors)
                    .fill(1),
            ),
        )
        .plain()
        .bind(&widgets.editor_area),
        panel(
            column()
                .justify(Align::Center)
                .align(Align::Center)
                .gap(8)
                .children((
                    label("No file is open"),
                    label("Double click a file in the explorer"),
                )),
        )
        .plain()
        .bind(&widgets.no_file),
    ))
}

fn bottom(widgets: &Widgets) -> Layout<Msg> {
    column().child(
        tabs()
            .page(
                "Problems",
                column().child(
                    list()
                        .column("Message", Fill)
                        .column("File", 150)
                        .column_right("Line", 60)
                        .on_select(Msg::Problem)
                        .on_activate(Msg::Problem)
                        .bind(&widgets.problems)
                        .fill(1),
                ),
            )
            .page(
                "Console",
                column().child(
                    list()
                        .column("Output", Fill)
                        .on_activate(Msg::ConsoleLine)
                        .bind(&widgets.console)
                        .fill(1),
                ),
            )
            .page(
                "Memory",
                column().child(
                    list()
                        .column("Memory", Fill)
                        .column_right("Used", 110)
                        .column_right("Of", 110)
                        .column_right("Full", 70)
                        .bind(&widgets.memory)
                        .fill(1),
                ),
            )
            .bind(&widgets.bottom)
            .fill(1),
    )
}

fn small(text: &str, command: Cmd) -> Build<Button<Msg>, Msg> {
    button(text).on_click(Msg::Do(command))
}

fn game(widgets: &Widgets) -> Layout<Msg> {
    column().children((
        build(GameView::new).bind(&widgets.game).fill(1),
        row().padding(4).gap(4).align(Align::Center).children((
            small("Pause", Cmd::Pause).bind(&widgets.pause),
            small("Step", Cmd::Step),
            small("Reset", Cmd::Reset),
            small("Screenshot", Cmd::Screenshot),
        )),
        row()
            .padding(4)
            .child(label("Not running").bind(&widgets.game_status).fill(1)),
    ))
}

fn start_page(widgets: &Widgets) -> Layout<Msg> {
    let content = column().gap(12).children((
        label("BitStudio").title(),
        label("Make games for PC, Mega Drive and Super Nintendo with Rivet."),
        row().gap(8).children((
            button("New project…")
                .on_click(Msg::Do(Cmd::NewProject))
                .primary(),
            button("Open project…").on_click(Msg::Do(Cmd::OpenProject)),
            button("Guide").on_click(Msg::Do(Cmd::Guide)),
        )),
        label("Recent projects").caption(),
        list()
            .column("Folder", Fill)
            .on_activate(Msg::OpenRecent)
            .bind(&widgets.recent)
            .height(220),
    ));
    column()
        .justify(Align::Center)
        .align(Align::Center)
        .child(content.max_width(560).width(560))
}
