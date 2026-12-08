//! Project registered targets through the measured scrollport using browser observer edges.
use crate::message_scroller::{
    controller::Controller,
    geometry::{Row, Visibility},
};
use gfx_ui::{ids::ElementId, lib::peniko::kurbo::Rect};
use std::collections::{HashMap, HashSet};

pub(super) struct Observed {
    pub direct: Vec<Option<Rect>>,
    pub nested: Vec<(ElementId, Rect)>,
}

impl Observed {
    pub fn new(direct_count: usize) -> Self {
        Self {
            direct: Vec::with_capacity(direct_count),
            nested: Vec::new(),
        }
    }

    pub fn project(
        &self,
        model: &Controller<ElementId>,
        targets: &HashMap<ElementId, Row<ElementId>>,
        client: Rect,
        horizontal: f64,
    ) -> Visibility {
        let layout = model
            .layout()
            .expect("the viewport has reconciled its rows");
        let options = model.options();
        let left = client.x0 + horizontal;
        let right = client.x1 + horizontal;
        let top =
            client.y0 + layout.scroll_top + options.scroll_margin + options.previous_item_peek;
        // Chromium collapses a client consumed by rootMargin at the reading line.
        let bottom = (client.y1 + layout.scroll_top).max(top);
        let intersects =
            |row: Rect| row.x1 >= left && row.x0 <= right && row.y1 >= top && row.y0 <= bottom;
        debug_assert_eq!(layout.rows.len(), self.direct.len());
        let direct = layout
            .rows
            .iter()
            .zip(&self.direct)
            .filter_map(|(row, rect)| rect.is_some_and(intersects).then_some(row));
        let nested = self
            .nested
            .iter()
            .filter(|(_, rect)| intersects(*rect))
            .filter_map(|(key, _)| targets.get(key));
        // The source observes the registered element and publishes the visible message IDs in
        // direct-child order. A duplicate reads the winner's visibility, even outside the client.
        let visible: HashSet<_> = direct
            .chain(nested)
            .filter_map(|row| {
                let id = row.message_id.as_deref()?;
                (model.registered_key(id) == Some(&row.key)).then_some(id)
            })
            .collect();
        layout.visibility_with(
            options.scroll_margin,
            options.previous_item_peek,
            |_, row| {
                row.message_id
                    .as_deref()
                    .is_some_and(|id| visible.contains(id))
            },
        )
    }
}
