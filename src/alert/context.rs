//! Stable inherited colors and structural action membership; hidden mounted actions still count.
use crate::style::Style;
use gfx_ui::{
    Color,
    build::BuildContext,
    ids::ElementId,
    layout::LayoutTreeScope,
    var::{StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::Rc,
};
#[derive(Default)]
struct Scope {
    owner: RefCell<Option<(ElementId, LayoutTreeScope)>>,
    foreground: StateCell<Color>,
    description: StateCell<Color>,
    muted: StateCell<Color>,
    style: StateCell<Style>,
    icon: StateCell<bool>,
    convenience_icon: Cell<bool>,
    authored_icon: Cell<bool>,
    action: StateCell<bool>,
    actions: RefCell<HashSet<ElementId>>,
}
#[derive(Clone, Default)]
pub struct AlertContext(Rc<Scope>);
impl AlertContext {
    pub fn foreground(&self) -> StateCell<Color> {
        self.0.foreground.clone()
    }
    pub fn description_color(&self) -> StateCell<Color> {
        self.0.description.clone()
    }
    pub fn muted_foreground(&self) -> StateCell<Color> {
        self.0.muted.clone()
    }
    pub fn has_icon(&self) -> bool {
        self.0.icon.get_val()
    }
    pub fn has_action(&self) -> bool {
        self.0.action.get_val()
    }
    pub(super) fn set_owner(&self, ctx: &BuildContext, id: ElementId) {
        self.0.owner.replace(Some((id, ctx.tree.scope().clone())));
    }
    pub(super) fn owner(&self) -> Option<ElementId> {
        self.0.owner.borrow().as_ref().map(|(id, _)| *id)
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        if let Some((id, window)) = self.0.owner.borrow().as_ref() {
            anyhow::ensure!(
                window == ctx.tree.scope(),
                "Alert context belongs to another window"
            );
            anyhow::ensure!(ctx.tree.has_node(*id), "Alert context has retired");
        }
        Ok(())
    }
    pub(super) fn set_colors(&self, foreground: Color, description: Color, muted: Color) {
        // Publish one palette before observers run; a reentrant replacement must not see or
        // overwrite a partially updated combination of title/description colors.
        batch(|| {
            self.0.foreground.set_if_changed(foreground);
            self.0.description.set_if_changed(description);
            self.0.muted.set_if_changed(muted);
        });
    }
    pub(super) fn set_icon(&self, icon: bool) {
        self.0.convenience_icon.set(icon);
        self.update_icon();
    }
    pub(super) fn set_authored_icon(&self, icon: bool) {
        self.0.authored_icon.set(icon);
        self.update_icon();
    }
    fn update_icon(&self) {
        self.0
            .icon
            .set_if_changed(self.0.convenience_icon.get() || self.0.authored_icon.get());
    }
    pub(super) fn set_style(&self, style: Style) {
        self.0.style.set_if_changed(style);
    }
    pub(super) fn style(&self) -> StateCell<Style> {
        self.0.style.clone()
    }
    pub(super) fn has_icon_source(&self) -> StateCell<bool> {
        self.0.icon.clone()
    }
    pub(super) fn has_action_source(&self) -> StateCell<bool> {
        self.0.action.clone()
    }
    fn action(&self, id: ElementId, present: bool) {
        let any = {
            let mut actions = self.0.actions.borrow_mut();
            if present {
                actions.insert(id);
            } else {
                actions.remove(&id);
            }
            !actions.is_empty()
        };
        self.0.action.set_if_changed(any);
    }
    fn same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
#[derive(Clone, Default)]
pub(super) struct ActionMembership(Rc<RefCell<Option<(AlertContext, ElementId)>>>);
impl ActionMembership {
    pub fn join(&self, context: &AlertContext, id: ElementId) {
        if self
            .0
            .borrow()
            .as_ref()
            .is_some_and(|(old, key)| old.same(context) && *key == id)
        {
            return;
        }
        self.clear();
        *self.0.borrow_mut() = Some((context.clone(), id));
        context.action(id, true);
    }
    pub fn clear(&self) {
        let old = self.0.borrow_mut().take();
        if let Some((context, id)) = old {
            context.action(id, false);
        }
    }
}
