//! A standalone checkbox registers its boolean Field value alongside its native input.
use super::field::{
    CheckboxFieldAsyncValidator, CheckboxFieldState, CheckboxFieldStatus,
    CheckboxFieldValidationPolicy, CheckboxValidationCompletion, Configuration, Field, Input,
    Owner, Validator,
};
use crate::{
    checkable::CheckableContext,
    field::{FieldError, FieldErrorState},
    form::{Control, ControlOwner, FormContext, ValidationMode},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    scene::event_ctx::EventCtx,
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

pub type CheckboxFieldValidator = Validator<bool>;
pub type CheckboxAsyncValidator = CheckboxFieldAsyncValidator<bool>;
pub type CheckboxValidationPolicy = CheckboxFieldValidationPolicy<bool>;

pub struct CheckboxFieldOptions<'a> {
    /// The Field name overrides the name assigned to the control by Form::bind.
    pub name: Option<&'a str>,
    pub state: &'a CheckboxFieldState,
    pub mode: ValidationMode,
    pub validate: Option<CheckboxFieldValidator>,
}

pub struct CheckboxFieldConfiguration<'a> {
    pub(super) options: CheckboxFieldOptions<'a>,
    pub(super) policy: CheckboxValidationPolicy,
}

impl<'a> CheckboxFieldOptions<'a> {
    pub fn with_validation(
        self,
        policy: CheckboxValidationPolicy,
    ) -> CheckboxFieldConfiguration<'a> {
        CheckboxFieldConfiguration {
            options: self,
            policy,
        }
    }
}

impl<'a> From<CheckboxFieldOptions<'a>> for CheckboxFieldConfiguration<'a> {
    fn from(options: CheckboxFieldOptions<'a>) -> Self {
        options.with_validation(Default::default())
    }
}

#[derive(Clone)]
pub struct CheckboxFieldContext {
    pub status: StateCell<CheckboxFieldStatus>,
    pub errors: FieldErrorState,
    binding: Weak<Standalone>,
}

impl CheckboxFieldContext {
    fn binding(&self) -> anyhow::Result<Rc<Standalone>> {
        self.binding
            .upgrade()
            .filter(|binding| binding.alive.get())
            .ok_or_else(|| anyhow::anyhow!("Checkbox Field has retired"))
    }

    pub fn configure_error(
        &self,
        ctx: &mut BuildContext,
        theme: &Theme,
        error: &mut FieldError,
    ) -> gfx_ui::errors::Result<()> {
        let binding = self.binding()?;
        binding.validate_owner(ctx)?;
        error.configure_messages(ctx, theme, &self.errors)?;
        binding.field.error_target.set_if_changed(Some(error.id()));
        Ok(())
    }

    pub fn set_error_target(&self, target: Option<ElementId>) -> anyhow::Result<()> {
        self.binding()?.field.error_target.set_if_changed(target);
        Ok(())
    }

    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        let binding = self.binding()?;
        binding.validate_owner(ctx)?;
        binding.field.validate(&*binding, ctx)
    }

    pub fn owns_validation(&self, completion: &CheckboxValidationCompletion) -> bool {
        self.binding()
            .is_ok_and(|binding| binding.field.owns(completion))
    }

    pub fn apply_validation(&self, completion: CheckboxValidationCompletion) -> bool {
        self.binding().is_ok_and(|binding| {
            if binding.field.complete(completion) {
                binding.redraw();
                true
            } else {
                false
            }
        })
    }

    pub fn apply_errors<E>(
        &self,
        event: &mut EventCtx<E>,
        errors: Vec<String>,
    ) -> anyhow::Result<()> {
        let binding = self.binding()?;
        let ctx = event.build_context()?;
        binding.validate_owner(&ctx)?;
        if let Some(config) = binding.field.configuration() {
            config.state.errors.set(errors);
            binding.field.prepare(&*binding, &ctx)?;
        }
        if let Some(form) = binding.bound_form()
            && let Some((target, visible)) = form.field_error_focus(&ctx)?
        {
            event.request_focus_with_visibility(target, visible);
        }
        Ok(())
    }
}

#[derive(Clone, Default)]
struct Sources {
    checked: StateCell<bool>,
    field_disabled: StateCell<bool>,
    input_disabled: StateCell<bool>,
}

pub(super) struct Standalone {
    slot: Rc<Slot>,
    alive: Cell<bool>,
    sources: RefCell<Sources>,
    pub field: Field<bool, bool>,
}

impl Standalone {
    fn validate_owner(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(self.alive.get(), "Checkbox Field has retired");
        anyhow::ensure!(
            &self.slot.scope == ctx.tree.scope(),
            "Checkbox Field belongs to another window"
        );
        ctx.validate_owner(self.slot.id)
    }

    pub fn configure(
        self: &Rc<Self>,
        configuration: CheckboxFieldConfiguration<'_>,
        checked: &StateCell<bool>,
        field_disabled: StateCell<bool>,
        input_disabled: &StateCell<bool>,
    ) {
        self.sources.replace(Sources {
            checked: checked.clone(),
            field_disabled,
            input_disabled: input_disabled.clone(),
        });
        let CheckboxFieldConfiguration { options, policy } = configuration;
        let binding = Rc::downgrade(self);
        self.field.configure(
            &checked.get_val(),
            options.name.map(str::to_owned),
            Some(Configuration {
                form: None,
                state: options.state.clone(),
                mode: options.mode,
                validate: options.validate,
                policy,
            }),
            move || {
                if let Some(binding) = binding.upgrade() {
                    binding.redraw();
                }
            },
        );
    }

    fn redraw(&self) {
        if let Some(signal) = self.slot.redraw.upgrade() {
            signal.set(true);
        }
    }

    pub fn context(self: &Rc<Self>) -> CheckboxFieldContext {
        CheckboxFieldContext {
            status: self.field.status.clone(),
            errors: self.field.errors.clone(),
            binding: Rc::downgrade(self),
        }
    }

    pub fn name(&self) -> &State<Option<String>> {
        self.field.name()
    }
}

impl Owner<bool> for Standalone {
    fn with_value<R>(&self, read: impl FnOnce(&bool) -> R) -> R {
        let checked = self.sources.borrow().checked.get_val();
        read(&checked)
    }

    fn field_disabled(&self) -> bool {
        self.sources.borrow().field_disabled.get_val()
    }

    fn field_inputs(&self, ctx: &BuildContext) -> anyhow::Result<Vec<Input>> {
        self.validate_owner(ctx)?;
        let context = self.slot.input.clone();
        Ok(vec![Input {
            owner: self.slot.id,
            snapshot: context.form_snapshot(None)?,
            context,
        }])
    }

    fn bound_form(&self) -> Option<FormContext> {
        self.slot.form.form()
    }

    fn blur_value(&self) -> anyhow::Result<Option<bool>> {
        Ok(Some(self.slot.input.form_snapshot(None)?.checked))
    }
}

struct SlotLease(Weak<Slot>);

impl Drop for SlotLease {
    fn drop(&mut self) {
        if let Some(slot) = self.0.upgrade() {
            slot.clear();
        }
    }
}

pub(super) struct Slot {
    id: ElementId,
    scope: LayoutTreeScope,
    form: ControlOwner,
    input: CheckableContext,
    redraw: Weak<Cell<bool>>,
    binding: RefCell<Weak<Standalone>>,
}

impl Slot {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget, input: CheckableContext) -> Rc<Self> {
        Rc::new(Self {
            id: owner.id(),
            scope: ctx.tree.scope().clone(),
            form: ControlOwner::new(ctx, owner.id()),
            input,
            redraw: Rc::downgrade(&owner.get_base().get_redraw_signal()),
            binding: RefCell::default(),
        })
    }

    pub fn attach(self: &Rc<Self>, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let lease = SlotLease(Rc::downgrade(self));
        Ok(ctx.on_unmount(self.id, move |_| {
            drop(lease);
            Ok(())
        })?)
    }

    pub fn candidate(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        options: &CheckboxFieldConfiguration<'_>,
    ) -> anyhow::Result<Rc<Standalone>> {
        let binding = self.binding().unwrap_or_else(|| {
            Rc::new(Standalone {
                slot: self.clone(),
                alive: Cell::new(true),
                sources: RefCell::default(),
                field: Field::default(),
            })
        });
        binding.validate_owner(ctx)?;
        let callback = Rc::downgrade(&binding);
        binding
            .field
            .prepare_configuration(ctx, self.id, &options.policy, move || {
                if let Some(binding) = callback.upgrade() {
                    binding.field.deadline_reached();
                }
            })?;
        Ok(binding)
    }

    pub fn install(&self, binding: &Rc<Standalone>) {
        self.binding.replace(Rc::downgrade(binding));
    }

    pub fn clear(&self) {
        if let Some(binding) = self.binding.take().upgrade() {
            binding.alive.set(false);
            binding.field.retire();
        }
    }

    pub fn binding(&self) -> Option<Rc<Standalone>> {
        self.binding
            .borrow()
            .upgrade()
            .filter(|binding| binding.alive.get())
    }

    /// Read the current Field binding even when the physical control was bound before reconfiguration.
    pub fn form_control(self: &Rc<Self>, control: Control) -> Control {
        let values = Rc::downgrade(self);
        let commits = values.clone();
        let submission = values.clone();
        control.with_validation(
            move |name| {
                let binding = values.upgrade()?.binding()?;
                if binding.sources.borrow().input_disabled.get_val() {
                    return None;
                }
                let name = binding
                    .name()
                    .get_ref()
                    .clone()
                    .or_else(|| name.map(str::to_owned));
                Some((name, Rc::new(binding.with_value(|value| *value))))
            },
            move |ctx, values| {
                if let Some(binding) = commits.upgrade().and_then(|slot| slot.binding()) {
                    binding.field.commit(&*binding, ctx, values, true, false)?;
                }
                Ok(())
            },
            Some(Rc::new(move || {
                let binding = submission.upgrade()?.binding()?;
                Some(if binding.sources.borrow().input_disabled.get_val() {
                    None
                } else {
                    binding.field.error()
                })
            })),
        )
    }
}
