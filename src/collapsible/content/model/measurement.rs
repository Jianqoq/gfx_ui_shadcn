use super::size::Axis;
use crate::collapsible::CollapsibleContentDimensions;
use gfx_ui::{ids::ElementId, layout::LayoutTree, lib::taffy::BoxSizing};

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
        let body_bottom = match body_id {
            Some(id) => {
                let body = tree.node(id)?;
                let top = body.location_in_parent().y;
                let body = body.layout();
                top + (body.size.height + body.margin.bottom)
                    .max(body.scrollable_overflow_rect.bottom)
            }
            None => 0.0,
        };
        let height =
            (body_bottom - layout.border.top).max(layout.padding.top) + layout.padding.bottom;
        let width = (layout.size.width - layout.border.left - layout.border.right)
            .max(layout.scrollable_overflow_rect.right - layout.border.left)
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
}
