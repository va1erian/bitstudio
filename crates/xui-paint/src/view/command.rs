//! The commands the menus and shortcuts raise that need no data of their own.

/// A menu command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Command {
    // Edit.
    /// Cut the selection.
    Cut,
    /// Copy the selection.
    Copy,
    /// Copy every visible layer of the selection.
    CopyMerged,
    /// Paste as a floating selection.
    Paste,
    /// Paste into a new layer.
    PasteNewLayer,
    /// Paste into a new image.
    PasteNewImage,
    /// Erase the selected pixels.
    EraseSelection,
    /// Fill the selection with the primary colour.
    FillSelection,
    /// Invert the selection.
    InvertSelection,
    /// Select the whole image.
    SelectAll,
    /// Drop the selection.
    Deselect,
    // View.
    /// Zoom in.
    ZoomIn,
    /// Zoom out.
    ZoomOut,
    /// Fit the image to the window.
    ZoomToWindow,
    /// Show the image at 100%.
    ActualSize,
    /// Toggle the pixel grid (drawn from 800%).
    PixelGrid,
    /// Show or hide the lines between 8x8 tiles.
    TileGrid,
    /// Show or hide the Tile Layout panel.
    TileLayout,
    // Image.
    /// Crop to the selection.
    CropToSelection,
    /// Resize the image, scaling its pixels.
    ResizeImage,
    /// Mirror the image left to right.
    FlipHorizontal,
    /// Mirror the image top to bottom.
    FlipVertical,
    /// Rotate the image a quarter turn clockwise.
    Rotate90Cw,
    /// Rotate the image a quarter turn anticlockwise.
    Rotate90Ccw,
    /// Rotate the image half a turn.
    Rotate180,
    /// Merge every layer into one.
    Flatten,
    // Layers.
    /// Add a transparent layer.
    AddLayer,
    /// Delete the active layer.
    DeleteLayer,
    /// Duplicate the active layer.
    DuplicateLayer,
    /// Merge the active layer into the one below.
    MergeLayerDown,
    /// Move the active layer up.
    MoveLayerUp,
    /// Move the active layer down.
    MoveLayerDown,
    /// Mirror the active layer left to right.
    FlipLayerHorizontal,
    /// Mirror the active layer top to bottom.
    FlipLayerVertical,
    /// Open the layer's properties.
    LayerProperties,
    // Adjustments.
    /// Invert the colours of the layer.
    InvertColors,
    /// Turn the layer to greys.
    BlackAndWhite,
    /// Tint the layer sepia.
    Sepia,
    /// Brightness and contrast, with a preview.
    BrightnessContrast,
    /// Hue and saturation, with a preview.
    HueSaturation,
    // The palette.
    /// Open the dialog that loads and saves palettes.
    Palettes,
    /// Make the palette the colours of the finished picture.
    PaletteFromPicture,
    /// Restore the palette a new editor has.
    DefaultPalette,
    /// Give every pixel the nearest colour of the palette.
    MatchPalette,
}

impl Command {
    /// Every command, in menu order.
    pub const ALL: [Command; 44] = [
        Command::Cut,
        Command::Copy,
        Command::CopyMerged,
        Command::Paste,
        Command::PasteNewLayer,
        Command::PasteNewImage,
        Command::EraseSelection,
        Command::FillSelection,
        Command::InvertSelection,
        Command::SelectAll,
        Command::Deselect,
        Command::ZoomIn,
        Command::ZoomOut,
        Command::ZoomToWindow,
        Command::ActualSize,
        Command::PixelGrid,
        Command::TileGrid,
        Command::TileLayout,
        Command::CropToSelection,
        Command::ResizeImage,
        Command::FlipHorizontal,
        Command::FlipVertical,
        Command::Rotate90Cw,
        Command::Rotate90Ccw,
        Command::Rotate180,
        Command::Flatten,
        Command::AddLayer,
        Command::DeleteLayer,
        Command::DuplicateLayer,
        Command::MergeLayerDown,
        Command::MoveLayerUp,
        Command::MoveLayerDown,
        Command::FlipLayerHorizontal,
        Command::FlipLayerVertical,
        Command::LayerProperties,
        Command::InvertColors,
        Command::BlackAndWhite,
        Command::Sepia,
        Command::BrightnessContrast,
        Command::HueSaturation,
        Command::Palettes,
        Command::PaletteFromPicture,
        Command::DefaultPalette,
        Command::MatchPalette,
    ];

    /// Whether the layer stack allows the command: a layer count and the
    /// active layer's index decide Delete, Merge Down, Move and Flatten.
    pub const fn layer_ok(self, layers: usize, active: usize) -> bool {
        match self {
            Command::DeleteLayer | Command::Flatten => layers > 1,
            Command::MergeLayerDown | Command::MoveLayerDown => active > 0,
            Command::MoveLayerUp => active + 1 < layers,
            _ => true,
        }
    }

    /// Whether [`Command::layer_ok`] can say no, so a menu row must follow the
    /// layer stack.
    pub const fn needs_layers(self) -> bool {
        matches!(
            self,
            Command::DeleteLayer
                | Command::Flatten
                | Command::MergeLayerDown
                | Command::MoveLayerUp
                | Command::MoveLayerDown
        )
    }

    /// Whether the command acts on a selection and is disabled without one.
    pub const fn needs_selection(self) -> bool {
        matches!(
            self,
            Command::Cut
                | Command::Copy
                | Command::CopyMerged
                | Command::InvertSelection
                | Command::Deselect
                | Command::CropToSelection
        )
    }

    /// Whether the command pastes and is disabled with nothing to paste.
    pub const fn needs_clipboard(self) -> bool {
        matches!(
            self,
            Command::Paste | Command::PasteNewLayer | Command::PasteNewImage
        )
    }

    /// The name shown in the status bar.
    pub const fn label(self) -> &'static str {
        match self {
            Command::Cut => "Cut",
            Command::Copy => "Copy",
            Command::CopyMerged => "Copy Merged",
            Command::Paste => "Paste",
            Command::PasteNewLayer => "Paste into New Layer",
            Command::PasteNewImage => "Paste into New Image",
            Command::EraseSelection => "Erase Selection",
            Command::FillSelection => "Fill Selection",
            Command::InvertSelection => "Invert Selection",
            Command::SelectAll => "Select All",
            Command::Deselect => "Deselect All",
            Command::ZoomIn => "Zoom In",
            Command::ZoomOut => "Zoom Out",
            Command::ZoomToWindow => "Zoom to Window",
            Command::ActualSize => "Actual Size",
            Command::PixelGrid => "Pixel Grid",
            Command::TileGrid => "Tile Grid",
            Command::TileLayout => "Tile Layout",
            Command::CropToSelection => "Crop to Selection",
            Command::ResizeImage => "Resize",
            Command::FlipHorizontal => "Flip Horizontal",
            Command::FlipVertical => "Flip Vertical",
            Command::Rotate90Cw => "Rotate 90 Clockwise",
            Command::Rotate90Ccw => "Rotate 90 Counterclockwise",
            Command::Rotate180 => "Rotate 180",
            Command::Flatten => "Flatten",
            Command::AddLayer => "Add New Layer",
            Command::DeleteLayer => "Delete Layer",
            Command::DuplicateLayer => "Duplicate Layer",
            Command::MergeLayerDown => "Merge Layer Down",
            Command::MoveLayerUp => "Move Layer Up",
            Command::MoveLayerDown => "Move Layer Down",
            Command::FlipLayerHorizontal => "Flip Layer Horizontal",
            Command::FlipLayerVertical => "Flip Layer Vertical",
            Command::LayerProperties => "Layer Properties",
            Command::InvertColors => "Invert Colors",
            Command::BlackAndWhite => "Black and White",
            Command::Sepia => "Sepia",
            Command::BrightnessContrast => "Brightness / Contrast",
            Command::HueSaturation => "Hue / Saturation",
            Command::Palettes => "Palettes",
            Command::PaletteFromPicture => "Palette from Picture",
            Command::DefaultPalette => "Default Palette",
            Command::MatchPalette => "Match Palette",
        }
    }
}
