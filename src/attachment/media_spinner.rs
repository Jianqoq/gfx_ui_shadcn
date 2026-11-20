//! The source's important size on direct Spinner slots in vertical Attachment Media.
use crate::data;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
};
use std::rc::Rc;

pub(super) struct MediaSpinnerSizing {
    data: data::Reading,
    prepared: Option<(u64, u64, u64)>,
}

impl MediaSpinnerSizing {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> Self {
        Self {
            data: data::Reading::new(ctx, Rc::downgrade(&owner.get_base().get_redraw_signal())),
            prepared: None,
        }
    }

    pub fn prepare(
        &mut self,
        ctx: &mut BuildContext,
        owner: ElementId,
        vertical: bool,
    ) -> gfx_ui::errors::Result<()> {
        let next = vertical.then(|| {
            (
                ctx.tree.structure_generation(),
                self.data.presence_revision(),
                self.data.revision(),
            )
        });
        if self.prepared == next {
            return Ok(());
        }
        let mut declarations = Vec::new();
        if vertical {
            self.data.visit_source_children(ctx, owner, |child| {
                if self.data.matches(ctx, child, "slot", "spinner") {
                    declarations.push((child, [24.; 2]));
                }
            })?;
        }
        // Match the immediate source child, then project size while authored bindings
        // continue to update underneath. A wrapped graphic never receives the override.
        ctx.tree.set_owned_child_sizes(owner, declarations)?;
        self.prepared = next;
        Ok(())
    }
}
