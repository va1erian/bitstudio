//! A file of the project in its editor, wherever that is.
//!
//! The user can move an editor between a window and a widget of the host's: it then closes and
//! hands the host an [`Asset`] that holds everything it had, to be shown in the other place.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use rivet_mir::Target;
use xui_core::Dip;
use xui_core::app::Ui;
use xui_core::backend::PlatformSpec;

use crate::figureview::{FigureWindow, Watch};
use crate::file_window::{FileView, FileWindow};
use crate::levelview::{LevelFile, LevelView, LevelWindowMsg};
use crate::mapview::{MapFile, MapView, MapWindowMsg};
use crate::meshview::{MeshFile, MeshView};
use crate::picture::{Picture, PictureWindow};
use crate::project::file_name;
use crate::tab::{EditorTab, TabHooks};
use crate::window::{Editor, Placement, Spot, open_editor};
use crate::{EditorError, EditorWindow};

type Maps = MapView<MapWindowMsg>;
type Levels = LevelView<LevelWindowMsg>;

/// Told of a file whose editor closed to be shown in the other place.
pub type OnMove = Rc<dyn Fn(Asset)>;

/// A picture, map, level or mesh being edited, with the changes that are not saved yet, or a
/// figure that is looked at.
#[derive(Clone)]
pub struct Asset {
    path: PathBuf,
    /// The clones share it: an editor goes on where the one before left off.
    work: Work,
}

#[derive(Clone)]
enum Work {
    Picture(Picture),
    Map(<Maps as FileView>::Work),
    Level(<Levels as FileView>::Work),
    Mesh(<MeshView as FileView>::Work),
    Figure(Watch),
}

impl Asset {
    /// The PNG at `path`. Save writes it back, alpha kept, and then tells `on_saved`, as it
    /// does of each palette saved. The colours are shown as `target` has them at first.
    ///
    /// # Errors
    ///
    /// When the file is not a picture the editor can read, so that it never opens a blank
    /// picture that Save would write over it.
    pub fn picture(
        path: impl Into<PathBuf>,
        target: Target,
        on_saved: impl Fn(&Path) + 'static,
    ) -> Result<Asset, EditorError> {
        let path = path.into();
        let picture = Picture::open(path.clone(), target, on_saved)?;
        Ok(Asset {
            path,
            work: Work::Picture(picture),
        })
    }

    /// The map at `path` of the project at `project_root`. After each save `on_saved` is told
    /// the path.
    ///
    /// # Errors
    ///
    /// The file cannot be read, or is not a map.
    pub fn map(
        project_root: impl Into<PathBuf>,
        path: impl Into<PathBuf>,
        on_saved: impl Fn(&Path) + 'static,
    ) -> Result<Asset, EditorError> {
        let path = path.into();
        let work = Maps::begin(MapFile::load(project_root, path.clone())?, on_saved);
        Ok(Asset {
            path,
            work: Work::Map(work),
        })
    }

    /// The level at `path`, in the same way.
    ///
    /// # Errors
    ///
    /// The file cannot be read, or is not a level.
    pub fn level(
        project_root: impl Into<PathBuf>,
        path: impl Into<PathBuf>,
        on_saved: impl Fn(&Path) + 'static,
    ) -> Result<Asset, EditorError> {
        let path = path.into();
        let work = Levels::begin(LevelFile::load(project_root, path.clone())?, on_saved);
        Ok(Asset {
            path,
            work: Work::Level(work),
        })
    }

    /// The mesh at `path`, in the same way.
    ///
    /// # Errors
    ///
    /// The file cannot be read, or is not a mesh.
    pub fn mesh(
        project_root: impl Into<PathBuf>,
        path: impl Into<PathBuf>,
        on_saved: impl Fn(&Path) + 'static,
    ) -> Result<Asset, EditorError> {
        let path = path.into();
        let work = MeshView::begin(MeshFile::load(project_root, path.clone())?, on_saved);
        Ok(Asset {
            path,
            work: Work::Mesh(work),
        })
    }

    /// The figure at `path` of the project at `project_root`, which is shown again whenever
    /// another program writes it. While it cannot be read, the editor says why.
    ///
    /// # Errors
    ///
    /// The file is not in the project.
    pub fn figure(
        project_root: impl Into<PathBuf>,
        path: impl Into<PathBuf>,
    ) -> Result<Asset, EditorError> {
        let path = path.into();
        let watch = Watch::new(&project_root.into(), &path)?;
        Ok(Asset {
            path,
            work: Work::Figure(watch),
        })
    }

    /// The file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Shows it in a window of its own. `on_move` is told when the user wants it in the
    /// host's window instead; the window is then closing.
    ///
    /// # Errors
    ///
    /// When the window cannot be made. The asset still has all it had.
    pub fn in_window<M: 'static>(
        &self,
        ui: &Ui<M>,
        on_move: OnMove,
    ) -> Result<EditorWindow, EditorError> {
        let placement = self.placement(Spot::Window, on_move, Box::new(|| {}));
        match &self.work {
            Work::Picture(picture) => self.window(ui, PictureWindow::SIZE, |child| {
                PictureWindow::create(child, picture, Some(placement)).map_err(EditorError::other)
            }),
            Work::Map(work) => self.file_window::<_, Maps>(ui, work, placement),
            Work::Level(work) => self.file_window::<_, Levels>(ui, work, placement),
            Work::Mesh(work) => self.file_window::<_, MeshView>(ui, work, placement),
            Work::Figure(watch) => self.window(ui, FigureWindow::SIZE, |child| {
                FigureWindow::create(child, watch, Some(placement)).map_err(EditorError::other)
            }),
        }
    }

    /// Shows it in a widget, which the host gives to a layout.
    ///
    /// # Errors
    ///
    /// When the widgets cannot be made. The asset still has all it had.
    pub fn in_widget<M: 'static>(
        &self,
        ui: &Ui<M>,
        hooks: TabHooks<M>,
    ) -> Result<EditorTab<M>, EditorError> {
        let TabHooks {
            on_move,
            on_dirty,
            on_close,
        } = hooks;
        let host = ui.clone();
        let on_dirty = Box::new(move || host.emit(on_dirty()));
        let placement = self.placement(Spot::Tab, on_move, on_dirty);
        let path = self.path.clone();
        match &self.work {
            Work::Picture(picture) => EditorTab::open(ui, path, on_close, |child| {
                PictureWindow::create(child, picture, Some(placement)).map_err(EditorError::other)
            }),
            Work::Map(work) => EditorTab::open(ui, path, on_close, |child| {
                FileWindow::<Maps>::create(child, work, Some(placement)).map_err(EditorError::other)
            }),
            Work::Level(work) => EditorTab::open(ui, path, on_close, |child| {
                FileWindow::<Levels>::create(child, work, Some(placement))
                    .map_err(EditorError::other)
            }),
            Work::Mesh(work) => EditorTab::open(ui, path, on_close, |child| {
                FileWindow::<MeshView>::create(child, work, Some(placement))
                    .map_err(EditorError::other)
            }),
            Work::Figure(watch) => EditorTab::open(ui, path, on_close, |child| {
                FigureWindow::create(child, watch, Some(placement)).map_err(EditorError::other)
            }),
        }
    }

    fn placement(&self, spot: Spot, on_move: OnMove, on_dirty: Box<dyn Fn()>) -> Placement {
        let asset = self.clone();
        Placement {
            spot,
            on_move: Box::new(move || on_move(asset.clone())),
            on_dirty,
        }
    }

    fn file_window<M: 'static, V: FileView>(
        &self,
        ui: &Ui<M>,
        work: &V::Work,
        placement: Placement,
    ) -> Result<EditorWindow, EditorError> {
        self.window(ui, FileWindow::<V>::SIZE, |child| {
            FileWindow::<V>::create(child, work, Some(placement)).map_err(EditorError::other)
        })
    }

    /// Opens a window of this size at 96 dpi, with the editor that `build` makes.
    fn window<M: 'static, A: Editor>(
        &self,
        ui: &Ui<M>,
        (width, height): (f32, f32),
        build: impl FnOnce(&mut Ui<A::Msg>) -> Result<A, EditorError>,
    ) -> Result<EditorWindow, EditorError>
    where
        A::Msg: Clone,
    {
        // The editor says more in the title once it is there.
        let spec = PlatformSpec::new(file_name(&self.path)).size(Dip(width), Dip(height));
        open_editor(ui, spec, self.path.clone(), build)
    }
}
