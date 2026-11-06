//! Project observed rows through the measured scrollport using browser observer edges.
use crate::message_scroller::{
    Options,
    geometry::{Layout, Visibility},
};
use gfx_ui::lib::peniko::kurbo::Rect;

/// Row rectangles and the translated client are in the same unscrolled viewport coordinates.
pub(super) fn project<K>(
    layout: &Layout<K>,
    options: Options,
    client: Rect,
    horizontal: f64,
    rows: &[Option<Rect>],
) -> Visibility {
    let left = client.x0 + horizontal;
    let right = client.x1 + horizontal;
    let top = client.y0 + layout.scroll_top + options.scroll_margin + options.previous_item_peek;
    // Chromium's root margin can consume the whole client height. Its observation rectangle
    // then collapses at the reading line and still intersects a target that touches that edge.
    let bottom = (client.y1 + layout.scroll_top).max(top);
    layout.visibility_with(
        options.scroll_margin,
        options.previous_item_peek,
        |index, _| {
            rows[index].is_some_and(|row| {
                row.x1 >= left && row.x0 <= right && row.y1 >= top && row.y0 <= bottom
            })
        },
    )
}
