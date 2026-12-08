use super::hierarchy::Hierarchy;
use crate::direction::{DirectionReading, use_direction};
use gfx_ui::build::{BuildContext, Widget};
use std::{cell::Cell, rc::Rc};

pub(super) struct KeyboardScope {
    pub direction: DirectionReading,
    pub is_content: bool,
    pub retiring: Cell<bool>,
}

impl KeyboardScope {
    pub fn new(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        is_content: bool,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        let scope = Rc::new(Self {
            direction: use_direction(ctx, owner)?,
            is_content,
            retiring: Cell::new(false),
        });
        let hierarchy = ctx.window_shared(Hierarchy::default);
        if let Some(hierarchy) = hierarchy.upgrade() {
            hierarchy.register_group(ctx, owner.id(), &scope)?;
        }
        Ok(scope)
    }

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.prepare(ctx)
    }
}
