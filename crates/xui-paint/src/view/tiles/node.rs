//! The node of the Tile Layout panel: draws the layout and edits it with the
//! pointer.

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::Theme;
use xui_core::app::Ui;
use xui_core::backend::{Canvas, Event, NodeKind, NodeSpec, Result, WidgetId};
use xui_core::geometry::{Rect, Size};
use xui_core::image::Image;
use xui_core::layout::Constraints;
use xui_core::message::MouseButton;
use xui_core::widget::{Control, Placeable};

use crate::model::{Arrangement, Block, Place, TILE};
use crate::render::render_tiles;
use crate::view::canvas::CanvasState;
use crate::view::{Msg, PaintCanvas};
use crate::viewport::scaled_px;

/// Screen pixels to a picture pixel, at 96 dpi, when the panel first opens.
const ZOOM: i32 = 2;
/// The largest zoom.
const MOST_ZOOM: i32 = 16;

/// What the drawn image was made from: the picture, the layout, the zoom and
/// the node's size.
type Key = (u64, u64, i32, (i32, i32));

/// A drag that puts tiles down or takes them away.
#[derive(Clone, Copy)]
struct Drag {
    /// The cell it began on, which the blocks put down line up with.
    start: Place,
    erase: bool,
}

struct State {
    layout: Arrangement,
    /// Changes with every edit of `layout`.
    revision: u64,
    zoom: i32,
    /// What a press puts down.
    block: Block,
    hover: Option<Place>,
    drag: Option<Drag>,
    picture: Option<Rc<RefCell<CanvasState>>>,
    drawn: Option<(Key, Image)>,
}

impl State {
    fn cell(&self) -> i32 {
        TILE * self.zoom
    }

    fn place(&self, x: i32, y: i32) -> Place {
        (x.div_euclid(self.cell()), y.div_euclid(self.cell()))
    }

    /// Where a block goes with the pointer on `at`: in step with the first
    /// one of the drag, so that a drag tiles the layout with it.
    fn corner(&self, at: Place) -> Place {
        let start = self.drag.map_or(at, |drag| drag.start);
        let (width, height) = self.block.size();
        let step = |at: i32, start: i32, size: i32| start + (at - start).div_euclid(size) * size;
        (step(at.0, start.0, width), step(at.1, start.1, height))
    }

    fn edit(&mut self, change: impl FnOnce(&mut Arrangement)) {
        change(&mut self.layout);
        self.revision += 1;
    }

    /// Continues the drag, if there is one, with the pointer on `at`.
    fn draw(&mut self, at: Place) {
        let Some(drag) = self.drag else {
            return;
        };
        if drag.erase {
            self.edit(|layout| layout.erase(at));
        } else {
            let (corner, block) = (self.corner(at), self.block);
            self.edit(|layout| layout.stamp(corner, block));
        }
    }
}

/// What is laid out, and how large it is shown.
pub(super) struct Layout {
    tiles: Arrangement,
    zoom: i32,
}

/// The layout's node.
pub(super) struct TilesNode {
    control: Control<Msg>,
    state: Rc<RefCell<State>>,
}

impl TilesNode {
    pub(super) fn new(ui: &Ui<Msg>) -> Result<TilesNode> {
        let control = Control::new(ui, &NodeSpec::new(NodeKind::Custom, Rect::default()))?;
        let state = Rc::new(RefCell::new(State {
            layout: Arrangement::default(),
            revision: 0,
            zoom: scaled_px(ZOOM, ui.dpi()),
            block: Block::around(crate::model::Rect::EMPTY),
            hover: None,
            drag: None,
            picture: None,
            drawn: None,
        }));
        {
            let state = Rc::clone(&state);
            let theme = ui.theme_handle();
            control.set_painter(Rc::new(move |canvas| {
                paint(canvas, &mut state.borrow_mut(), &theme.get());
            }));
        }
        {
            let (state, ui, id) = (Rc::clone(&state), ui.clone(), control.id());
            // The panel keeps its layout to itself, so no event is a message.
            control.on_events(move |event| {
                handle(&ui, id, &state, event);
                None
            });
        }
        Ok(TilesNode { control, state })
    }

    /// Shows the picture of `canvas`.
    pub(super) fn attach(&self, canvas: &PaintCanvas) {
        self.state.borrow_mut().picture = Some(canvas.shared_state());
    }

    /// What is laid out, for [`TilesNode::set_layout`].
    pub(super) fn layout(&self) -> Layout {
        let state = self.state.borrow();
        Layout {
            tiles: state.layout.clone(),
            zoom: state.zoom,
        }
    }

    pub(super) fn set_layout(&self, layout: Layout) {
        self.state.borrow_mut().zoom = layout.zoom;
        self.edit(|tiles| *tiles = layout.tiles);
    }

    /// Changes what a press puts down, and shows the picture as it is now.
    pub(super) fn sync(&self, block: Block) {
        self.state.borrow_mut().block = block;
        self.control.invalidate();
    }

    pub(super) fn repeat(&self, block: Block) {
        self.edit(|layout| layout.repeat(block));
    }

    pub(super) fn clear(&self) {
        self.edit(Arrangement::clear);
    }

    fn edit(&self, change: impl FnOnce(&mut Arrangement)) {
        self.state.borrow_mut().edit(change);
        self.control.invalidate();
    }

    pub(super) fn zoom_by(&self, steps: i32) {
        zoom_by(&mut self.state.borrow_mut(), steps);
        self.control.invalidate();
    }
}

fn zoom_by(state: &mut State, steps: i32) {
    state.zoom = (state.zoom + steps).clamp(1, MOST_ZOOM);
}

impl Placeable<Msg> for TilesNode {
    fn id(&self) -> WidgetId {
        self.control.id()
    }

    /// The node takes whatever its `fill` entry gives it.
    fn measure(&self, _ui: &Ui<Msg>, _constraints: Constraints) -> Size {
        Size::new(0, 0)
    }

    fn placed(&self, _ui: &Ui<Msg>, _rect: Rect) {}
}

fn handle(ui: &Ui<Msg>, id: WidgetId, state: &Rc<RefCell<State>>, event: &Event) {
    let mut at = state.borrow_mut();
    match event {
        Event::MouseDown {
            x,
            y,
            button: button @ (MouseButton::Left | MouseButton::Right),
            ..
        } => {
            let start = at.place(*x, *y);
            at.drag = Some(Drag {
                start,
                erase: *button == MouseButton::Right,
            });
            at.draw(start);
            // Taking the capture may deliver an event to this node at once.
            drop(at);
            ui.set_capture(id);
        }
        Event::MouseMove { x, y, .. } => {
            let place = at.place(*x, *y);
            if at.hover == Some(place) {
                return;
            }
            at.hover = Some(place);
            at.draw(place);
        }
        Event::MouseUp { .. } => {
            let dragged = at.drag.take().is_some();
            drop(at);
            if dragged {
                ui.release_capture();
            }
        }
        Event::MouseLeave => at.hover = None,
        Event::CaptureChanged => {
            at.drag = None;
            at.hover = None;
        }
        Event::MouseWheel {
            delta, modifiers, ..
        } if modifiers.ctrl => zoom_by(&mut at, i32::from(delta.signum())),
        _ => return,
    }
    ui.invalidate(id);
}

fn paint(canvas: &mut dyn Canvas, state: &mut State, theme: &Theme) {
    let bounds = canvas.bounds();
    canvas.clear(theme.background);
    canvas.push_clip(bounds);
    refresh(state, (bounds.width(), bounds.height()));
    if let Some((_, image)) = &state.drawn {
        let (width, height) = (image.width() as i32, image.height() as i32);
        let place = Rect::new(
            bounds.left,
            bounds.top,
            bounds.left + width,
            bounds.top + height,
        );
        canvas.draw_image(image, place);
    }
    if let Some(hover) = state.hover {
        let corner = state.corner(hover);
        let (width, height) = state.block.size();
        let cell = state.cell();
        let (left, top) = (bounds.left + corner.0 * cell, bounds.top + corner.1 * cell);
        let outline = Rect::new(left, top, left + width * cell, top + height * cell);
        canvas.stroke_rect(outline, theme.accent, 2.0);
    }
    canvas.stroke_rect(bounds, theme.border, 1.0);
    canvas.pop_clip();
}

/// Draws the layout again if anything it shows has changed.
fn refresh(state: &mut State, view: (i32, i32)) {
    let Some(picture) = state.picture.clone() else {
        return;
    };
    let picture = picture.borrow();
    let key = (picture.revision(), state.revision, state.zoom, view);
    if state.drawn.as_ref().is_some_and(|(had, _)| *had == key) {
        return;
    }
    state.drawn = picture
        .flat()
        .and_then(|flat| render_tiles(flat, &state.layout, state.zoom, view))
        .and_then(|drawn| Image::from_rgba(drawn.width, drawn.height, drawn.rgba).ok())
        .map(|image| (key, image));
}
