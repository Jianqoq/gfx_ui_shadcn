//! Authored native submitters resolve their associated form on activation.
use super::*;
use gfx_ui::{interaction::component_event::Activated, var::StateCell};
use std::{collections::HashSet, ops::ControlFlow};

pub(in crate::form) struct Submitter {
    pub(in crate::form) id: ElementId,
    pub(in crate::form) entry: Option<(String, String)>,
    pub(in crate::form) no_validate: bool,
}

enum Action {
    Submit(Submitter),
    Reset,
}

pub(crate) struct FormButton {
    id: ElementId,
    action: Action,
    association: Option<FormContext>,
    ancestry: crate::data::Reading,
    registry: Weak<Registry>,
    disabled: StateCell<bool>,
}

impl FormButton {
    pub(crate) fn new(
        ctx: &mut BuildContext,
        id: ElementId,
        props: ButtonFormProps<'_>,
        disabled: StateCell<bool>,
    ) -> Rc<Self> {
        let action = match props.button_type {
            ButtonType::Submit => Action::Submit(Submitter {
                id,
                entry: props
                    .name
                    .filter(|name| !name.is_empty())
                    .map(|name| (name.to_owned(), props.value.to_owned())),
                no_validate: props.no_validate,
            }),
            ButtonType::Reset => Action::Reset,
            ButtonType::Button => unreachable!("inert Button has no form action"),
        };
        let registry = ctx.window_shared(Registry::default);
        let ancestry = crate::data::Reading::new(ctx, Weak::new());
        let button = Rc::new(Self {
            id,
            action,
            association: props.owner.cloned(),
            ancestry,
            registry: registry.clone(),
            disabled,
        });
        if matches!(button.action, Action::Submit(_)) {
            registry
                .upgrade()
                .unwrap()
                .buttons
                .borrow_mut()
                .insert(id, Rc::downgrade(&button));
        }
        button
    }

    fn owner(&self, ctx: &BuildContext) -> anyhow::Result<Option<FormContext>> {
        if !ctx.tree.has_node(self.id) {
            return Ok(None);
        }
        if let Some(association) = &self.association {
            return Ok(association
                .model()
                .ok()
                .filter(|form| ctx.tree.has_node(form.owner))
                .map(|_| association.clone()));
        }
        let Some(registry) = self.registry.upgrade() else {
            return Ok(None);
        };
        registry.source_form(ctx, &self.ancestry, self.id)
    }

    pub(crate) fn activate(&self, event: &mut EventCtx<Activated>) -> anyhow::Result<()> {
        if self.disabled.get_val() {
            return Ok(());
        }
        let Some(form) = self.owner(&event.build_context()?)? else {
            return Ok(());
        };
        match &self.action {
            Action::Submit(submitter) => {
                let (_, focus) = form.submit_with(&event.build_context()?, Some(submitter))?;
                if let Some(field) = focus
                    && let Some(id) = field.focus
                {
                    // Focusing a Base checkbox after pointer submission does not start
                    // keyboard-visible focus. Native text-editor validation retains its policy.
                    let pointer = matches!(
                        event.event.source,
                        gfx_ui::interaction::component_event::ActivationSource::Pointer { .. }
                    );
                    event.request_focus_with_visibility(id, !field.logical || !pointer);
                }
            }
            Action::Reset => {
                form.reset(event)?;
            }
        }
        Ok(())
    }
}

impl Drop for FormButton {
    fn drop(&mut self) {
        if let Some(registry) = self.registry.upgrade() {
            let mut buttons = registry.buttons.borrow_mut();
            if buttons
                .get(&self.id)
                .is_some_and(|button| std::ptr::eq(button.as_ptr(), self))
            {
                buttons.remove(&self.id);
            }
        }
    }
}

pub(super) fn first_submitter(
    form: &Model,
    ctx: &BuildContext,
) -> anyhow::Result<Option<ElementId>> {
    let Some(registry) = form.registry.upgrade() else {
        return Ok(None);
    };
    let live: Vec<_> = registry
        .buttons
        .borrow()
        .values()
        .filter_map(Weak::upgrade)
        .collect();
    let mut candidates = HashSet::new();
    for button in live {
        if button
            .owner(ctx)?
            .is_some_and(|owner| std::ptr::eq(owner.0.as_ptr(), form))
        {
            // A disabled first candidate still blocks implicit submission.
            candidates.insert(button.id);
        }
    }
    if candidates.len() <= 1 {
        return Ok(candidates.into_iter().next());
    }
    form.visit_order(ctx, |id| {
        if candidates.contains(&id) {
            ControlFlow::Break(id)
        } else {
            ControlFlow::Continue(())
        }
    })
}
