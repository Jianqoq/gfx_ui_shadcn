//! Retained Sonner row and caller-owned native content.
mod button;
mod gesture;
mod pose;
mod presentation;
mod skin;
mod transitions;

use super::{
    SonnerKind,
    model::{Model, Record},
    state::CustomContent,
};
use crate::{bindings::Bindings, direction::Direction, theme::Theme};
use button::{Part, RowButton};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildId, DynChildren, DynMutationOutcome, DynMutationTicket, Rect, Svg, Text},
    ids::ElementId,
    macros::component,
    semantics::{SemanticRole, SemanticTargets, SemanticText},
    text::TextAlign,
    var::StateCell,
};
use skin::{Palette, styled};
use std::rc::{Rc, Weak};

struct Mounted {
    recipe: CustomContent,
    child: DynChildId,
}
struct Pending {
    mount: Option<Mounted>,
    receipt: DynMutationTicket,
}

#[component(hierarchy:root {body {icon {status spinner} content {title description custom} cancel action} close ring},
    initialize:initialize,prepare:prepare)]
pub(super) struct SonnerRow {
    // The pose scales/translates the whole notice, including caller-owned descendants.
    #[child]
    #[view_transform]
    #[opacity]
    pub root: Rect,
    #[child]
    #[opacity]
    body: Rect,
    #[child]
    icon: Rect,
    #[child]
    status: Svg,
    #[child]
    spinner: crate::spinner::Spinner,
    #[child]
    content: Rect,
    #[child]
    title: Text,
    #[child]
    description: Text,
    #[child]
    custom: DynChildren,
    #[child]
    cancel: RowButton,
    #[child]
    action: RowButton,
    #[child]
    #[overlay]
    close: RowButton,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    model: Option<Weak<Model>>,
    #[default(None)]
    record: Option<Rc<Record>>,
    #[default(None)]
    shown_icon: Option<SonnerKind>,
    #[default(None)]
    direction: Option<Direction>,
    #[default(None)]
    mounted: Option<Mounted>,
    #[default(None)]
    pending: Option<Pending>,
}
impl SonnerRow {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        model: &Rc<Model>,
        record: &Rc<Record>,
    ) -> gfx_ui::errors::Result<()> {
        let owner = self.id();
        let lease = RowLease {
            record: Rc::downgrade(record),
            owner,
        };
        ctx.on_unmount(owner, move |_| {
            drop(lease);
            Ok(())
        })?;
        record.owner.set(Some(owner));
        self.model = Some(Rc::downgrade(model));
        self.record = Some(record.clone());

        let drag = StateCell::new(gesture::DragValue::default());
        gesture::install(
            ctx,
            owner,
            [self.close.id(), self.cancel.id(), self.action.id()],
            model,
            record,
            &drag,
        )?;
        self.bind_motion(ctx, theme, model, record, &drag)?;
        self.connect_hover(ctx, model);

        let scope = &self.bindings;
        let tokens = theme.tokens.clone();
        let props = model.props.clone();
        let notice = record.notice.clone();
        let palette = scope.cell(
            [tokens.dependency(), props.dependency(), notice.dependency()],
            move || Palette::resolve(tokens.get_val(), &props.get_ref(), &notice.get_ref()),
        );
        let props = model.props.clone();
        let notice = record.notice.clone();
        let styled = scope.cell([props.dependency(), notice.dependency()], move || {
            styled(&props.get_ref(), &notice.get_ref())
        });
        self.bind_skin(ctx, theme, palette.as_state(), styled.as_state());
        self.bind_content(
            ctx,
            theme,
            model,
            record,
            palette.as_state(),
            styled.as_state(),
        )?;
        for (button, part) in [
            (&mut self.close, Part::Close),
            (&mut self.cancel, Part::Cancel),
            (&mut self.action, Part::Action),
        ] {
            button.configure(ctx, theme, model, record, palette.as_state(), part)?;
        }
        self.close.automation_id("sonner-close");
        self.cancel.automation_id("sonner-cancel");
        self.action.automation_id("sonner-action");
        self.icon.automation_id("sonner-icon");
        self.title.automation_id("sonner-title");
        self.description.automation_id("sonner-description");
        self.root
            .automation_id(format!("sonner-{}", record.notice.get_ref().id))
            .semantic_role(SemanticRole::ListItem);
        let notice = record.notice.clone();
        self.root.accessible_name(SemanticText::computed(move || {
            notice.get_ref().title.clone()
        }));
        let description = self.description.id();
        self.root
            .semantic_described_by(SemanticTargets::computed(move || vec![description]));
        Ok(())
    }

    fn connect_hover(&mut self, ctx: &mut BuildContext, model: &Rc<Model>) {
        // Motion can move a toast under a stationary pointer. The move observer only
        // sees input deltas, while these callbacks see the reconciled native hit path.
        let store = Rc::downgrade(model);
        self.root.on_hovered(ctx, move |e| {
            if let Some(model) = store.upgrade() {
                model.reconcile_pointer(e.pointer());
            }
            Ok(())
        });
        let store = Rc::downgrade(model);
        self.root.on_hovered_out(ctx, move |e| {
            if let Some(model) = store.upgrade() {
                model.reconcile_pointer(e.pointer());
            }
            Ok(())
        });
    }

    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let (Some(model), Some(row)) = (
            self.model.as_ref().and_then(Weak::upgrade),
            self.record.as_ref(),
        ) else {
            return Ok(());
        };
        let notice = row.notice.get_ref().clone();
        let direction = model.props.get_ref().direction;
        if self.direction != Some(direction) {
            let align = if direction == Direction::Rtl {
                TextAlign::Right
            } else {
                TextAlign::Left
            };
            self.title.align(align);
            self.description.align(align);
            self.direction = Some(direction);
        }
        if self.shown_icon != Some(notice.kind) {
            if let Some(icon) = skin::icon(notice.kind) {
                self.status.data(&icon)?;
            }
            self.shown_icon = Some(notice.kind);
        }
        if let Some(pending) = self.pending.take() {
            match pending.receipt.outcome() {
                DynMutationOutcome::Pending => {
                    self.pending = Some(pending);
                    return Ok(());
                }
                DynMutationOutcome::Committed { .. } => self.mounted = pending.mount,
                _ => {}
            }
        }
        let recipe = notice.custom.as_ref();
        let unchanged = match (&self.mounted, recipe) {
            (Some(old), Some(new)) => Rc::ptr_eq(&old.recipe.0, &new.0),
            (None, None) => true,
            _ => false,
        };
        if !unchanged {
            let handle = self.custom.handle();
            let mut batch = handle.batch();
            if let Some(current) = &self.mounted {
                batch.remove(current.child).map_err(anyhow::Error::new)?;
            }
            let mount = if let Some(recipe) = recipe {
                Some(Mounted {
                    recipe: recipe.clone(),
                    child: (recipe.0)(&mut batch)?,
                })
            } else {
                None
            };
            self.pending = Some(Pending {
                mount,
                receipt: handle.submit(batch).map_err(anyhow::Error::new)?,
            });
        }
        Ok(())
    }
}

struct RowLease {
    record: Weak<Record>,
    owner: ElementId,
}
impl Drop for RowLease {
    fn drop(&mut self) {
        if let Some(record) = self.record.upgrade()
            && record.owner.get() == Some(self.owner)
        {
            record.owner.set(None);
        }
    }
}

#[cfg(test)]
mod tests;
