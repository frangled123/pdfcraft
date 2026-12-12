//! The shared ribbon mark, selected by the active theme.
use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

const MARK: &[u8] = include_bytes!("../../../docs/brand/ribbon-mark-light.svg");

const DARK: &[u8] = include_bytes!("../../../docs/brand/ribbon-mark-dark.svg");

/// The ribbon mark at `size`.
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let image = if ui.visuals().dark_mode { DARK } else { MARK };
    let _ = Picture::svg(crate::branding::fork_label("Independent ribbon suite").to_string(), image).extent(size).show(ui);
}
