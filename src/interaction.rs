//! Native pointer, keyboard and focus policy shared by interactive parts.
use crate::{bindings::Bindings, style::Interaction};
use gfx_ui::{
    build::{BuildContext, Widget},
    input::MouseButton,
    var::StateCell,
};

#[derive(Clone, Default)]
pub(crate) struct Control {
    pub state: StateCell<Interaction>,
    focus_visible: StateCell<bool>,
}
fn change(state: &StateCell<Interaction>, edit: impl FnOnce(&mut Interaction)) {
    let mut value = state.get_val();
    edit(&mut value);
    state.set_if_changed(value);
}
impl Control {
    fn focus_changed(&self, focus_visible: bool) {
        self.focus_visible.set_if_changed(focus_visible);
        change(&self.state, |s| s.focused = focus_visible && !s.disabled);
    }
    fn disabled_changed(&self, disabled: bool) {
        change(&self.state, |s| {
            s.disabled = disabled;
            // Disabling can be reversed before native focus is revalidated; retain its modality.
            s.focused = self.focus_visible.get_val() && !disabled;
            if disabled {
                s.hovered = false;
                s.pressed = false;
            }
        });
    }
    pub fn install<W: Widget>(
        &self,
        widget: &mut W,
        ctx: &mut BuildContext,
        scope: &Bindings,
        disabled: &StateCell<bool>,
    ) {
        let handle = widget.interaction_handle();
        let control = self.clone();
        scope.watch(disabled, move |disabled| {
            handle.set_enabled(!disabled);
            control.disabled_changed(disabled);
        });
        let state = self.state.clone();
        widget.on_hovered(ctx, move |_| {
            change(&state, |s| s.hovered = true);
            Ok(())
        });
        let state = self.state.clone();
        widget.on_hovered_out(ctx, move |_| {
            change(&state, |s| {
                s.hovered = false;
                s.pressed = false;
            });
            Ok(())
        });
        let state = self.state.clone();
        widget.on_mouse_down(ctx, MouseButton::Left, move |_| {
            change(&state, |s| s.pressed = true);
            Ok(())
        });
        let state = self.state.clone();
        widget.on_mouse_up(ctx, MouseButton::Left, move |_| {
            change(&state, |s| s.pressed = false);
            Ok(())
        });
        let control = self.clone();
        widget.on_focused(ctx, move |e| {
            control.focus_changed(e.event.focus_visible);
            Ok(())
        });
        let control = self.clone();
        widget.on_blurred(ctx, move |_| {
            control.focus_changed(false);
            change(&control.state, |s| s.pressed = false);
            Ok(())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn temporarily_disabling_preserves_keyboard_focus_until_real_blur() {
        let control = Control::default();
        control.focus_changed(true);
        assert!(control.state.get_val().focused);
        control.disabled_changed(true);
        assert!(!control.state.get_val().focused);
        control.disabled_changed(false);
        assert!(control.state.get_val().focused);
        control.focus_changed(false);
        control.disabled_changed(true);
        control.disabled_changed(false);
        assert!(!control.state.get_val().focused);
    }
}
