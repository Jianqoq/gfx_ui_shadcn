//! Shared native label association, candidate publication and retirement.
mod model;
mod order;
mod relations;
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    input::MouseButton,
    interaction::FocusPolicy,
    var::StateCell,
};
use std::{cell::RefCell, rc::Rc};

/// A control resolved by the enclosing scope, with its corresponding focus behavior.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LabelTarget {
    pub id: ElementId,
    pub disabled: bool,
    pub force_focus_visible: bool,
}

/// Connect static or dynamically built native controls to their labels after commit.
#[derive(Clone, Default)]
pub struct LabelLink {
    model: Rc<model::Model>,
    relations: Rc<RefCell<Option<relations::Relation>>>,
}
impl LabelLink {
    pub(crate) fn attach(
        &self,
        ctx: &mut BuildContext,
        root: &impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        let id = root.id();
        self.model.order.borrow_mut().attach(ctx, root)?;
        // Source Label roots carry select-none; reconfiguration preserves an authored override.
        ctx.provide_text_selection_style(
            id,
            gfx_ui::elements::TextSelectionStyle {
                user_select: Some(gfx_ui::elements::TextUserSelect::None),
                ..Default::default()
            },
        )?;
        self.model.label.set(Some(id));
        self.relations
            .replace(Some(relations::Relation::new(ctx, root, &self.model)));
        let link = self.clone();
        ctx.on_unmount(id, move |_| {
            link.model.retire();
            link.relations.borrow_mut().take();
            Ok(())
        })?;
        let link = self.clone();
        let redraw = root.get_base().get_redraw_signal();
        ctx.on_layout_inputs_prepared(id, move |ctx| {
            // Project only after candidate commit/rollback. Mount chronology cannot describe
            // initial attachment, retained reorders, reparenting or source-null descendants.
            let changed = link.model.order.borrow_mut().prepare(ctx, id)?;
            if changed {
                let previous = link.model.target.get_val();
                link.model.refresh_target();
                if previous != link.model.target.get_val() {
                    redraw.set(true);
                }
            }
            link.relations.borrow().as_ref().unwrap().prepare(ctx)?;
            Ok(false)
        })?;
        Ok(())
    }
    pub(crate) fn use_native_reference(
        ctx: &mut BuildContext,
        owner: &mut impl Widget,
        authored_name: bool,
    ) -> gfx_ui::errors::Result<()> {
        Ok(relations::use_reference(
            ctx,
            owner,
            false,
            None,
            authored_name,
        )?)
    }

    pub(crate) fn use_generated_reference(
        ctx: &mut BuildContext,
        owner: &mut impl Widget,
        generated: bool,
    ) -> gfx_ui::errors::Result<()> {
        Ok(relations::use_reference(
            ctx, owner, generated, None, false,
        )?)
    }

    pub(crate) fn use_field_reference(
        ctx: &mut BuildContext,
        owner: &mut impl Widget,
        generated: bool,
        label: StateCell<Option<ElementId>>,
    ) -> gfx_ui::errors::Result<()> {
        Ok(relations::use_reference(
            ctx,
            owner,
            generated,
            Some(label),
            false,
        )?)
    }

    pub(crate) fn set_scope_target(&self, target: Option<LabelTarget>) {
        self.model.set_scope_target(target);
    }

    pub(crate) fn rebind_native(
        &self,
        target: Option<ElementId>,
        implicit_control: bool,
    ) -> gfx_ui::errors::Result<()> {
        self.relations
            .borrow()
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Label relationships have retired"))?
            .bind_explicit(target)?;
        self.rebind(target, implicit_control);
        Ok(())
    }

    pub(crate) fn rebind(&self, target: Option<ElementId>, implicit_control: bool) {
        self.model.rebind(target, implicit_control);
    }
    pub(crate) fn install<W: Widget>(&self, ctx: &mut BuildContext, root: &mut W) {
        root.preserve_focus_on_pointer();
        let model = self.model.clone();
        root.on_clicked(ctx, MouseButton::Left, move |event| {
            if model.active.get_val() {
                if let Some(target) = model.target.get_val() {
                    if !event.request_focus_with_visibility(target, false) {
                        event.request_clear_focus();
                    }
                    event.request_activation(target);
                } else {
                    // Preserve focus only while bridging a deferred association. Plain labels blur.
                    event.request_clear_focus();
                }
            }
            Ok(())
        });
    }
    pub(crate) fn install_focus_only<W: Widget>(
        &self,
        ctx: &mut BuildContext,
        root: &mut W,
        bindings: &Bindings,
    ) {
        // Base cancels pointer down even when a nested button owns the click. The
        // subtree policy keeps the current focus without taking the child's activation.
        let interaction = root.interaction_handle();
        if interaction.focus_policy() == FocusPolicy::Default {
            interaction.set_focus_policy(FocusPolicy::PreserveOnPointer);
            bindings.on_retire(move || {
                if interaction.focus_policy() == FocusPolicy::PreserveOnPointer {
                    interaction.set_focus_policy(FocusPolicy::Default);
                }
            });
        }
        let model = self.model.clone();
        root.on_clicked(ctx, MouseButton::Left, move |event| {
            if let Some((target, force_visible)) = model.focus_only_target()
                && !event.is_focused(target)
            {
                // The Base focus call on a native button requests a visible ring. The hidden
                // checkbox input redirects focus and inherits the previous owner's modality.
                let visible =
                    force_visible || event.build_context()?.focus_visible_element().is_some();
                event.request_focus_with_visibility(target, visible);
            }
            Ok(())
        });
    }

    /// Whether a connected descendant is focus-visible, independently of the default target.
    pub fn focus_visible(&self) -> &StateCell<bool> {
        &self.model.focus_visible
    }
    /// Associate a native control while preserving its focus and activation capabilities.
    pub fn connect<W: Widget>(
        &self,
        ctx: &mut BuildContext,
        control: &mut W,
    ) -> gfx_ui::errors::Result<()> {
        self.connect_control(ctx, control, false)
    }
    /// Editable inputs retain their focus-visible affordance for pointer focus as in HTML.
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
        self.model.order.borrow().validate(ctx)?;
        let id = control.id();
        if self.model.label.get_val() == Some(id) {
            return Err(anyhow::anyhow!("A label cannot associate itself as its control").into());
        }
        // Read-only owner validation precedes contributions and metadata. A failed candidate
        // cannot steal a committed control's label or append a native observer to that control.
        ctx.validate_owner(id)?;
        let targets = self
            .relations
            .borrow()
            .as_ref()
            .unwrap()
            .connect(ctx, id, text_input)?;
        self.model.order.borrow_mut().register(id);
        control.semantics_handle().set_associated_labels(targets);
        Ok(())
    }
}
#[cfg(test)]
mod tests;
