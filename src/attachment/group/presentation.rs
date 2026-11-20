//! Convert committed presentation boxes to the scrollport's logical inline coordinates.
use gfx_ui::{
    ids::ElementId, layout::LayoutTree, lib::peniko::kurbo::Rect,
    scene::scene_ctx::PresentationFrame,
};

pub(super) struct InlineSpace {
    pub(super) origin: f32,
    pub(super) left: f32,
    pub(super) right: f32,
    pub(super) rtl: bool,
}

impl InlineSpace {
    pub(super) fn span(&self, bounds: Rect) -> Option<(f32, f32)> {
        let origin = f64::from(self.origin);
        let span = if self.rtl {
            let end = f64::from(self.right) - origin;
            ((end - bounds.x1) as f32, (end - bounds.x0) as f32)
        } else {
            let start = origin - f64::from(self.left);
            ((start + bounds.x0) as f32, (start + bounds.x1) as f32)
        };
        (span.0.is_finite() && span.1.is_finite() && (span.1 - span.0).is_finite()).then_some(span)
    }

    pub(super) fn width(&self) -> f32 {
        (self.right - self.left).max(0.)
    }
}

pub(super) fn overflow_end(
    frame: &PresentationFrame,
    tree: &LayoutTree,
    root: ElementId,
    inline: &InlineSpace,
    stack: &mut Vec<ElementId>,
) -> gfx_ui::errors::Result<f32> {
    stack.clear();
    stack.extend(tree.node(root)?.child_ids());
    let mut end: f32 = 0.;
    while let Some(id) = stack.pop() {
        let node = tree.node(id)?;
        if !node.is_visible() {
            continue;
        }
        let Some(geometry) = frame.geometry(id) else {
            continue;
        };
        let Some(bounds) = frame.border_bounds_in(id, root) else {
            continue;
        };
        if let Some((_, far)) = inline.span(bounds) {
            end = end.max(far);
        }
        // The containing border box encloses the descendant clip's padding box.
        if !geometry.clips_children {
            stack.extend(node.child_ids());
        }
    }
    Ok(end)
}

#[cfg(test)]
mod tests;
