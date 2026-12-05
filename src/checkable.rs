//! Checkbox/switch root state is distinct from their native hidden input state.
mod form;
mod model;
mod skin;
use crate::{bindings::Bindings, interaction::Control};
use gfx_ui::{
    build::{BuildContext, Widget},
    interaction::component_event::Activated,
    scene::event_ctx::EventCtx,
    var::{State, StateCell},
};
pub(crate) use model::Model;
pub use model::{CheckableContext, CheckableFormSnapshot, CheckableSnapshot};
pub(crate) use skin::colors;
use std::rc::Rc;

#[derive(Clone)]
pub struct CheckableState {
    pub checked: StateCell<bool>,
    pub disabled: StateCell<bool>,
    pub read_only: StateCell<bool>,
    pub required: StateCell<bool>,
    pub invalid: StateCell<bool>,
    /// The checked checkbox entry; an omitted HTML value has the native value "on".
    pub value: State<String>,
    /// A separate hidden entry rendered while the root is unchecked, including an empty string.
    pub unchecked_value: State<Option<String>>,
    pub(crate) controlled: bool,
}
impl Default for CheckableState {
    fn default() -> Self {
        Self {
            checked: StateCell::new(false),
            disabled: StateCell::new(false),
            read_only: StateCell::new(false),
            required: StateCell::new(false),
            invalid: StateCell::new(false),
            value: State::new("on".to_owned()),
            unchecked_value: State::new(None),
            controlled: false,
        }
    }
}
impl CheckableState {
    pub fn new(checked: bool) -> Self {
        Self {
            checked: StateCell::new(checked),
            ..Default::default()
        }
    }
    /// Propose changes through the callback without writing the application-owned checked cell.
    pub fn controlled(checked: StateCell<bool>) -> Self {
        Self {
            checked,
            controlled: true,
            ..Default::default()
        }
    }
    pub fn is_controlled(&self) -> bool {
        self.controlled
    }
    fn can_change(&self) -> bool {
        !self.disabled.get_val() && !self.read_only.get_val()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeDecision {
    Accept,
    Cancel,
}
pub type CheckableHandler =
    Rc<dyn Fn(bool, &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision>>;
#[derive(Clone, Default)]
pub struct CheckableEvents {
    /// Runs after the native input toggles and before a proposed root change commits.
    pub on_checked_change: Option<CheckableHandler>,
}
impl CheckableEvents {
    pub fn new(
        f: impl Fn(bool, &mut EventCtx<Activated>) -> anyhow::Result<ChangeDecision> + 'static,
    ) -> Self {
        Self {
            on_checked_change: Some(Rc::new(f)),
        }
    }
}
pub(crate) fn install<W: Widget>(
    widget: &mut W,
    ctx: &mut BuildContext,
    bindings: &Bindings,
    control: &Control,
    state: &CheckableState,
    name: &str,
    context: CheckableContext,
) {
    // These are nonnative span roots. FieldSet affects their hidden inputs, not root activation.
    control.install(widget, ctx, bindings, &state.disabled);
    install_semantics(widget, state, name);
    widget.on_activated(ctx, move |event| context.activate(event));
}

pub(crate) fn install_semantics(widget: &mut impl Widget, state: &CheckableState, name: &str) {
    // The source allows Label-derived names. Clear an omitted/replaced aria-label rather
    // than rejecting normal composition or leaving an old explicit name on the native root.
    let semantics = widget.semantics_handle();
    if name.trim().is_empty() {
        semantics.clear_name();
    } else {
        semantics.set_name(name);
    }
    widget
        .semantic_checked(&state.checked)
        .semantic_invalid(&state.invalid)
        .semantic_read_only(&state.read_only)
        .semantic_required(&state.required);
}
