//! The pinned Base Checkbox on its built-in or caller-owned native root.
mod field;
mod group;
mod paint;
mod root;
mod standalone;

use crate::{
    bindings::Bindings,
    checkable::{self, CheckableEvents, CheckableState, HitArea},
    data::{Attributes, FieldOpacity, Provider},
    field::{ItemDisabled, labelable},
    form::ButtonFormProps,
    interaction::Control,
    scoped,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetEventBindings},
    elements::{DynChildren, Rect, Svg},
    layout::StyleExt,
    macros::component,
    text::TextColorReading,
    var::{State, StateCell},
};
use std::rc::Rc;

pub use crate::authored_link::AuthoredLink as CheckboxRenderLink;
pub use field::{CheckboxFieldState, CheckboxFieldStatus, CheckboxValidationCompletion};
pub use group::{
    CheckboxGroup, CheckboxGroupAsyncValidator, CheckboxGroupContext, CheckboxGroupEvents,
    CheckboxGroupFieldConfiguration, CheckboxGroupFieldContext, CheckboxGroupFieldOptions,
    CheckboxGroupFieldState, CheckboxGroupFieldStatus, CheckboxGroupHandler, CheckboxGroupMember,
    CheckboxGroupState, CheckboxGroupValidationCompletion, CheckboxGroupValidationPolicy,
    CheckboxGroupValidator,
};
pub use standalone::{
    CheckboxAsyncValidator, CheckboxFieldConfiguration, CheckboxFieldContext, CheckboxFieldOptions,
    CheckboxFieldValidator, CheckboxValidationPolicy,
};

#[derive(Clone, Copy, Default)]
pub struct CheckboxProps<'a> {
    pub accessible_name: &'a str,
    pub indeterminate: Option<&'a StateCell<bool>>,
    /// The containing FieldLabel's native focus-visible state suppresses the inner ring.
    pub field_label_focus: Option<&'a StateCell<bool>>,
}

pub type Checkbox = CheckboxRender<Rect>;

#[derive(Clone, Copy, Default)]
pub struct CheckboxRenderProps<'a> {
    pub checkbox: CheckboxProps<'a>,
    /// Use native button focus, Space activation and FieldSet availability.
    pub native_button: bool,
    /// Authored data attributes take precedence over the recipe attributes.
    pub attributes: Option<&'a State<Attributes>>,
    /// The default action of an authored button when the Checkbox allows it.
    pub form: ButtonFormProps<'a>,
    /// Use an anchor root with a caller-provided navigation action.
    pub link: Option<&'a CheckboxRenderLink<'a>>,
}

#[component(hierarchy:root {surface {indicator} hit_target}, initialize:initialize, prepare:prepare)]
pub struct CheckboxRender<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[child]
    #[opacity]
    pub surface: Rect,
    #[child]
    pub indicator: Svg,
    #[child]
    hit_target: HitArea,
    #[default(None)]
    field_opacity: Option<FieldOpacity>,
    #[default(None)]
    field_item: Option<scoped::Reading<ItemDisabled>>,
    #[default(None)]
    labelable: Option<labelable::Member>,
    #[default(None)]
    inherited_color: Option<TextColorReading>,
    #[default(None)]
    data: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Control::default())]
    control: Control,
    #[default(WidgetEventBindings::default())]
    events: WidgetEventBindings,
    #[default(StateCell::default())]
    native_disabled: StateCell<bool>,
    #[default(false)]
    anchor: bool,
    #[default(None)]
    model: Option<checkable::Model>,
    #[default(None)]
    field_slot: Option<Rc<standalone::Slot>>,
    #[default(None)]
    standalone: Option<Rc<standalone::Standalone>>,
}

impl Checkbox {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CheckableState,
        props: CheckboxProps<'_>,
        events: CheckableEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_render(
            ctx,
            theme,
            state,
            CheckboxRenderProps {
                checkbox: props,
                ..Default::default()
            },
            events,
        )
    }
}

impl<W: Widget + StyleExt + 'static> CheckboxRender<W> {
    pub fn context(&self) -> checkable::CheckableContext {
        self.model.as_ref().unwrap().context()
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

    pub fn field_context(&self) -> Option<CheckboxFieldContext> {
        self.standalone.as_ref().map(|field| field.context())
    }
}

impl<W: Widget + StyleExt + 'static> Drop for CheckboxRender<W> {
    fn drop(&mut self) {
        self.bindings.clear();
        if let Some(slot) = &self.field_slot {
            slot.clear();
        }
        if let Some(model) = &self.model {
            model.retire();
        }
    }
}

impl<W: Widget + StyleExt + 'static> crate::form::FormControl for CheckboxRender<W> {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<crate::form::Control> {
        let control = self.model.as_ref().unwrap().form_control(ctx)?;
        Ok(self.field_slot.as_ref().unwrap().form_control(control))
    }
}

#[cfg(test)]
mod motion_tests;
#[cfg(test)]
mod tests;
