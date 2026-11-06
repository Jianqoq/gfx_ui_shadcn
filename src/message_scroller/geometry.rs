//! Source geometry translated from the pinned @shadcn/react Message Scroller.
//! Element identity is independent of optional data-message-id text: duplicates, anonymous
//! rows, and replacement elements must not be collapsed into one registry entry.
use std::collections::HashSet;

pub const SCROLL_POSITION_EPSILON: f64 = 0.5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlockPadding {
    pub start: f64,
    pub end: f64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollAlign {
    #[default]
    Start,
    Center,
    End,
    Nearest,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scrollable {
    pub start: bool,
    pub end: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Visibility {
    pub current_anchor_id: Option<String>,
    pub visible_message_ids: Vec<String>,
}
/// One direct native content child, excluding the internal tail spacer. `top` is measured
/// relative to the viewport in unscrolled content coordinates, not relative to content padding.
#[derive(Clone, Debug, PartialEq)]
pub struct Row<K> {
    pub key: K,
    pub message_id: Option<String>,
    pub scroll_anchor: bool,
    pub top: f64,
    pub height: f64,
}
impl<K> Row<K> {
    pub fn bottom(&self) -> f64 {
        self.top + self.height
    }
    fn identified(&self) -> Option<&str> {
        self.message_id.as_deref().filter(|id| !id.is_empty())
    }
}
/// Actual native metrics. Scroll height includes the tail spacer; content bottom and edge
/// detection deliberately exclude it, so an anchored turn never invents unread messages.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout<K> {
    pub viewport_height: f64,
    pub scroll_height: f64,
    pub scroll_top: f64,
    pub padding: BlockPadding,
    pub spacer_mounted: bool,
    pub row_gap: f64,
    pub rows: Vec<Row<K>>,
}
impl<K> Layout<K> {
    /// Reject invalid native measurements before the controller mutates state. Signed element
    /// coordinates are valid (margins/overflow); physical extents and CSS padding are nonnegative.
    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            [
                self.viewport_height,
                self.scroll_height,
                self.padding.start,
                self.padding.end
            ]
            .into_iter()
            .all(|v| v.is_finite() && v >= 0.)
                && self.scroll_top.is_finite()
                && self.row_gap.is_finite(),
            "Message Scroller metrics must be finite with nonnegative physical extents"
        );
        anyhow::ensure!(
            self.rows.iter().all(|row| row.top.is_finite()
                && row.height.is_finite()
                && row.height >= 0.
                && row.bottom().is_finite()),
            "Message Scroller row bounds must be finite with nonnegative height"
        );
        Ok(())
    }
    pub fn maximum_scroll_top(&self) -> f64 {
        (self.scroll_height - self.viewport_height).max(0.)
    }
    pub fn content_bottom(&self) -> f64 {
        self.rows
            .iter()
            .fold(self.padding.start + self.padding.end, |bottom, row| {
                bottom.max(row.bottom() + self.padding.end)
            })
    }
    pub fn scrollable(&self, edge_threshold: f64) -> Scrollable {
        Scrollable {
            start: self.scroll_top > edge_threshold,
            end: self.content_bottom() - self.scroll_top - self.viewport_height > edge_threshold,
        }
    }
    /// The source uses content padding for alignment only while its spacer is registered.
    /// Removing that part must not accidentally leave stale insets in programmatic commands.
    pub fn target(&self, row: &Row<K>, align: ScrollAlign, margin: f64) -> f64 {
        let padding = if self.spacer_mounted {
            self.padding
        } else {
            BlockPadding::default()
        };
        let start = || row.top - padding.start - margin;
        let end = || row.bottom() - self.viewport_height + padding.end + margin;
        match align {
            ScrollAlign::Start => start(),
            ScrollAlign::Center => {
                row.top
                    - padding.start
                    - ((self.viewport_height - padding.start - padding.end).max(0.) - row.height)
                        / 2.
                    - margin
            }
            ScrollAlign::End => end(),
            ScrollAlign::Nearest => {
                if row.top >= self.scroll_top + padding.start
                    && row.bottom() <= self.scroll_top + self.viewport_height - padding.end
                {
                    self.scroll_top
                } else if row.top < self.scroll_top + padding.start {
                    start()
                } else {
                    end()
                }
            }
        }
    }
    /// Tail space exists only to make an anchor reachable. Ceil the spacer, never the target:
    /// rounding scroll targets would break the source's half-pixel settling tolerance.
    pub fn tail_spacer(&self, target: f64) -> f64 {
        (target + self.viewport_height - self.content_bottom())
            .ceil()
            .max(0.)
    }
    pub fn spacer_margin_top(&self, height: f64) -> f64 {
        if height > 0. { -self.row_gap } else { 0. }
    }
    pub fn first_visible(&self) -> Option<&Row<K>> {
        self.rows.iter().find(|row| {
            row.identified().is_some()
                && row.bottom() > self.scroll_top
                && row.top < self.scroll_top + self.viewport_height
        })
    }
    /// Source fallback for a layout without an observer rectangle.
    pub fn visibility(&self, margin: f64, previous_item_peek: f64) -> Visibility {
        let reading_line = self.scroll_top + margin + previous_item_peek;
        let viewport_bottom = self.scroll_top + self.viewport_height;
        self.visibility_with(margin, previous_item_peek, |_, row| {
            row.bottom() > reading_line && row.top < viewport_bottom
        })
    }
    pub(super) fn visibility_with(
        &self,
        margin: f64,
        previous_item_peek: f64,
        mut intersects: impl FnMut(usize, &Row<K>) -> bool,
    ) -> Visibility {
        let reading_line = self.scroll_top + margin + previous_item_peek;
        let mut state = Visibility::default();
        for (index, row) in self.rows.iter().enumerate() {
            let Some(id) = row.identified() else { continue };
            if intersects(index, row) {
                state.visible_message_ids.push(id.to_owned());
            }
            if row.scroll_anchor && row.top <= reading_line + SCROLL_POSITION_EPSILON {
                state.current_anchor_id = Some(id.to_owned());
            }
        }
        state
    }
    pub fn last_anchor(&self) -> Option<&Row<K>> {
        self.rows.iter().rfind(|row| row.scroll_anchor)
    }
    pub fn new_anchor(&self, previous_item_count: usize) -> Option<&Row<K>> {
        self.rows
            .iter()
            .skip(previous_item_count)
            .find(|row| row.scroll_anchor)
    }
    pub fn multiple_new_anchors(&self, previous_item_count: usize) -> bool {
        self.rows
            .iter()
            .skip(previous_item_count)
            .filter(|row| row.scroll_anchor)
            .take(2)
            .count()
            > 1
    }
}
impl<K: Eq + std::hash::Hash> Layout<K> {
    pub fn unhandled_anchor(&self, handled: &HashSet<K>) -> Option<&Row<K>> {
        self.rows
            .iter()
            .find(|row| row.scroll_anchor && !handled.contains(&row.key))
    }
}

#[cfg(test)]
mod tests;
