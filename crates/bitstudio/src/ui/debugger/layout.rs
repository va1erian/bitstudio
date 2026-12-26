//! The widgets of the Debugger panel.

use super::DebuggerMsg;
use crate::ui::msg::{Cmd, Msg};
use xui::arrange::{
    Build, Handle, Layout, LayoutExt, button, checkbox, column, edit, label, list, panel as card,
    row, tabs, tree_view,
};
use xui::backend::WidgetId;
use xui::widget::{Button, CheckBox, Edit, Fill, HasText, Label, ListView, Panel, TreeView};

/// How many lines the state of the game has.
pub(super) const STATE_LINES: usize = 4;

/// The widgets the panel changes.
#[derive(Default)]
pub(in crate::ui) struct Widgets {
    /// Continue, then the steps.
    pub(super) go: [Handle<Button<Msg>>; 5],
    pub(super) pause: Handle<Button<Msg>>,
    pub(super) state: [Handle<Label<Msg>>; STATE_LINES],
    pub(super) calls: Handle<ListView<Msg>>,
    pub(super) variables: Handle<TreeView<Msg>>,
    pub(in crate::ui) watch_input: Handle<Edit<Msg>>,
    pub(super) problem: Handle<Label<Msg>>,
    pub(super) watches: Handle<TreeView<Msg>>,
    pub(super) filter: Handle<Panel<Msg>>,
    pub(super) entities: Handle<TreeView<Msg>>,
    pub(super) systems: Handle<ListView<Msg>>,
    pub(super) system_box: Handle<CheckBox<Msg>>,
}

impl Widgets {
    /// Empties the watch input.
    pub(super) fn clear_input(&self) {
        self.watch_input.get().set_text("");
    }

    /// Whether `id` is a widget of the panel that takes the keyboard.
    pub(super) fn holds(&self, id: WidgetId) -> bool {
        [
            self.calls.get().id(),
            self.variables.get().id(),
            self.watch_input.get().id(),
            self.watches.get().id(),
            self.entities.get().id(),
            self.systems.get().id(),
        ]
        .contains(&id)
    }
}

fn message(message: DebuggerMsg) -> Msg {
    Msg::Debugger(message)
}

fn command(text: &str, command: Cmd, handle: &Handle<Button<Msg>>) -> Build<Button<Msg>, Msg> {
    button(text).on_click(Msg::Do(command)).bind(handle)
}

fn buttons(widgets: &Widgets) -> Layout<Msg> {
    let [go, over, into, out, frame] = &widgets.go;
    column().gap(4).children((
        row().gap(4).children((
            command("Continue", Cmd::Continue, go).fill(1),
            command("Pause", Cmd::Break, &widgets.pause).fill(1),
            command("Step over", Cmd::StepOver, over).fill(1),
        )),
        row().gap(4).children((
            command("Step into", Cmd::StepInto, into).fill(1),
            command("Step out", Cmd::StepOut, out).fill(1),
            command("Step frame", Cmd::Step, frame).fill(1),
        )),
    ))
}

fn state(widgets: &Widgets) -> Layout<Msg> {
    let [first, rest @ ..] = &widgets.state;
    let mut lines = vec![label("Not debugging").bind(first).height(16)];
    lines.extend(rest.iter().map(|line| label("").bind(line).height(16)));
    column().children(lines)
}

fn variables(widgets: &Widgets) -> Layout<Msg> {
    column().gap(4).children((
        list()
            .column("Call", Fill)
            .column("Line", 130)
            .on_select(|row| message(DebuggerMsg::CallChosen(row)))
            .bind(&widgets.calls)
            .height(116),
        tree_view()
            .then(|tree| {
                tree.on_toggle(|row, open| Some(message(DebuggerMsg::VariableToggled(row, open))))
            })
            .bind(&widgets.variables)
            .fill(1),
    ))
}

fn watches(widgets: &Widgets) -> Layout<Msg> {
    column().gap(4).children((
        row().gap(4).children((
            edit()
                .placeholder("score, #5[Pos].x, …")
                .on_change(|text| message(DebuggerMsg::WatchTyped(text)))
                .bind(&widgets.watch_input)
                .fill(1),
            button("Add").on_click(message(DebuggerMsg::WatchAdd)),
        )),
        label("").bind(&widgets.problem).height(16),
        label("Tick a watch: stop when it changes").height(16),
        tree_view()
            .then(|tree| {
                tree.checkboxes(true).on_check(|row, state| {
                    let on = state == xui::widget::CheckState::Checked;
                    Some(message(DebuggerMsg::WatchTicked(row, on)))
                })
            })
            .bind(&widgets.watches)
            .fill(1),
        row().gap(4).children((
            button("Remove")
                .on_click(message(DebuggerMsg::WatchRemove))
                .fill(1),
            button("Remove all")
                .on_click(message(DebuggerMsg::WatchRemoveAll))
                .fill(1),
        )),
    ))
}

fn entities(widgets: &Widgets) -> Layout<Msg> {
    column().gap(4).children((
        card(column()).plain().bind(&widgets.filter).height(30),
        tree_view()
            .then(|tree| {
                tree.on_toggle(|row, open| Some(message(DebuggerMsg::EntityToggled(row, open))))
            })
            .bind(&widgets.entities)
            .fill(1),
    ))
}

fn systems(widgets: &Widgets) -> Layout<Msg> {
    column().gap(4).children((
        list()
            .column("System", 90)
            .column("Query", Fill)
            .column_right("Found", 48)
            .column_right("Instr.", 52)
            .on_select(|row| message(DebuggerMsg::SystemChosen(row)))
            .bind(&widgets.systems)
            .fill(1),
        checkbox("Stop when the system begins")
            .on_toggle(|on| message(DebuggerMsg::SystemTicked(on)))
            .bind(&widgets.system_box)
            .height(24),
    ))
}

/// The panel's content.
pub(in crate::ui) fn panel(widgets: &Widgets) -> Layout<Msg> {
    column().padding(6).gap(6).children((
        buttons(widgets),
        state(widgets),
        tabs()
            .page("Variables", variables(widgets))
            .page("Watches", watches(widgets))
            .page("Entities", entities(widgets))
            .page("Systems", systems(widgets))
            .fill(1),
    ))
}
