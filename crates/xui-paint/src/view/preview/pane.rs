//! The two drawings of the Map Preview panel, the sheet and the map: one node
//! that zooms and scrolls a picture of tiles, and does with a press what its
//! [`Grid`] says.

use std::cell::RefCell;
use std::rc::Rc;

use xui_core::app::Ui;
use xui_core::backend::{Canvas, Event, NodeKind, NodeSpec, Result, WidgetId};
use xui_core::geometry::{Rect, Size};
use xui_core::image::Image;
use xui_core::layout::Constraints;
use xui_core::message::MouseButton;
use xui_core::widget::{Control, Placeable};
use xui_core::{Color, Theme};

use super::Grid;
use crate::model::{Block, MAP_SIZE, Place, TILE, TileMap, places_between};
use crate::render::{CHECKER, Grids, Look, render_at};
use crate::view::Msg;
use crate::view::canvas::CanvasState;
use crate::viewport::{Viewport, scaled_px};

/// Screen pixels to a picture pixel, at 96 dpi, when the panel first opens.
const ZOOM: i32 = 2;

const WHITE: Color = Color::rgb(255, 255, 255);

/// How many tiles a notch of the wheel scrolls.
const WHEEL_TILES: f64 = 2.0;

/// What both drawings work on.
#[derive(Default)]
pub(super) struct Shared {
    map: TileMap,
    /// Changes with every edit of `map`.
    revision: u64,
    /// The tiles a press puts on the map.
    pub(super) picked: Block,
    pub(super) picture: Option<Rc<RefCell<CanvasState>>>,
}

impl Shared {
    pub(super) fn map(&self) -> &TileMap {
        &self.map
    }

    pub(super) fn edit(&mut self, change: impl FnOnce(&mut TileMap)) {
        change(&mut self.map);
        self.revision += 1;
    }

    /// The size in pixels of what `grid` shows.
    fn size(&self, grid: Grid) -> (u32, u32) {
        match grid {
            Grid::Map => MAP_SIZE,
            Grid::Sheet => self
                .picture
                .as_ref()
                .and_then(|picture| picture.borrow().flat().map(|flat| flat.size()))
                .unwrap_or((1, 1)),
        }
    }
}

/// What a button that is down does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Drag {
    /// Picks the tiles from this one to the pointer.
    Pick(Place),
    /// Puts tiles down, in step with the first ones.
    Put { start: Place, last: Place },
    /// Empties cells.
    Erase { last: Place },
    /// Scrolls; the pointer was last at this pixel of the node.
    Pan((i32, i32)),
}

/// What the drawn image was made from: the picture, the map, how much of it
/// shows, the node's size and the dpi.
type Key = (u64, u64, Viewport, (i32, i32), u32);

struct State {
    grid: Grid,
    viewport: Viewport,
    view: (i32, i32),
    hover: Option<Place>,
    drag: Option<Drag>,
    /// The image and where it sits in the node.
    drawn: Option<(Key, Image, (i32, i32))>,
}

impl State {
    fn place(&self, at: (i32, i32)) -> Place {
        let (x, y) = self.viewport.to_doc(at.0, at.1);
        (x.div_euclid(TILE), y.div_euclid(TILE))
    }

    /// Starts what `button` does at pixel `at`, if nothing is in progress.
    fn press(&mut self, shared: &mut Shared, at: (i32, i32), button: MouseButton) -> bool {
        if self.drag.is_some() {
            return false;
        }
        let place = self.place(at);
        self.drag = match (button, self.grid) {
            (MouseButton::Middle, _) => Some(Drag::Pan(at)),
            (MouseButton::Left, Grid::Sheet) => Some(Drag::Pick(place)),
            (MouseButton::Left, Grid::Map) => Some(Drag::Put {
                start: place,
                last: place,
            }),
            (MouseButton::Right, Grid::Map) => Some(Drag::Erase { last: place }),
            _ => None,
        };
        self.drag_to(shared, at);
        self.drag.is_some()
    }

    /// Continues the drag, if there is one, with the pointer on pixel `at`.
    fn drag_to(&mut self, shared: &mut Shared, at: (i32, i32)) {
        let to = self.place(at);
        match &mut self.drag {
            None => {}
            Some(Drag::Pick(start)) => {
                shared.picked = Block::between(*start, to, shared.size(Grid::Sheet));
            }
            Some(Drag::Put { start, last }) => {
                let (picked, start) = (shared.picked, *start);
                let from = std::mem::replace(last, to);
                shared.edit(|map| {
                    let mut done = None;
                    for place in places_between(from, to) {
                        let corner = in_step(start, place, picked);
                        // A large block is under the pointer for many cells.
                        if done.replace(corner) != Some(corner) {
                            map.stamp(corner, picked);
                        }
                    }
                });
            }
            Some(Drag::Erase { last }) => {
                let from = std::mem::replace(last, to);
                shared.edit(|map| places_between(from, to).for_each(|place| map.erase(place)));
            }
            Some(Drag::Pan(last)) => {
                let from = std::mem::replace(last, at);
                let size = shared.size(self.grid);
                self.viewport
                    .pan_by(from.0 - at.0, from.1 - at.1, size, self.view);
            }
        }
    }

    /// Scrolls (`by` notches, down and right being positive).
    fn scroll(&mut self, shared: &Shared, by: (i32, i32)) {
        let step = (f64::from(TILE) * WHEEL_TILES * self.viewport.zoom()).ceil() as i32;
        let size = shared.size(self.grid);
        self.viewport
            .pan_by(by.0 * step, by.1 * step, size, self.view);
    }

    /// The tiles to outline: the picked ones on the sheet, and on the map the
    /// cells a press would change.
    fn outlined(&self, picked: Block) -> Option<(Place, (i32, i32))> {
        match (self.grid, self.drag, self.hover) {
            (Grid::Sheet, ..) => Some((picked.corner(), picked.size())),
            (Grid::Map, Some(Drag::Erase { .. }), Some(at)) => Some((at, (1, 1))),
            (Grid::Map, Some(Drag::Put { start, .. }), Some(at)) => {
                Some((in_step(start, at, picked), picked.size()))
            }
            (Grid::Map, _, at) => at.map(|at| (at, picked.size())),
        }
    }
}

/// Where a block goes with the pointer on `at` in a drag that began on
/// `start`: side by side with the first one, not smeared over it.
fn in_step(start: Place, at: Place, block: Block) -> Place {
    let step = |at: i32, start: i32, size: i32| start + (at - start).div_euclid(size) * size;
    let (width, height) = block.size();
    (step(at.0, start.0, width), step(at.1, start.1, height))
}

/// A drawing's node.
pub(super) struct Pane {
    control: Control<Msg>,
    state: Rc<RefCell<State>>,
}

impl Pane {
    pub(super) fn new(ui: &Ui<Msg>, grid: Grid, shared: Rc<RefCell<Shared>>) -> Result<Pane> {
        let control = Control::new(ui, &NodeSpec::new(NodeKind::Custom, Rect::default()))?;
        let mut viewport = Viewport::new();
        let zoom = f64::from(scaled_px(ZOOM, ui.dpi()));
        viewport.zoom_to(zoom, (0, 0), MAP_SIZE, (0, 0));
        let state = Rc::new(RefCell::new(State {
            grid,
            viewport,
            view: (0, 0),
            hover: None,
            drag: None,
            drawn: None,
        }));
        {
            let (state, shared) = (Rc::clone(&state), Rc::clone(&shared));
            let theme = ui.theme_handle();
            control.set_painter(Rc::new(move |canvas| {
                paint(
                    canvas,
                    &mut state.borrow_mut(),
                    &shared.borrow(),
                    &theme.get(),
                );
            }));
        }
        {
            let (state, ui, id) = (Rc::clone(&state), ui.clone(), control.id());
            // The panel keeps its map to itself, so no event is a message.
            control.on_events(move |event| {
                handle(&ui, id, &state, &shared, event);
                None
            });
        }
        Ok(Pane { control, state })
    }

    /// How much of the drawing shows.
    pub(super) fn viewport(&self) -> Viewport {
        self.state.borrow().viewport
    }

    pub(super) fn set_viewport(&self, viewport: Viewport) {
        self.state.borrow_mut().viewport = viewport;
    }

    /// Zooms by `step` around the middle.
    pub(super) fn zoom(
        &self,
        shared: &Shared,
        step: impl FnOnce(&mut Viewport, (i32, i32), (u32, u32), (i32, i32)),
    ) {
        let mut state = self.state.borrow_mut();
        let (view, size) = (state.view, shared.size(state.grid));
        step(&mut state.viewport, (view.0 / 2, view.1 / 2), size, view);
    }

    pub(super) fn invalidate(&self) {
        self.control.invalidate();
    }
}

impl Placeable<Msg> for Pane {
    fn id(&self) -> WidgetId {
        self.control.id()
    }

    /// The node takes whatever its `fill` entry gives it.
    fn measure(&self, _ui: &Ui<Msg>, _constraints: Constraints) -> Size {
        Size::new(0, 0)
    }

    fn placed(&self, _ui: &Ui<Msg>, _rect: Rect) {}
}

fn handle(
    ui: &Ui<Msg>,
    id: WidgetId,
    state: &Rc<RefCell<State>>,
    shared: &Rc<RefCell<Shared>>,
    event: &Event,
) {
    let mut at = state.borrow_mut();
    let mut shared = shared.borrow_mut();
    match *event {
        // The second press of a double click arrives as `MouseDoubleClick`.
        Event::MouseDown { x, y, button, .. } | Event::MouseDoubleClick { x, y, button, .. } => {
            let pressed = at.press(&mut shared, (x, y), button);
            // Taking the capture may deliver an event to this node at once.
            drop((at, shared));
            if pressed {
                ui.set_capture(id);
            }
        }
        Event::MouseMove { x, y, .. } => {
            let place = at.place((x, y));
            let panning = matches!(at.drag, Some(Drag::Pan(_)));
            if at.hover.replace(place) == Some(place) && !panning {
                return;
            }
            at.drag_to(&mut shared, (x, y));
        }
        Event::MouseUp { .. } => {
            let dragged = at.drag.take().is_some();
            drop((at, shared));
            if dragged {
                ui.release_capture();
            }
        }
        Event::MouseLeave => at.hover = None,
        // Also the answer to our own release, when no drag is left.
        Event::CaptureChanged if at.drag.take().is_some() => at.hover = None,
        Event::MouseWheel {
            delta,
            horizontal,
            x,
            y,
            modifiers,
        } => {
            let notch = i32::from(delta.signum());
            let (size, view) = (shared.size(at.grid), at.view);
            match notch {
                1 if modifiers.ctrl => at.viewport.zoom_in((x, y), size, view),
                -1 if modifiers.ctrl => at.viewport.zoom_out((x, y), size, view),
                _ if horizontal => at.scroll(&shared, (notch, 0)),
                _ if modifiers.shift => at.scroll(&shared, (-notch, 0)),
                _ => at.scroll(&shared, (0, -notch)),
            }
            // The pointer is on another cell now.
            at.hover = Some(at.place((x, y)));
        }
        _ => return,
    }
    ui.invalidate(id);
}

fn paint(canvas: &mut dyn Canvas, state: &mut State, shared: &Shared, theme: &Theme) {
    let bounds = canvas.bounds();
    state.view = (bounds.width(), bounds.height());
    state.viewport.clamp(shared.size(state.grid), state.view);
    canvas.clear(theme.background);
    canvas.push_clip(bounds);
    refresh(state, shared, canvas.dpi());
    if let Some((_, image, (x, y))) = &state.drawn {
        let (left, top) = (bounds.left + x, bounds.top + y);
        let (width, height) = (image.width() as i32, image.height() as i32);
        canvas.draw_image(image, Rect::new(left, top, left + width, top + height));
    }
    if let Some((corner, size)) = state.outlined(shared.picked) {
        let at = |x: i32, y: i32| state.viewport.to_view(x * TILE, y * TILE);
        let (left, top) = at(corner.0, corner.1);
        let (right, bottom) = at(corner.0 + size.0, corner.1 + size.1);
        let outline = Rect::new(
            bounds.left + left,
            bounds.top + top,
            bounds.left + right,
            bounds.top + bottom,
        );
        // On a light edge, so that it shows on a tile of any colour.
        canvas.stroke_rect(outline, WHITE, 4.0);
        canvas.stroke_rect(outline, theme.accent, 2.0);
    }
    canvas.stroke_rect(bounds, theme.border, 1.0);
    canvas.pop_clip();
}

/// Draws the image again if anything it shows has changed.
fn refresh(state: &mut State, shared: &Shared, dpi: u32) {
    let Some(picture) = &shared.picture else {
        return;
    };
    let picture = picture.borrow();
    let (viewport, view) = (state.viewport, state.view);
    let key = (picture.revision(), shared.revision, viewport, view, dpi);
    if state.drawn.as_ref().is_some_and(|(had, ..)| *had == key) {
        return;
    }
    let look = Look {
        // On the map, lines would hide whether the tiles' edges meet.
        grids: Grids {
            pixels: false,
            tiles: state.grid == Grid::Sheet,
        },
        checker: scaled_px(CHECKER as i32, dpi),
    };
    state.drawn = picture
        .flat()
        .and_then(|flat| match state.grid {
            Grid::Sheet => render_at(flat, &viewport, view, look, None),
            Grid::Map => render_at(&shared.map.draw(flat), &viewport, view, look, None),
        })
        .and_then(|drawn| {
            let image = Image::from_rgba(drawn.width, drawn.height, drawn.rgba).ok()?;
            Some((key, image, (drawn.x, drawn.y)))
        });
}
