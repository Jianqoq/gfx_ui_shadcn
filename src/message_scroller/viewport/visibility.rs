//! Project registered targets through the measured scrollport using browser observer edges.
use crate::message_scroller::{
    controller::Controller,
    geometry::{Row, Visibility},
};
use gfx_ui::{
    elements::ElementGeometry,
    ids::ElementId,
    layout::LayoutNode,
    lib::peniko::kurbo::{Affine, Rect},
    scene::scene_ctx::PresentationFrame,
};
use std::collections::{HashMap, HashSet};

pub(super) struct ClipProjection<'a> {
    pub frame: &'a PresentationFrame,
    pub viewport: ElementId,
    pub to_window: Affine,
    pub to_viewport: Affine,
}

impl ClipProjection<'_> {
    pub fn clips<'a>(
        &'a self,
        ancestors: impl Iterator<Item = LayoutNode<'a>> + 'a,
    ) -> impl Iterator<Item = ElementGeometry> + 'a {
        ancestors
            .take_while(|node| node.id() != self.viewport)
            .filter_map(|node| self.frame.geometry(node.id()))
            .filter(|geometry| geometry.clips_children)
    }

    pub fn bounds(
        &self,
        id: ElementId,
        bounds: Option<Rect>,
        clips: impl IntoIterator<Item = ElementGeometry>,
    ) -> Option<Rect> {
        // A separately presented subtree is outside the explicit observer root.
        let mut bounds = bounds?;
        self.frame.geometry(id)?;
        let mut basis = None;
        for clip in clips {
            let mapped = (clip.transform.inverse() * basis.unwrap_or(self.to_window))
                .transform_rect_bbox(bounds);
            let padding = clip.padding_box;
            let x0 = mapped.x0.max(padding.x0);
            let y0 = mapped.y0.max(padding.y0);
            let x1 = mapped.x1.min(padding.x1);
            let y1 = mapped.y1.min(padding.y1);
            // An edge contact is observable, a disjoint rectangle is not.
            if x1 < x0 || y1 < y0 {
                return None;
            }
            bounds = Rect::new(x0, y0, x1, y1);
            basis = Some(clip.transform);
        }
        Some(basis.map_or(bounds, |basis| {
            (self.to_viewport * basis).transform_rect_bbox(bounds)
        }))
    }
}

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
