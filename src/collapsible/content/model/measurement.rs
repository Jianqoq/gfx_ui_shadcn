use crate::collapsible::CollapsibleContentDimensions;
use gfx_ui::{ids::ElementId, layout::LayoutTree, lib::taffy::BoxSizing};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Measurement {
    pub dimensions: CollapsibleContentDimensions,
    pub target: f32,
}

impl Measurement {
    pub fn read(
        tree: &LayoutTree,
        panel_id: ElementId,
        body_id: ElementId,
    ) -> anyhow::Result<Self> {
        let panel = tree.node(panel_id)?;
        let body = tree.node(body_id)?;
        let body_top = body.location_in_parent().y;
        let body = body.layout();
        let layout = panel.layout();
        let padding = layout.padding.top + layout.padding.bottom;
        let borders = layout.border.top + layout.border.bottom;
        // The viewport height is the animated property. Project the expanded reach from the
        // retained body in panel coordinates, so the current viewport cannot cap the next target.
        let body_bottom = body_top
            + (body.size.height + body.margin.bottom).max(body.scrollable_overflow_rect.bottom);
        let height =
            (body_bottom - layout.border.top).max(layout.padding.top) + layout.padding.bottom;
        let width = (layout.size.width - layout.border.left - layout.border.right)
            .max(layout.scrollable_overflow_rect.right - layout.border.left)
            .max(0.0);
        let target = if panel.style().box_sizing == BoxSizing::ContentBox {
            (height - padding).max(0.0)
        } else {
            height + borders
        };
        anyhow::ensure!(
            width.is_finite() && height.is_finite() && target.is_finite(),
            "Collapsible panel has invalid dimensions"
        );
        Ok(Self {
            dimensions: CollapsibleContentDimensions { width, height },
            target,
        })
    }
}
