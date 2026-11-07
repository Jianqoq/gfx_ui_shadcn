//! Shared native label association, candidate publication and retirement.
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    input::MouseButton,
    semantics::SemanticTargets,
    var::StateCell,
};
use std::{cell::RefCell, rc::Rc};
/// Connect a static or dynamically built native control to its parent label after commit.
#[derive(Clone, Default)]
pub struct LabelLink {
    label: StateCell<Option<ElementId>>,
    target: StateCell<Option<ElementId>>,
    explicit_target: StateCell<bool>,
    requested_target: StateCell<Option<ElementId>>,
    implicit_allowed: StateCell<bool>,
    descendant_controls: Rc<RefCell<Vec<ElementId>>>,
    focused_control: StateCell<Option<(ElementId, bool)>>,
    focus_visible: StateCell<bool>,
    active: StateCell<bool>,
}
impl LabelLink {
    pub(crate) fn attach(
        &self,
        ctx: &mut BuildContext,
        id: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        // Both source Label roots carry select-none. Publish it once at mount so normal
        // reconfiguration cannot erase an explicit caller override on the root or child.
        ctx.provide_text_selection_style(
            id,
            gfx_ui::elements::TextSelectionStyle {
                user_select: Some(gfx_ui::elements::TextUserSelect::None),
                ..Default::default()
            },
        )?;
        self.label.set(Some(id));
        let link = self.clone();
        ctx.on_unmount(id, move |_| {
            link.active.set(false);
            link.descendant_controls.borrow_mut().clear();
            link.target.set(None);
            link.focused_control.set(None);
            link.focus_visible.set(false);
            Ok(())
        })?;
        Ok(())
    }
    pub(crate) fn rebind(&self, target: Option<ElementId>, implicit_control: bool) {
        self.active.set(true);
        self.explicit_target.set(target.is_some());
        self.requested_target.set(target);
        self.implicit_allowed.set(implicit_control);
        self.refresh_target();
    }
    fn refresh_target(&self) {
        let target = if !self.active.get_val() {
            None
        } else if self.explicit_target.get_val() {
            self.requested_target.get_val()
        } else if self.implicit_allowed.get_val() {
            self.descendant_controls.borrow().first().copied()
        } else {
            None
        };
        self.target.set_if_changed(target);
        self.refresh_focus();
    }
    fn refresh_focus(&self) {
        self.focus_visible.set_if_changed(
            self.active.get_val()
                && self.focused_control.get_val().is_some_and(|(id, visible)| {
                    visible && self.descendant_controls.borrow().contains(&id)
                }),
        );
    }
    fn clear_control_focus(&self, id: ElementId) {
        if self
            .focused_control
            .get_val()
            .is_some_and(|(owner, _)| owner == id)
        {
            self.focused_control.set(None);
        }
        self.refresh_focus();
    }
    pub(crate) fn install<W: Widget>(&self, ctx: &mut BuildContext, root: &mut W) {
        root.preserve_focus_on_pointer();
        let target = self.target.clone();
        let active = self.active.clone();
        root.on_clicked(ctx, MouseButton::Left, move |e| {
            if active.get_val() {
                if let Some(target) = target.get_val() {
                    if !e.request_focus_with_visibility(target, false) {
                        e.request_clear_focus();
                    }
                    e.request_activation(target);
                } else {
                    // Pointer focus preservation only bridges the label's deferred association.
                    // Plain/unavailable labels must still blur the old input as in the browser.
                    e.request_clear_focus();
                }
            }
            Ok(())
        });
    }
    /// Whether a connected descendant matches focus-visible, independently of the default target.
    pub fn focus_visible(&self) -> &StateCell<bool> {
        &self.focus_visible
    }

    /// Associate a non-editable native control without replacing its activation policy.
    pub fn connect<W: Widget>(
        &self,
        ctx: &mut BuildContext,
        control: &mut W,
    ) -> gfx_ui::errors::Result<()> {
        self.connect_control(ctx, control, false)
    }
    /// Editable text inputs retain their focus-visible affordance for pointer focus as in HTML.
    pub fn connect_text_input<W: Widget>(
        &self,
        ctx: &mut BuildContext,
        control: &mut W,
    ) -> gfx_ui::errors::Result<()> {
        self.connect_control(ctx, control, true)
    }
    fn connect_control<W: Widget>(
        &self,
        ctx: &mut BuildContext,
        control: &mut W,
        text_input: bool,
    ) -> gfx_ui::errors::Result<()> {
        let id = control.id();
        if self.label.get_val() == Some(id) {
            return Err(anyhow::anyhow!("A label cannot associate itself as its control").into());
        }
        let link = self.clone();
        // Register/authorize ownership before changing metadata. A rejected dynamic candidate must
        // leave the committed control's original label intact, not merely restore the parent link.
        ctx.on_unmount(id, move |_| {
            link.descendant_controls
                .borrow_mut()
                .retain(|&candidate| candidate != id);
            if link.requested_target.get_val() == Some(id) {
                link.requested_target.set(None);
            }
            link.clear_control_focus(id);
            link.refresh_target();
            Ok(())
        })?;
        // Relationship snapshots read current facts directly; no per-control subscription or
        // vector rebuild is needed during paint, hover, layout or an unrelated theme change.
        let target = self.target.clone();
        let label = self.label.clone();
        let active = self.active.clone();
        control.semantic_labelled_by(SemanticTargets::computed(move || {
            if active.get_val() && target.get_val() == Some(id) {
                label.get_val().into_iter().collect()
            } else {
                Vec::new()
            }
        }));
        let link = self.clone();
        control.on_mounted(ctx, move |event| {
            if link.active.get_val() {
                if let Some(label) = link.label.get_val()
                    && event.is_layout_descendant(id, label)
                    && !link.descendant_controls.borrow().contains(&id)
                {
                    link.descendant_controls.borrow_mut().push(id);
                }
                link.refresh_target();
            }
            Ok(())
        });
        let link = self.clone();
        control.on_focused(ctx, move |e| {
            if link.active.get_val() {
                link.focused_control
                    .set(Some((id, e.event.focus_visible || text_input)));
                link.refresh_focus();
            }
            Ok(())
        });
        let link = self.clone();
        control.on_blurred(ctx, move |_| {
            link.clear_control_focus(id);
            Ok(())
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        label::{Label, LabelProps},
        theme::Theme,
    };
    use gfx_ui::elements::Rect;
    #[test]
    fn removing_an_explicit_target_disconnects_a_plain_label() {
        gfx_ui::testing::with_build_context(|ctx| {
            let target = Rect::build(ctx).unwrap();
            let mut label = Label::build(ctx).unwrap();
            let theme = Theme::default();
            label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text: "Connected",
                        target: Some(target.id()),
                        ..Default::default()
                    },
                )
                .unwrap();
            assert_eq!(label.link.target.get_val(), Some(target.id()));
            label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text: "Plain",
                        ..Default::default()
                    },
                )
                .unwrap();
            assert_eq!(label.link.target.get_val(), None);
        });
    }
}
