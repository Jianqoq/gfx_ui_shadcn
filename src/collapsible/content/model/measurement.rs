use super::size::Axis;
use crate::collapsible::CollapsibleContentDimensions;
use gfx_ui::{
    ids::ElementId,
    layout::LayoutTree,
    lib::taffy::{BoxSizing, Layout},
};

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Measurement {
    pub dimensions: CollapsibleContentDimensions,
    width_target: f32,
    height_target: f32,
}

impl Measurement {
    pub fn read(
        tree: &LayoutTree,
        panel_id: ElementId,
        body_id: Option<ElementId>,
    ) -> anyhow::Result<Self> {
        let panel = tree.node(panel_id)?;
        let layout = panel.layout();
        // The viewport height is the animated property. Project the expanded reach from the
        // retained body in panel coordinates, so the current viewport cannot cap the next target.
        let height = content_reach(tree, layout, body_id)?.height;
        let width = (layout.size.width - layout.border.left - layout.border.right)
            .max(layout.scrollable_overflow_rect.right() - layout.border.left)
            .max(0.0);
        // The animated width resolves toward the authored open box. Overflow belongs in
        // the scroll measurement but must not expand that box and snap back at completion.
        let (width_target, height_target) = if panel.style().box_sizing == BoxSizing::ContentBox {
            (
                (layout.size.width
                    - layout.padding.left
                    - layout.padding.right
                    - layout.border.left
                    - layout.border.right)
                    .max(0.0),
                (height - layout.padding.top - layout.padding.bottom).max(0.0),
            )
        } else {
            (
                layout.size.width,
                height + layout.border.top + layout.border.bottom,
            )
        };
        anyhow::ensure!(
            width.is_finite()
                && height.is_finite()
                && width_target.is_finite()
                && height_target.is_finite(),
            "Collapsible panel has invalid dimensions"
        );
        Ok(Self {
            dimensions: CollapsibleContentDimensions { width, height },
            width_target,
            height_target,
        })
    }

    pub fn target(self, axis: Axis) -> f32 {
        match axis {
            Axis::Width => self.width_target,
            Axis::Height => self.height_target,
        }
    }

    pub fn read_scroll(
        tree: &LayoutTree,
        panel_id: ElementId,
        body_id: Option<ElementId>,
    ) -> anyhow::Result<CollapsibleContentDimensions> {
        let layout = tree.node(panel_id)?.layout();
        let reach = content_reach(tree, layout, body_id)?;
        // A fixed Panel can be larger than its children, or clip a body with a larger scroll
        // extent. CSS scrollWidth/scrollHeight include the padding but exclude borders and
        // the space taken by a scrollbar.
        let width = (layout.size.width
            - layout.border.left
            - layout.border.right
            - layout.scrollbar_size.width)
            .max(layout.scrollable_overflow_rect.right() - layout.border.left)
            .max(reach.width)
            .max(0.0);
        let height = (layout.size.height
            - layout.border.top
            - layout.border.bottom
            - layout.scrollbar_size.height)
            .max(layout.scrollable_overflow_rect.bottom() - layout.border.top)
            .max(reach.height)
            .max(0.0);
        anyhow::ensure!(
            width.is_finite() && height.is_finite(),
            "Collapsible panel has invalid scroll dimensions"
        );
        Ok(CollapsibleContentDimensions { width, height })
    }
}

fn content_reach(
    tree: &LayoutTree,
    panel: &Layout,
    body_id: Option<ElementId>,
) -> anyhow::Result<CollapsibleContentDimensions> {
    let (right, bottom) = if let Some(id) = body_id {
        let body = tree.node(id)?;
        let origin = body.location_in_parent();
        let body = body.layout();
        (
            origin.x
                + (body.size.width + body.margin.right).max(body.scrollable_overflow_rect.right()),
            origin.y
                + (body.size.height + body.margin.bottom)
                    .max(body.scrollable_overflow_rect.bottom()),
        )
    } else {
        (0.0, 0.0)
    };
    Ok(CollapsibleContentDimensions {
        width: (right - panel.border.left).max(panel.padding.left) + panel.padding.right,
        height: (bottom - panel.border.top).max(panel.padding.top) + panel.padding.bottom,
    })
}
