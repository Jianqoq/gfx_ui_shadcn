//! Native form ownership, successful-entry ordering, constraint focus and cancellable actions.
mod model;
mod validation;
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    ids::ElementId,
    macros::component,
    scene::event_ctx::EventCtx,
};
pub(crate) use model::{ControlOwner, button::FormButton};
pub use validation::{FormFieldValues, ValidationMode};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonType {
    #[default]
    Button,
    Submit,
    Reset,
}

/// Native form behavior of a button, including an authored button root.
#[derive(Clone, Copy, Default)]
pub struct ButtonFormProps<'a> {
    pub button_type: ButtonType,
    /// Explicit form association. By default, the closest source Form owns the button.
    pub owner: Option<&'a FormContext>,
    pub name: Option<&'a str>,
    pub value: &'a str,
    /// Skip constraints for this submitter.
    pub no_validate: bool,
}

impl ButtonFormProps<'_> {
    pub(crate) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        if let Some(owner) = self.owner {
            owner.model()?.validate(ctx)?;
        }
        Ok(())
    }
}

use std::rc::Rc;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormData {
    pub entries: Vec<(String, String)>,
}
impl FormData {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
    pub fn get_all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.entries
            .iter()
            .filter(move |(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValidationError {
    ValueMissing,
    RangeUnderflow,
    RangeOverflow,
    StepMismatch,
    Custom(String),
}
#[derive(Clone, Debug, Default)]
pub struct FieldSnapshot {
    pub entries: Vec<(String, String)>,
    pub error: Option<ValidationError>,
    pub focus_target: Option<ElementId>,
}
type Read = Rc<dyn Fn(Option<&str>) -> anyhow::Result<FieldSnapshot>>;
#[derive(Clone)]
pub struct Control {
    scope: gfx_ui::layout::LayoutTreeScope,
    blocker: bool,
    explicit_editor_owner: bool,
    read: Read,
    validation: Option<validation::Registration>,
    logical_owner: Option<Rc<dyn Fn() -> Option<ElementId>>>,
    reset: Option<Rc<dyn Fn() -> anyhow::Result<()>>>,
}
impl Control {
    pub fn new(
        ctx: &BuildContext,
        read: impl Fn(Option<&str>) -> anyhow::Result<FieldSnapshot> + 'static,
    ) -> Self {
        Self {
            scope: ctx.tree.scope().clone(),
            blocker: false,
            explicit_editor_owner: false,
            read: Rc::new(read),
            validation: None,
            logical_owner: None,
            reset: None,
        }
    }
    pub fn blocks_implicit_submission(mut self, blocks: bool) -> Self {
        self.blocker = blocks;
        self
    }
    pub(crate) fn with_explicit_editor_owner(mut self) -> Self {
        self.explicit_editor_owner = true;
        self
    }

    pub(crate) fn with_logical_validation_owner(
        mut self,
        owner: impl Fn() -> Option<ElementId> + 'static,
    ) -> Self {
        self.logical_owner = Some(Rc::new(owner));
        self
    }

    pub(crate) fn with_validation(
        mut self,
        value: impl Fn(Option<&str>) -> validation::Value + 'static,
        commit: impl Fn(&BuildContext, &FormFieldValues) -> anyhow::Result<()> + 'static,
        submission: Option<validation::SubmitValidity>,
    ) -> Self {
        self.validation = Some(validation::Registration::new(value, commit, submission));
        self
    }

    /// Native value owners opt into reset; app-controlled models keep their published value.
    pub fn with_reset(mut self, reset: impl Fn() -> anyhow::Result<()> + 'static) -> Self {
        self.reset = Some(Rc::new(reset));
        self
    }
}
pub trait FormControl: Widget {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<Control>;
}
#[derive(Clone, Copy, Default)]
pub struct FieldProps<'a> {
    pub name: Option<&'a str>,
}
#[derive(Clone, Copy, Default)]
pub struct FormProps {
    pub no_validate: bool,
    pub default_submitter: Option<ElementId>,
}
#[derive(Default)]
pub struct FormEvent {
    canceled: bool,
    submitter: Option<ElementId>,
    field_values: FormFieldValues,
}
impl FormEvent {
    pub fn submitter(&self) -> Option<ElementId> {
        self.submitter
    }

    /// Values from the named logical Base fields at the time of submission.
    pub fn field_values(&self) -> &FormFieldValues {
        &self.field_values
    }

    pub fn cancel(&mut self) {
        self.canceled = true;
    }
}
pub type SubmitHandler = Rc<dyn Fn(&FormData, &mut FormEvent) -> anyhow::Result<()>>;
pub type ResetHandler = Rc<dyn Fn(&mut FormEvent) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct FormEvents {
    pub on_submit: Option<SubmitHandler>,
    pub on_reset: Option<ResetHandler>,
}
#[derive(Clone)]
pub struct FormContext(std::rc::Weak<model::Model>);
impl FormContext {
    fn model(&self) -> anyhow::Result<Rc<model::Model>> {
        self.0
            .upgrade()
            .filter(|m| m.alive())
            .ok_or_else(|| anyhow::anyhow!("Form has retired"))
    }
    pub fn bind<W: FormControl>(
        &self,
        ctx: &mut BuildContext,
        widget: &W,
        props: FieldProps<'_>,
    ) -> anyhow::Result<()> {
        self.bind_control(ctx, widget, props, widget.form_control(ctx)?)
    }
    pub fn bind_control(
        &self,
        ctx: &mut BuildContext,
        widget: &impl Widget,
        props: FieldProps<'_>,
        control: Control,
    ) -> anyhow::Result<()> {
        self.model()?.bind(ctx, widget.id(), props, control)
    }
    pub fn data(&self, ctx: &BuildContext) -> anyhow::Result<FormData> {
        Ok(self.model()?.collect(ctx)?.0)
    }
    pub fn field_values(&self, ctx: &BuildContext) -> anyhow::Result<FormFieldValues> {
        self.model()?.field_values(ctx)
    }

    pub(crate) fn submit_attempted(&self) -> bool {
        self.model().is_ok_and(|model| model.submit_attempted.get())
    }

    pub(crate) fn field_error_focus(
        &self,
        ctx: &BuildContext,
    ) -> anyhow::Result<Option<(ElementId, bool)>> {
        let model = self.model()?;
        if model.submitted.replace(false) {
            Ok(model.collect_with(ctx, None)?.1.and_then(|invalid| {
                // Logical controls inherit the current modality when an error moves focus.
                invalid.focus.map(|target| {
                    (
                        target,
                        !invalid.logical || ctx.focus_visible_element().is_some(),
                    )
                })
            }))
        } else {
            Ok(None)
        }
    }

    pub fn check_validity(&self, ctx: &BuildContext) -> anyhow::Result<bool> {
        Ok(self.model()?.collect(ctx)?.1.is_none())
    }
    /// Validate and request focus for the first invalid control.
    pub fn report_validity<E>(&self, event: &mut EventCtx<E>) -> anyhow::Result<bool> {
        let (_, invalid) = self.model()?.collect(&event.build_context()?)?;
        if let Some(id) = invalid.and_then(|invalid| invalid.focus) {
            event.request_focus_with_visibility(id, true);
        }
        Ok(invalid.is_none())
    }

    pub fn submit<E>(&self, event: &mut EventCtx<E>) -> anyhow::Result<bool> {
        let (submitted, focus) = self.submit_in(&event.build_context()?)?;
        if let Some(id) = focus {
            event.request_focus_with_visibility(id, true);
        }
        Ok(submitted)
    }

    fn submit_in(&self, ctx: &BuildContext) -> anyhow::Result<(bool, Option<ElementId>)> {
        self.submit_with(ctx, None)
            .map(|(submitted, invalid)| (submitted, invalid.and_then(|field| field.focus)))
    }

    fn submit_with(
        &self,
        ctx: &BuildContext,
        submitter: Option<&model::button::Submitter>,
    ) -> anyhow::Result<(bool, Option<model::InvalidField>)> {
        let model = self.model()?;
        let configuration = model.configuration();
        let validate =
            !configuration.0.no_validate && !submitter.is_some_and(|button| button.no_validate);
        if validate {
            model.commit_validation(ctx)?;
        }
        let (data, invalid) = model.collect_with(ctx, submitter)?;
        if validate && let Some(target) = invalid {
            return Ok((false, Some(target)));
        }
        let mut details = FormEvent {
            submitter: submitter.map(|button| button.id),
            field_values: model.field_values(ctx)?,
            ..Default::default()
        };
        if let Some(handler) = configuration.1.on_submit {
            handler(&data, &mut details)?;
        }
        self.model()?;
        model.submitted.set(!details.canceled);
        Ok((!details.canceled, None))
    }
    pub fn reset<E>(&self, event: &mut EventCtx<E>) -> anyhow::Result<bool> {
        let model = self.model()?;
        let mut details = FormEvent::default();
        if let Some(handler) = model.configuration().1.on_reset {
            handler(&mut details)?;
        }
        if details.canceled {
            return Ok(false);
        }
        self.model()?.reset(&event.build_context()?)?;
        Ok(true)
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct Form {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    model: Option<Rc<model::Model>>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl Form {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let model = model::Model::new(ctx, self.id());
        let owner = model.clone();
        self.bindings.on_retire(move || owner.retire());
        self.model = Some(model);
        Ok(())
    }
    pub fn context(&self) -> FormContext {
        FormContext(Rc::downgrade(self.model.as_ref().unwrap()))
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        props: FormProps,
        events: FormEvents,
    ) -> anyhow::Result<()> {
        let model = self.model.as_ref().unwrap();
        model.validate(ctx)?;
        // Root cause fix: a rejected candidate must not retire a committed form's callbacks.
        ctx.validate_owner(self.id())?;
        model.configure(props, events);
        Ok(())
    }
}
pub(crate) fn submit_from_control<E>(event: &mut EventCtx<E>, id: ElementId) -> anyhow::Result<()> {
    let owner = {
        let mut ctx = event.build_context()?;
        model::registered_owner(&mut ctx, id)?
    };
    if let Some(owner) = owner {
        let action = owner.model()?.implicit_action(&event.build_context()?)?;
        run_implicit_action(event, owner, action)?;
    }
    Ok(())
}

/// Base Checkbox clicks only an actual default submitter. It never applies the
/// text editor's no-button fallback, including when the form has zero blockers.
pub(crate) fn activate_default_submitter<E>(
    event: &mut EventCtx<E>,
    id: ElementId,
) -> anyhow::Result<()> {
    let owner = model::checkable_owner(&mut event.build_context()?, id)?;
    if let Some(owner) = owner {
        let action = owner.model()?.default_submitter(&event.build_context()?)?;
        run_implicit_action(event, owner, action)?;
    }
    Ok(())
}

fn run_implicit_action<E>(
    event: &mut EventCtx<E>,
    owner: FormContext,
    action: model::Implicit,
) -> anyhow::Result<()> {
    match action {
        model::Implicit::Activate(id) => {
            event.request_activation(id);
        }
        model::Implicit::ActivateSubmitter(id) => {
            event.request_associated_activation(id);
        }
        model::Implicit::Submit => {
            owner.submit(event)?;
        }
        model::Implicit::None => {}
    }
    Ok(())
}

#[cfg(test)]
mod implicit_tests;

#[cfg(test)]
mod combobox_focus_tests;
