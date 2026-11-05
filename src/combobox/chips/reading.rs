//! Input descendants resolve their nearest native Chips without a Root-wide multiselect flag.
use super::super::ComboboxContext;
use super::context::{self, ComboboxChipsContext};
use crate::direction::{DirectionReading, use_direction};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
};
use std::{cell::RefCell, rc::Rc};
#[derive(Clone)]
pub(in crate::combobox) struct Reading<T: Clone + PartialEq + 'static> {
    current: Rc<RefCell<Option<ComboboxChipsContext<T>>>>,
    direction: Rc<DirectionReading>,
    id: ElementId,
}
impl<T: Clone + PartialEq + 'static> Reading<T> {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Self> {
        Ok(Self {
            current: Rc::new(RefCell::new(None)),
            direction: Rc::new(use_direction(ctx, root)?),
            id: root.id(),
        })
    }
    pub fn prepare(&self, ctx: &mut BuildContext, root: &ComboboxContext<T>) -> anyhow::Result<()> {
        self.direction.prepare(ctx)?;
        let current = context::nearest(ctx, self.id)?;
        if let Some(chips) = &current {
            anyhow::ensure!(
                chips.root()?.same_owner(root),
                "Chips and Input belong to different Combobox roots"
            );
            chips.prepare(ctx)?;
        }
        self.current.replace(current);
        Ok(())
    }
    pub fn contains(&self, ctx: &BuildContext, target: ElementId) -> bool {
        let current = self.current.borrow().clone();
        current
            .and_then(|chips| chips.inner().ok())
            .is_some_and(|chips| {
                ctx.tree
                    .node(target)
                    .is_ok_and(|node| node.ancestors().any(|node| node.id() == chips.id))
            })
    }
    pub fn key(&self, event: &crate::text_field::TextKeyInput<'_>) -> anyhow::Result<bool> {
        let current = self.current.borrow().clone();
        current.map_or(Ok(false), |chips| {
            chips.key_input(self.id, event, self.direction.source().get_val())
        })
    }
    pub fn focus(&self, current: Option<ElementId>) -> anyhow::Result<Option<Option<ElementId>>> {
        let chips = self.current.borrow().clone();
        chips.map_or(Ok(None), |chips| chips.resolve_focus(current))
    }
}
