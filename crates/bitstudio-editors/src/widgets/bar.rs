//! The first bar of an editor.

use xui_core::arrange::{Build, Layout, LayoutExt, vertical_separator};
use xui_core::widget::Button;
use xui_core::{Dip, Insets};

/// A bar with `tools`, the button that saves and what the host adds in the `corner`. The tools
/// are a layout that wraps, so that all of it is in sight in a narrow tab too.
pub(crate) fn first_bar<M: 'static>(
    tools: Layout<M>,
    save: Build<Button<M>, M>,
    corner: Option<Layout<M>>,
) -> Layout<M> {
    // In a row beside the others, the tools would get the height of one line.
    let bar = tools
        .padding(Insets::new(Dip(8.0), Dip(8.0), Dip(8.0), Dip(2.0)))
        .child(vertical_separator().height(24))
        .child(save);
    match corner {
        Some(corner) => bar.child(corner),
        None => bar,
    }
}
