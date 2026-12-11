//! Source identity and live state for caller-owned Select Trigger roots.
use crate::{
    bindings::Bindings,
    data::{Attributes, SourceElement},
    select::{SelectSelection, SelectValueState, Side, model::View},
};
use gfx_ui::{
    build::{Widget, WidgetTraceNode},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    var::{State, StateCell},
};

/// The Rect used for presentation must be the authored widget's actual root.
pub trait SelectTriggerSurface: Widget + StyleExt + WidgetTraceNode + 'static {
    fn select_trigger_surface_mut(&mut self) -> &mut Rect;
}

impl SelectTriggerSurface for Rect {
    fn select_trigger_surface_mut(&mut self) -> &mut Rect {
        self
    }
}

impl SelectTriggerSurface for DynChildren {
    fn select_trigger_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

/// Source element identity is independent of the ComboBox role and native-button policy.
#[derive(Clone, Copy)]
pub struct SelectTriggerRootProps<'a> {
    pub source_element: SourceElement,
    pub attributes: Option<&'a State<Attributes>>,
}

impl Default for SelectTriggerRootProps<'_> {
    fn default() -> Self {
        Self {
            source_element: SourceElement::Other,
            attributes: None,
        }
    }
}

pub(in crate::select) fn popup_side_data(side: Side) -> &'static str {
    match side {
        Side::Top => "top",
        Side::Right => "right",
        Side::Bottom => "bottom",
        Side::Left => "left",
        Side::InlineStart => "inline-start",
        Side::InlineEnd => "inline-end",
    }
}

/// Current state for the application-provided Trigger root.
pub struct SelectTriggerState<'a, T> {
    pub value: &'a SelectSelection<T>,
    pub open: bool,
    pub disabled: bool,
    pub read_only: bool,
    pub required: bool,
    pub invalid: bool,
    pub placeholder: bool,
    pub popup_side: Option<Side>,
}

/// Bind properties of the authored root to the Trigger's live state.
pub struct SelectTriggerRenderContext<'a, T> {
    pub(super) bindings: &'a Bindings,
    pub(super) value: State<SelectValueState<T>>,
    pub(super) disabled: StateCell<bool>,
    pub(super) view: View,
}

impl<T: Clone + PartialEq + 'static> SelectTriggerRenderContext<'_, T> {
    pub fn bind<V: Copy + PartialEq + 'static>(
        &self,
        compute: impl Fn(SelectTriggerState<'_, T>) -> V + 'static,
    ) -> StateCell<V> {
        let inputs = self.dependencies();
        let project = self.project(compute);
        self.bindings.cell(inputs, project).as_state().clone()
    }

    pub fn bind_value<V: PartialEq + 'static>(
        &self,
        compute: impl Fn(SelectTriggerState<'_, T>) -> V + 'static,
    ) -> State<V> {
        let inputs = self.dependencies();
        let project = self.project(compute);
        self.bindings.value(inputs, project).as_state().clone()
    }

    fn dependencies(&self) -> [gfx_ui::var::Dependency; 7] {
        [
            self.value.dependency(),
            self.disabled.dependency(),
            self.view.open.dependency(),
            self.view.read_only.dependency(),
            self.view.required.dependency(),
            self.view.invalid.dependency(),
            self.view.popup_side.dependency(),
        ]
    }

    fn project<V>(
        &self,
        compute: impl Fn(SelectTriggerState<'_, T>) -> V + 'static,
    ) -> impl Fn() -> V + 'static {
        let (value, disabled, view) =
            (self.value.clone(), self.disabled.clone(), self.view.clone());
        move || {
            let value = value.get_ref();
            compute(SelectTriggerState {
                value: &value.value,
                open: view.open.get_val(),
                disabled: disabled.get_val(),
                read_only: view.read_only.get_val(),
                required: view.required.get_val(),
                invalid: view.invalid.get_val(),
                placeholder: value.placeholder,
                popup_side: view.popup_side.get_val(),
            })
        }
    }
}
