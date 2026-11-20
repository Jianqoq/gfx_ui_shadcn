//! Intrinsic metrics for the fixed-size browser text entry control.
use crate::theme::FONT_INTER;
use skrifa::{
    FontRef, MetadataProvider,
    instance::{LocationRef, Size},
};
use std::sync::OnceLock;

struct InlineMetrics {
    x_advance: f32,
    font_extent: f32,
}

/// Natural content width for a single-line editor with the HTML default of 20 columns.
/// Chrome on Windows uses the rounded fallback advance and font-wide X extent for this face.
/// Box padding, borders and the available space belong to the surrounding layout.
pub(super) fn inline_size(font_size: f32) -> f32 {
    const DEFAULT_COLUMNS: f32 = 20.0;
    static INTER: OnceLock<InlineMetrics> = OnceLock::new();
    let metrics = INTER.get_or_init(|| {
        let font = FontRef::new(FONT_INTER).expect("bundled Inter is valid OpenType");
        let size = Size::new(1.0);
        let location = LocationRef::default();
        let x = font.charmap().map('x').expect("bundled Inter provides x");
        let bounds = font
            .metrics(size, location)
            .bounds
            .expect("bundled Inter provides font bounds");
        let x_advance = font
            .glyph_metrics(size, location)
            .advance_width(x)
            .expect("bundled Inter provides horizontal advances");
        InlineMetrics {
            x_advance,
            font_extent: bounds.x_max - bounds.x_min,
        }
    });
    (DEFAULT_COLUMNS - 1.0) * (metrics.x_advance * font_size).round()
        + (metrics.font_extent * font_size).round()
}
