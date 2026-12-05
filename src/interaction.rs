//! Native pointer, keyboard and focus policy shared by interactive parts.
mod visual;
pub(crate) use visual::{HoverObservers, VisualObservers};

use crate::{bindings::Bindings, style::Interaction};
use gfx_ui::{
    build::{BuildContext, Widget},
    input::{ElementState, Key, MouseButton, NamedKey},
    var::StateCell,
};

#[derive(Clone, Default)]
pub(crate) struct Control {
    // Palette state only: focused is the visible keyboard affordance. Native focus ownership
    // and transition provenance come from Focused/Blurred, independently of this paint state.
    pub state: StateCell<Interaction>,
    focus_visible: StateCell<bool>,
    pointer_pressed: StateCell<bool>,
    space_pressed: StateCell<bool>,
}
fn change(state: &StateCell<Interaction>, edit: impl FnOnce(&mut Interaction)) {
    let mut value = state.get_val();
    edit(&mut value);
    state.set_if_changed(value);
}
impl Control {
    pub(crate) fn focus_changed(&self, focus_visible: bool) {
        self.focus_visible.set_if_changed(focus_visible);
        change(&self.state, |s| s.focused = focus_visible && !s.disabled);
    }
    fn pointer_changed(&self, pressed: bool) {
        self.pointer_pressed
            .set_if_changed(pressed && !self.state.get_val().disabled);
        self.refresh_press();
    }
    fn space_changed(&self, pressed: bool) {
        self.space_pressed
            .set_if_changed(pressed && !self.state.get_val().disabled);
        self.refresh_press();
    }
    fn refresh_press(&self) {
        change(&self.state, |s| {
            s.pressed =
                !s.disabled && (self.pointer_pressed.get_val() || self.space_pressed.get_val())
        });
    }
    pub fn cancel_press(&self) {
        self.pointer_pressed.set_if_changed(false);
        self.space_pressed.set_if_changed(false);
        self.refresh_press();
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
        if disabled {
            self.cancel_press();
        }
    }
    pub fn install<W: Widget>(
        &self,
        widget: &mut W,
        ctx: &mut BuildContext,
        scope: &Bindings,
        disabled: &StateCell<bool>,
    ) {
        self.install_with_keys(
            widget,
            ctx,
            scope,
            disabled,
            gfx_ui::interaction::ActivationKeys::EnterAndSpace,
        );
    }
    pub fn install_with_keys<W: Widget>(
        &self,
        widget: &mut W,
        ctx: &mut BuildContext,
        scope: &Bindings,
        disabled: &StateCell<bool>,
        keys: gfx_ui::interaction::ActivationKeys,
    ) {
        widget.activation_keys(keys);
        // Reconfiguration can replace the policy while Space is held. Retire the press whose
        // release the new policy ignores, while keeping pointer hold independent.
        let accepts_space = matches!(
            keys,
            gfx_ui::interaction::ActivationKeys::EnterAndSpace
                | gfx_ui::interaction::ActivationKeys::Space
        );
        if !accepts_space {
            self.space_changed(false);
        }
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
            });
            Ok(())
        });
        let control = self.clone();
        widget.on_mouse_down(ctx, MouseButton::Left, move |_| {
            control.pointer_changed(true);
            Ok(())
        });
        let control = self.clone();
        widget.on_mouse_up(ctx, MouseButton::Left, move |_| {
            control.pointer_changed(false);
            Ok(())
        });
        let control = self.clone();
        widget.on_passive_keyboard_input(ctx, move |e, _| {
            // Native button Enter activates immediately; Space retains the pressed visual until release.
            if accepts_space && e.event.logical_key == Key::Named(NamedKey::Space) {
                control.space_changed(e.event.state == ElementState::Pressed);
            }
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
            control.cancel_press();
            Ok(())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pointer_and_space_hold_press_until_release_and_cancel_independently() {
        let control = Control::default();
        control.pointer_changed(true);
        change(&control.state, |s| s.hovered = false);
        assert!(control.state.get_val().pressed);
        control.space_changed(true);
        control.pointer_changed(false);
        assert!(control.state.get_val().pressed);
        control.space_changed(false);
        assert!(!control.state.get_val().pressed);
        control.pointer_changed(true);
        control.space_changed(true);
        control.disabled_changed(true);
        control.disabled_changed(false);
        assert!(!control.state.get_val().pressed);
        control.space_changed(true);
        control.cancel_press();
        assert!(!control.state.get_val().pressed);
    }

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
    #[test]
    fn replacing_keyboard_policy_retires_only_an_ineligible_space_press() {
        gfx_ui::testing::with_build_context(|ctx| {
            let mut node = gfx_ui::elements::Rect::build(ctx).unwrap();
            let control = Control::default();
            let scope = Bindings::default();
            let disabled = StateCell::new(false);
            control.space_changed(true);
            control.install_with_keys(
                node.as_mut(),
                ctx,
                &scope,
                &disabled,
                gfx_ui::interaction::ActivationKeys::Enter,
            );
            assert!(
                !control.state.get_val().pressed,
                "Space press survived an Enter-only replacement"
            );
            control.pointer_changed(true);
            control.space_changed(true);
            node.drop_events(ctx).unwrap();
            scope.clear();
            control.install_with_keys(
                node.as_mut(),
                ctx,
                &scope,
                &disabled,
                gfx_ui::interaction::ActivationKeys::None,
            );
            assert!(
                control.state.get_val().pressed,
                "keyboard policy canceled a held pointer"
            );
            control.pointer_changed(false);
            assert!(!control.state.get_val().pressed);
            control.space_changed(true);
            node.drop_events(ctx).unwrap();
            scope.clear();
            control.install_with_keys(
                node.as_mut(),
                ctx,
                &scope,
                &disabled,
                gfx_ui::interaction::ActivationKeys::Space,
            );
            assert!(
                control.state.get_val().pressed,
                "eligible Space hold was canceled"
            );
        });
    }
}
