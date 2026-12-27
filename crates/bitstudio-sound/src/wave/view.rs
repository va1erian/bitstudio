//! The widgets of a previewed recording: a Play button, a line of facts and the
//! picture.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::arrange::{Align, Handle, Layout, LayoutExt, build, button, column, label, row};
use xui_core::backend::{Event, NodeKind, NodeSpec, Result, WidgetId};
use xui_core::geometry::{Rect, Size};
use xui_core::layout::Constraints;
use xui_core::message::MouseButton;
use xui_core::widget::{Button, Control, HasText, Label, Placeable};

use super::face::{EDGE, Plot};
use super::{Clip, WaveMsg};
use crate::view::paint_with;

/// The preview of one recording, in a host's window.
pub struct WaveView<M: 'static> {
    button: Handle<Button<M>>,
    facts: Handle<Label<M>>,
    graph: Handle<Graph<M>>,
}

impl<M: 'static> Default for WaveView<M> {
    fn default() -> Self {
        WaveView {
            button: Handle::new(),
            facts: Handle::new(),
            graph: Handle::new(),
        }
    }
}

impl<M: 'static> WaveView<M> {
    /// The widgets; `map` makes the host's message of what the user does.
    pub fn layout(&self, map: impl Fn(WaveMsg) -> M + 'static) -> Layout<M>
    where
        M: Clone,
    {
        let controls = row().padding(6).gap(8).align(Align::Center).children((
            button("Play")
                .on_click(map(WaveMsg::Toggle))
                .bind(&self.button)
                .width(72),
            label("").bind(&self.facts).fill(1),
        ));
        let graph = build(move |ui| Graph::new(ui, map))
            .bind(&self.graph)
            .fill(1);
        column().children((controls, graph))
    }

    /// Shows `clip`, once the widgets are there.
    pub fn show(&self, clip: &Clip) {
        self.facts.get().set_text(&clip.describe());
        self.button.get().set_text("Play");
        self.graph.get().change(|plot| plot.show(clip.clone()));
    }

    /// Shows how far it is heard, or that nothing plays.
    pub fn playing(&self, sample: Option<usize>) {
        let text = if sample.is_some() { "Stop" } else { "Play" };
        let button = self.button.get();
        if button.text() != text {
            button.set_text(text);
        }
        self.graph.get().change(|plot| plot.heard(sample));
    }

    /// Gives the picture the keyboard.
    pub fn focus(&self, ui: &Ui<M>) {
        ui.focus(self.graph.get().id());
    }

    /// The picture's node.
    pub fn id(&self) -> WidgetId {
        self.graph.get().id()
    }
}

/// The node of the picture.
struct Graph<M: 'static> {
    control: Control<M>,
    plot: Rc<RefCell<Plot>>,
}

impl<M: 'static> Graph<M> {
    fn new(ui: &Ui<M>, map: impl Fn(WaveMsg) -> M + 'static) -> Result<Graph<M>> {
        let spec = NodeSpec::new(NodeKind::Custom, Rect::default()).tab_stop();
        let control = Control::new(ui, &spec)?;
        let plot = Rc::new(RefCell::new(Plot::default()));
        let focused = Rc::new(Cell::new(false));
        let painted = plot.clone();
        paint_with(ui, &control, focused.clone(), move |frame| {
            painted.borrow_mut().paint(frame);
        });
        let (handled, ui, id) = (plot.clone(), ui.clone(), control.id());
        control.on_events(move |event| {
            match event {
                Event::SetFocus | Event::KillFocus => {
                    focused.set(matches!(event, Event::SetFocus));
                    ui.invalidate(id);
                }
                Event::MouseDown {
                    button: MouseButton::Left,
                    ..
                } => ui.focus(id),
                _ => {}
            }
            let width = ui.bounds(id).width();
            let edge = xui_core::Dip(EDGE).to_px(ui.dpi()).value();
            let asked = handled.borrow().handle(event, width, edge);
            asked.map(&map)
        });
        Ok(Graph { control, plot })
    }

    fn change(&self, change: impl FnOnce(&mut Plot)) {
        self.control.invalidate();
        change(&mut self.plot.borrow_mut());
    }
}

impl<M: 'static> Placeable<M> for Graph<M> {
    fn id(&self) -> WidgetId {
        self.control.id()
    }

    fn measure(&self, _ui: &Ui<M>, _constraints: Constraints) -> Size {
        Size::new(0, 0)
    }
}
