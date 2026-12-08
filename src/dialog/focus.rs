use super::{DialogChangeReason, DialogModal};
use gfx_ui::{
    ids::ElementId,
    interaction::component_event::ActivationSource,
    scene::focus_scope::{FocusScopeInitialFocus, FocusScopeOptions, FocusScopeReturnFocus},
};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogFocusTarget {
    #[default]
    Auto,
    None,
    Target(ElementId),
}
pub struct DialogFocusContext {
    pub popup: ElementId,
    pub trigger: Option<ElementId>,
    pub focused: Option<ElementId>,
    pub reason: DialogChangeReason,
    pub source: Option<ActivationSource>,
}
#[derive(Clone, Default)]
pub enum DialogFocus {
    #[default]
    Auto,
    None,
    Target(ElementId),
    Resolve(Rc<dyn Fn(&DialogFocusContext) -> DialogFocusTarget>),
}
impl DialogFocus {
    fn resolve(&self, context: &DialogFocusContext) -> DialogFocusTarget {
        match self {
            Self::Auto => DialogFocusTarget::Auto,
            Self::None => DialogFocusTarget::None,
            Self::Target(id) => DialogFocusTarget::Target(*id),
            Self::Resolve(f) => f(context),
        }
    }
    pub(super) fn initial(
        &self,
        context: &DialogFocusContext,
        touch_default: bool,
    ) -> FocusScopeInitialFocus {
        // Base's omitted initialFocus focuses the popup on touch. An authored resolver
        // returning Auto is a deliberate request to enter the first tabbable control.
        if touch_default && matches!(self, Self::Auto) {
            return FocusScopeInitialFocus::Target(context.popup);
        }
        match self.resolve(context) {
            DialogFocusTarget::Auto => FocusScopeInitialFocus::FirstTabbable,
            DialogFocusTarget::None => FocusScopeInitialFocus::Preserve,
            DialogFocusTarget::Target(id) => FocusScopeInitialFocus::Target(id),
        }
    }
    pub(super) fn final_target(
        &self,
        context: &DialogFocusContext,
        focused_inside: bool,
    ) -> FocusScopeReturnFocus {
        match self.resolve(context) {
            DialogFocusTarget::None => FocusScopeReturnFocus::None,
            DialogFocusTarget::Target(id) => FocusScopeReturnFocus::Target(id),
            DialogFocusTarget::Auto
                if context.focused.is_some()
                    && !focused_inside
                    && context.focused != context.trigger =>
            {
                FocusScopeReturnFocus::None
            }
            DialogFocusTarget::Auto => context
                .trigger
                .map(FocusScopeReturnFocus::Target)
                .unwrap_or(FocusScopeReturnFocus::Previous),
        }
    }
}
pub(super) fn options<P: Clone + 'static>(
    state: &super::DialogState<P>,
    initial_focus: FocusScopeInitialFocus,
    mode: DialogModal,
    disable_pointer_dismissal: bool,
) -> FocusScopeOptions {
    FocusScopeOptions {
        trap_focus: mode != DialogModal::NonModal,
        restrict_focus_requests: false,
        // Content's own full-window backdrop receives the outside press and covers background input.
        block_background_pointer: false,
        pointer_passthrough: None,
        isolate_semantics: mode != DialogModal::NonModal,
        initial_focus,
        tab_anchor: if mode == DialogModal::NonModal {
            state.trigger.get_val()
        } else {
            None
        },
        return_focus: FocusScopeReturnFocus::Previous,
        dismiss_on_escape: true,
        dismiss_on_focus_out: mode == DialogModal::NonModal && !disable_pointer_dismissal,
    }
}
