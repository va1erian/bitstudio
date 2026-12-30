//! The app itself: what its widgets ask, and what they show.

use std::cell::{Cell, RefCell};
use std::mem;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use rivet_space::figure::Move;
use xui_core::app::{App, Ui};
use xui_core::backend::{Result, WidgetId};
use xui_core::message::{Key, Modifiers};
use xui_core::widget::Lucide;

use super::layout::{Handles, SPEEDS, build};
use super::state::State;
use crate::EditorError;
use crate::figure::length;
use crate::file_window::move_button;
use crate::project::file_name;
use crate::widgets::{Pointer, capture};
use crate::window::{Ask, Editor, EditorCommand, Placement};

/// How often the figure moves on, in milliseconds.
const FRAME_MS: u32 = 16;

/// How often the window looks whether its files changed: Blender writes them while this window
/// is in the background.
const CHECK_MS: u32 = 1000;

/// What the widgets of the window ask of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FigureMsg {
    /// Play the movement in this row of the list.
    Movement(usize),
    /// Halt, or go on.
    Play,
    /// Go so many poses on, and halt there.
    Step(isize),
    /// Go to this place in the movement, in 60ths of a second, and halt there.
    Place(f64),
    /// The same, and the slider was let go there.
    Placed(f64),
    /// Play as fast as this row of the list of speeds says.
    Speed(usize),
    /// Show the names of the parts.
    Names(bool),
    /// Look at all of the movement.
    Show,
    /// A key that asks for something, which the widget that has the keyboard may need itself.
    Key(Asked),
    /// The pointer did something on the picture.
    Canvas(Pointer),
    /// Time went by.
    Frame,
    /// Time to see whether another program changed the files.
    Check,
    /// Give the figure up, to be shown in the other place.
    Move,
    /// The window's close button.
    Close,
}

/// What a key asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// Halt, or go on: the space bar.
    Play,
    /// The pose so many after this one: the arrow keys to the left and right.
    Step(isize),
    /// All of the movement: F.
    Show,
    /// Nothing of the window, but the widget that has the keyboard may do something.
    Nothing,
}

/// What a key asks for in this window.
fn shortcut(key: Key, modifiers: Modifiers) -> Option<FigureMsg> {
    if modifiers != Modifiers::NONE {
        return None;
    }
    Some(FigureMsg::Key(match key {
        Key::SPACE => Asked::Play,
        Key::LEFT => Asked::Step(-1),
        Key::RIGHT => Asked::Step(1),
        Key::F => Asked::Show,
        Key::RETURN | Key::UP | Key::DOWN | Key::HOME | Key::END => Asked::Nothing,
        _ => return None,
    }))
}

/// A figure while it is looked at, for one [`FigureWindow`] after the other. The clones share
/// it.
#[derive(Clone)]
pub struct Watch {
    state: Rc<RefCell<State>>,
    path: PathBuf,
}

impl Watch {
    /// The figure in the file `path` of the project at `project_root`.
    ///
    /// # Errors
    ///
    /// The file is not in the project.
    pub(crate) fn new(project_root: &Path, path: &Path) -> std::result::Result<Watch, EditorError> {
        let inside = inside(project_root, path)
            .ok_or_else(|| EditorError::file(path, "it is not in the project"))?;
        let state = State::new(project_root.to_owned(), inside);
        Ok(Watch {
            state: Rc::new(RefCell::new(state)),
            path: path.to_owned(),
        })
    }
}

/// The app that shows a figure. An [`Asset`](crate::Asset) makes one in a window or in a tab;
/// [`build`](FigureWindow::build) makes one for a window the host already has.
pub struct FigureWindow {
    state: Rc<RefCell<State>>,
    handles: Handles,
    /// When the figure last moved on.
    last: Instant,
    /// Whether a widget gets a key now. What it asks for next is asked by the keyboard, which
    /// stays there then.
    has_key: bool,
    /// `State::read` when the list was last filled.
    listed: u64,
    /// Never set, as nothing is changed here.
    dirty: Rc<Cell<bool>>,
    /// `None` in a window it cannot leave.
    placement: Option<Placement>,
}

impl FigureWindow {
    /// The window's size at 96 dpi.
    pub(crate) const SIZE: (f32, f32) = (1000.0, 680.0);

    /// Shows the figure in the file `path` of the project at `project_root` in the window of
    /// `ui`. While it cannot be read, the window says why.
    ///
    /// # Errors
    ///
    /// The file is not in the project, or there can be no widgets.
    pub fn build(
        ui: &mut Ui<FigureMsg>,
        project_root: &Path,
        path: &Path,
    ) -> std::result::Result<FigureWindow, EditorError> {
        let watch = Watch::new(project_root, path)?;
        FigureWindow::create(ui, &watch, None).map_err(EditorError::other)
    }

    /// Goes on showing the figure of `watch`.
    pub(crate) fn create(
        ui: &mut Ui<FigureMsg>,
        watch: &Watch,
        placement: Option<Placement>,
    ) -> Result<FigureWindow> {
        let window = FigureWindow {
            state: Rc::clone(&watch.state),
            handles: Handles::default(),
            last: Instant::now(),
            has_key: false,
            listed: 0,
            dirty: Rc::default(),
            placement,
        };
        window.mount(ui, &watch.path)
    }

    fn mount(mut self, ui: &mut Ui<FigureMsg>, path: &Path) -> Result<FigureWindow> {
        let placement = self.placement.as_ref();
        let corner = placement.map(|placement| move_button(placement.spot, FigureMsg::Move));
        ui.root(build(&self.state, &self.handles, corner))?;
        ui.on_close(|| Some(FigureMsg::Close));
        ui.every(FRAME_MS, FigureMsg::Frame);
        ui.every(CHECK_MS, FigureMsg::Check);
        ui.on_key(shortcut);
        ui.set_window_title(&title(path));
        self.focus_canvas(ui);
        self.sync();
        Ok(self)
    }

    /// Gives the figure up to an editor in the other place, and closes.
    fn move_away(&self, ui: &mut Ui<FigureMsg>) {
        if let Some(placement) = &self.placement {
            self.state.borrow_mut().pointer(Pointer::Cancel);
            (placement.on_move)();
            ui.close();
        }
    }

    /// The movement that is shown and the number of its pose.
    pub fn pose(&self) -> Option<(String, usize)> {
        let state = self.state.borrow();
        let (_, pose) = state.pose()?;
        Some((state.movement()?.name.clone(), pose))
    }

    /// Why the figure cannot be read as it is now.
    pub fn problem(&self) -> Option<String> {
        self.state.borrow().problem.clone()
    }

    /// Whether the widget that has the keyboard uses a key itself.
    fn takes_key(&self, asked: Asked, ui: &Ui<FigureMsg>) -> bool {
        let handles = &self.handles;
        let holder = ui.focus_holder();
        let has = |id: Option<WidgetId>| holder.is_some() && id == holder;
        let in_speeds = self.is_in_speeds(ui);
        let buttons = [&handles.back, &handles.play, &handles.next, &handles.look];
        match asked {
            Asked::Play => {
                let mut buttons = buttons.into_iter();
                in_speeds
                    || buttons.any(|button| has(button.try_get().map(|button| button.id())))
                    || has(handles.names.try_get().map(|names| names.id()))
            }
            Asked::Step(_) => in_speeds || has(handles.place.try_get().map(|place| place.id())),
            Asked::Show => in_speeds,
            Asked::Nothing => true,
        }
    }

    /// Whether the keyboard chooses how fast it is.
    fn is_in_speeds(&self, ui: &Ui<FigureMsg>) -> bool {
        let speed = self.handles.speed.try_get();
        // An open list holds the keyboard for its field.
        speed.is_some_and(|speed| speed.is_open() || ui.focus_holder() == Some(speed.id()))
    }

    /// Gives the keyboard back after a click, so that the space bar plays and the arrow keys
    /// go from pose to pose.
    fn give_back(&mut self, ui: &Ui<FigureMsg>) {
        if !mem::take(&mut self.has_key) {
            self.focus_canvas(ui);
        }
    }

    fn focus_canvas(&self, ui: &Ui<FigureMsg>) {
        if let Some(canvas) = self.handles.canvas.try_get() {
            ui.focus(canvas.id());
        }
    }

    /// Does what is asked, and says whether something else is to be shown then.
    fn act(&mut self, msg: FigureMsg) -> bool {
        let state = &mut *self.state.borrow_mut();
        match msg {
            FigureMsg::Movement(row) => state.choose(row),
            FigureMsg::Play | FigureMsg::Key(Asked::Play) => {
                state.go(|player, one| player.play(one));
            }
            FigureMsg::Step(by) | FigureMsg::Key(Asked::Step(by)) => {
                state.go(|player, one| player.step(by, one));
            }
            FigureMsg::Place(at) | FigureMsg::Placed(at) => {
                state.go(|player, one| player.go_to(at, one));
            }
            FigureMsg::Speed(row) => {
                if let Some((_, speed)) = SPEEDS.get(row) {
                    state.player.speed = *speed;
                }
            }
            FigureMsg::Names(shown) => state.names = shown,
            FigureMsg::Show | FigureMsg::Key(Asked::Show) => state.show(),
            FigureMsg::Canvas(pointer) => return state.pointer(pointer),
            FigureMsg::Check => return state.check(),
            FigureMsg::Key(Asked::Nothing)
            | FigureMsg::Frame
            | FigureMsg::Move
            | FigureMsg::Close => return false,
        }
        true
    }

    /// Moves the figure on. Most frames show the same pose as the one before.
    fn frame(&mut self) {
        let now = Instant::now();
        let seconds = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        if !self.state.borrow().player.is_playing() {
            return;
        }
        let state = &mut *self.state.borrow_mut();
        let before = state.pose();
        state.pass(seconds);
        if state.pose() != before || !state.player.is_playing() {
            self.show_pose(state);
        }
    }

    /// Brings all widgets up to date.
    fn sync(&mut self) {
        let state = self.state.borrow();
        if let Some(list) = self.handles.movements.try_get() {
            if self.listed != state.read {
                let moves = state.model.iter().flat_map(|model| model.moves());
                list.refresh_model(moves.map(cells).collect::<Vec<_>>());
            }
            list.select(state.model.as_ref().map(|_| state.movement));
        }
        self.listed = state.read;
        self.show_pose(&state);
    }

    /// Shows where in the movement the figure is.
    fn show_pose(&self, state: &State) {
        let handles = &self.handles;
        if let Some(place) = handles.place.try_get() {
            place.set_range(0.0, state.movement().map_or(0, length).max(1).into());
            place.set_value(state.player.at());
        }
        if let Some(play) = handles.play.try_get() {
            let icon = match state.player.is_playing() && state.model.is_some() {
                true => Lucide::Pause,
                false => Lucide::Play,
            };
            play.set_icon(Some(icon));
        }
        if let Some(status) = handles.status.try_get() {
            for (part, text) in status_texts(state).into_iter().enumerate() {
                status.set_text(part, &text);
            }
        }
        if let Some(canvas) = handles.canvas.try_get() {
            canvas.invalidate();
        }
    }
}

/// What the list says of a movement.
fn cells(one: &Move) -> Vec<String> {
    let once = if one.once { " (once)" } else { "" };
    vec![
        format!("{}{once}", one.name),
        one.poses.len().to_string(),
        format!("{:.2}", f64::from(length(one)) / 60.0),
    ]
}

/// What the status bar says: of the pose, of the figure, and what is wrong with it.
fn status_texts(state: &State) -> [String; 3] {
    let pose = state.pose().zip(state.movement());
    let pose = pose.map(|((_, number), one)| {
        let (count, ticks) = (one.poses.len(), one.poses[number].ticks);
        let name = &one.name;
        format!(
            "{name}: pose {} of {count}, held for {ticks}/60 s",
            number + 1
        )
    });
    let figure = state.model.as_ref().map(|model| {
        let (parts, faces) = (model.parts(), model.faces());
        format!("Parts: {parts}, faces: {faces}")
    });
    let problem = state.problem.clone();
    [pose, figure, problem].map(Option::unwrap_or_default)
}

impl App for FigureWindow {
    type Msg = FigureMsg;

    fn update(&mut self, msg: FigureMsg, ui: &mut Ui<FigureMsg>) {
        match msg {
            FigureMsg::Close => ui.close(),
            FigureMsg::Move => self.move_away(ui),
            FigureMsg::Frame => {
                // The widget had its key before time went by.
                self.has_key = false;
                self.frame();
            }
            // A shortcut comes before the widget has the key.
            FigureMsg::Key(asked) if self.takes_key(asked, ui) => self.has_key = true,
            _ => {
                if self.act(msg) {
                    self.sync();
                }
                match msg {
                    // The pointer stays with the widget a drag began on.
                    FigureMsg::Canvas(pointer) => capture(ui, &self.handles.canvas, pointer),
                    FigureMsg::Play
                    | FigureMsg::Step(_)
                    | FigureMsg::Placed(_)
                    | FigureMsg::Names(_)
                    | FigureMsg::Show => self.give_back(ui),
                    FigureMsg::Speed(_) if !self.is_in_speeds(ui) => self.give_back(ui),
                    _ => {}
                }
            }
        }
    }
}

impl Editor for FigureWindow {
    fn dirty_flag(&self) -> Rc<Cell<bool>> {
        Rc::clone(&self.dirty)
    }

    fn canvas(&self) -> Option<WidgetId> {
        Some(self.handles.canvas.try_get()?.id())
    }

    fn messages(ask: Ask) -> Vec<FigureMsg> {
        match ask {
            Ask::Close => vec![FigureMsg::Close],
            Ask::Reload => vec![FigureMsg::Check],
            Ask::Do(EditorCommand::Move) => vec![FigureMsg::Move],
            // Nothing is changed here.
            Ask::Save | Ask::Settle | Ask::ShowLine(_) | Ask::Do(_) => Vec::new(),
        }
    }
}

/// The path of a file from the folder of its project, with `/`.
fn inside(root: &Path, path: &Path) -> Option<String> {
    let parts = path.strip_prefix(root).ok()?.components().map(|part| {
        let Component::Normal(name) = part else {
            return None;
        };
        name.to_str()
    });
    Some(parts.collect::<Option<Vec<&str>>>()?.join("/"))
}

fn title(path: &Path) -> String {
    format!("{} - Figure", file_name(path))
}
