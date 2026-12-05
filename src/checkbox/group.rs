//! Base CheckboxGroup composition for the built-in and authored Checkbox roots.
mod field;
mod member;
mod model;
mod selection;

pub use field::{
    CheckboxGroupAsyncValidator, CheckboxGroupFieldConfiguration, CheckboxGroupFieldContext,
    CheckboxGroupFieldOptions, CheckboxGroupFieldState, CheckboxGroupFieldStatus,
    CheckboxGroupValidationCompletion, CheckboxGroupValidationPolicy, CheckboxGroupValidator,
};
pub use member::CheckboxGroupMember;
pub use model::CheckboxGroupContext;
use model::Model;

use crate::{bindings::Bindings, checkable::ChangeDecision, field::labelable};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle},
    errors::Result,
    interaction::component_event::Activated,
    macros::component,
    scene::event_ctx::EventCtx,
    semantics::{AssociatedLabelPolicy, SemanticRole, SemanticTargets},
    var::{State, StateCell},
};
use std::rc::Rc;

#[derive(Clone, Default)]
pub struct CheckboxGroupState {
    pub values: State<Vec<String>>,
    /// Presence enables the parent's checked, mixed and select-all rules. Order is retained.
    pub all_values: State<Option<Vec<String>>>,
    pub disabled: StateCell<bool>,
    controlled: bool,
}

impl CheckboxGroupState {
    pub fn new(values: Vec<String>) -> Self {
        Self {
            values: State::new(values),
            ..Self::default()
        }
    }
    pub fn controlled(values: State<Vec<String>>) -> Self {
        Self {
            values,
            controlled: true,
            ..Self::default()
        }
    }
}

pub type CheckboxGroupHandler =
    Rc<dyn Fn(&[String], &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision>>;

#[derive(Clone, Default)]
pub struct CheckboxGroupEvents {
    /// Receives a proposal after the Checkbox callback accepts it.
    pub on_values_change: Option<CheckboxGroupHandler>,
}

impl CheckboxGroupEvents {
    pub fn new(
        handler: impl Fn(&[String], &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision>
        + 'static,
    ) -> Self {
        Self {
            on_values_change: Some(Rc::new(handler)),
        }
    }
}

#[component(hierarchy:root, initialize:initialize, after_prepare:prepare)]
pub struct CheckboxGroup {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    model: Option<Model>,
    #[default(None)]
    labelable: Option<labelable::Member>,
    #[default(Bindings::default())]
    label_bindings: Bindings,
}

impl CheckboxGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.model = Some(Model::new(ctx, self.root.as_ref())?);
        self.root.semantic_role(SemanticRole::Group);
        self.labelable = Some(labelable::Member::attach(
            ctx,
            self.root.as_ref(),
            labelable::Role::Group,
            true,
        )?);
        self.label_bindings.attach(ctx, self.id())?;
        let label = self.labelable.as_ref().unwrap().label().clone();
        let semantics = self.root.semantics_handle();
        semantics.set_associated_label_policy(AssociatedLabelPolicy::GeneratedReference);
        semantics.set_associated_labels(SemanticTargets::computed(move || {
            label.get_val().into_iter().collect()
        }));
        Ok(())
    }

    fn prepare(&mut self, ctx: &BuildContext) -> Result<()> {
        let model = self.model.as_ref().unwrap();
        model.prepare(ctx);
        Ok(model.field().prepare(model, ctx)?)
    }

    pub fn handle(&self) -> DynChildrenHandle {
        self.root.handle()
    }

    /// The nearest group's context is passed to Checkbox members, including members in nested rows.
    pub fn context(&self) -> CheckboxGroupContext {
        self.model.as_ref().unwrap().context()
    }

    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        state: &CheckboxGroupState,
        accessible_name: &str,
        events: CheckboxGroupEvents,
    ) -> Result<()> {
        self.configure_inner(ctx, state, accessible_name, events, None)
    }

    /// Attach the selection as one logical Base field over each member's native input.
    pub fn configure_validated<'a>(
        &mut self,
        ctx: &mut BuildContext,
        state: &CheckboxGroupState,
        accessible_name: &str,
        events: CheckboxGroupEvents,
        field: impl Into<CheckboxGroupFieldConfiguration<'a>>,
    ) -> Result<()> {
        let model = self.model.as_ref().unwrap();
        model.validate(ctx)?;
        ctx.validate_owner(self.id())?;
        let field = field.into();
        let group = model.context();
        model
            .field()
            .prepare_configuration(ctx, self.id(), &field.policy, move || {
                if let Some(model) = group.model() {
                    model.field().deadline_reached();
                }
            })?;
        let control = model.field().control(ctx, model.context());
        field
            .field
            .form
            .bind_control(ctx, self, Default::default(), control)?;
        self.configure_inner(ctx, state, accessible_name, events, Some(field))
    }

    /// Declared description IDs precede descriptions inherited from Base Field scopes.
    pub fn set_field_description_targets(
        &self,
        targets: impl IntoIterator<Item = gfx_ui::ids::ElementId>,
    ) {
        self.labelable
            .as_ref()
            .unwrap()
            .set_authored_descriptions(targets);
    }

    pub fn field_context(&self) -> CheckboxGroupFieldContext {
        let model = self.model.as_ref().unwrap();
        model.field().context(model.context())
    }

    fn configure_inner(
        &mut self,
        ctx: &BuildContext,
        state: &CheckboxGroupState,
        accessible_name: &str,
        events: CheckboxGroupEvents,
        field: Option<CheckboxGroupFieldConfiguration<'_>>,
    ) -> Result<()> {
        let model = self.model.as_ref().unwrap();
        model.validate(ctx)?;
        ctx.validate_owner(self.id())?;
        let field_disabled = field
            .as_ref()
            .map(|field| field.field.state.disabled.clone())
            .unwrap_or_default();

        let values = state.values.get_ref().clone();
        let validated = field.is_some();
        model.field().configure_group(model, values, field);
        self.label_bindings.clear();
        let error: Option<Rc<dyn Fn() -> Option<_>>> = validated.then(|| {
            let context = model.context();
            Rc::new(move || {
                context
                    .model()
                    .and_then(|group| group.field().description())
            }) as Rc<dyn Fn() -> Option<_>>
        });
        self.labelable.as_ref().unwrap().descriptions(
            &self.label_bindings,
            self.root.semantics_handle(),
            error,
        );
        self.root
            .accessible_name(accessible_name)
            .semantic_disabled(model.disabled())
            .semantic_invalid(model.field().invalid());
        model.configure_with_field(state, events, field_disabled);
        Ok(())
    }
}

impl Drop for CheckboxGroup {
    fn drop(&mut self) {
        if let Some(model) = &self.model {
            model.retire();
        }
    }
}

pub(super) use member::Projection;
#[cfg(test)]
mod tests;
