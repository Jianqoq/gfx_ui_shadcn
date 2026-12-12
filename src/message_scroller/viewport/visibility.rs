//! Project registered targets through the measured scrollport using browser observer edges.
use crate::message_scroller::{
    controller::Controller,
    geometry::Visibility,
    observation::{Intersection, Observer},
};
use gfx_ui::{
    elements::ElementGeometry,
    ids::ElementId,
    layout::LayoutNode,
    lib::peniko::kurbo::{Affine, Rect, Vec2},
    scene::scene_ctx::PresentationFrame,
};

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

struct Sample {
    key: ElementId,
    bounds: Rect,
    area: f64,
}

impl Sample {
    fn intersection(&self, client: Rect) -> Option<Intersection> {
        let b = self.bounds;
        if b.x1 < client.x0 || b.x0 > client.x1 || b.y1 < client.y0 || b.y0 > client.y1 {
            return None;
        }
        // The observer compares the clipped area with the original border box.
        // Edge contact intersects at ratio zero. An intersecting empty target counts as full.
        let clipped = b.intersect(client);
        let area = clipped.width() * clipped.height();
        Some(if area >= self.area {
            Intersection::Full
        } else if area >= self.area * 0.5 {
            Intersection::Half
        } else if area >= self.area * 0.01 {
            Intersection::Partial
        } else {
            Intersection::Contact
        })
    }
}

pub(super) struct Observed(Vec<Sample>);

impl Observed {
    pub fn new(direct_count: usize) -> Self {
        Self(Vec::with_capacity(direct_count))
    }

    pub fn record(
        &mut self,
        key: ElementId,
        original: Option<Rect>,
        clipped: Option<Rect>,
        offset: Vec2,
    ) {
        if let (Some(original), Some(bounds)) = (original, clipped) {
            self.0.push(Sample {
                key,
                bounds: bounds + offset,
                area: original.width() * original.height(),
            });
        }
    }

    pub fn project(
        &self,
        model: &Controller<ElementId>,
        observer: &mut Observer,
        client: Rect,
        horizontal: f64,
    ) -> Visibility {
        let layout = model
            .layout()
            .expect("the viewport has reconciled its rows");
        let options = model.options();
        let top =
            client.y0 + layout.scroll_top + options.scroll_margin + options.previous_item_peek;
        // Chromium collapses a client consumed by rootMargin at the reading line.
        let port = Rect::new(
            client.x0 + horizontal,
            top,
            client.x1 + horizontal,
            (client.y1 + layout.scroll_top).max(top),
        );
        observer.intersections.clear();
        for sample in &self.0 {
            if let Some(band) = sample.intersection(port) {
                observer.intersections.insert(sample.key, band);
            }
        }
        observer.commit();
        layout.visibility_with(
            options.scroll_margin,
            options.previous_item_peek,
            |_, row| {
                row.message_id
                    .as_deref()
                    .is_some_and(|id| observer.visible(model, id))
            },
        )
    }
}
