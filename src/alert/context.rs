//! Stable palette, configuration and prepared source selector values.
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
    rc::Rc,
};
#[derive(Default)]
struct Scope {
    owner: RefCell<Option<(ElementId, LayoutTreeScope)>>,
    foreground: StateCell<Color>,
    description: StateCell<Color>,
    description_tint: StateCell<Option<Color>>,
    muted: StateCell<Color>,
    style: StateCell<Style>,
    icon: StateCell<bool>,
    convenience_icon: Cell<bool>,
    authored_icon: Cell<bool>,
    action: StateCell<bool>,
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
    pub(super) fn description_tint(&self) -> StateCell<Option<Color>> {
        self.0.description_tint.clone()
    }
    pub fn muted_foreground(&self) -> StateCell<Color> {
        self.0.muted.clone()
    }
    pub fn has_icon(&self) -> bool {
        self.0.icon.get_val()
    }
    /// Effective action-slot presence from the latest native layout preparation.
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
    pub(super) fn set_colors(&self, foreground: Color, tint: Option<Color>, muted: Color) {
        // Publish one palette before observers run; a reentrant replacement must not see or
        // overwrite a partially updated combination of title/description colors.
        batch(|| {
            self.0.foreground.set_if_changed(foreground);
            self.0.description.set_if_changed(tint.unwrap_or(muted));
            self.0.description_tint.set_if_changed(tint);
            self.0.muted.set_if_changed(muted);
        });
    }
    pub(super) fn set_icon(&self, icon: bool) {
        self.0.convenience_icon.set(icon);
        self.update_icon();
    }
    pub(super) fn set_structure(&self, authored_icon: bool, action: bool) {
        batch(|| {
            self.0.authored_icon.set(authored_icon);
            self.update_icon();
            self.0.action.set_if_changed(action);
        });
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
}
