//! Native pointer, keyboard and focus policy shared by interactive parts.
mod visual;
pub(crate) use visual::{HoverObservers, VisualObservers};

use crate::{bindings::Bindings, fieldset::Reading, style::Interaction};
use gfx_ui::{
    build::{BuildContext, EventHandler, Widget},
    ids::ElementId,
    input::{ElementState, Key, MouseButton, NamedKey},
    interaction::{
        ActivationKeys, FocusPolicy, PointerButtonChange, PointerButtonObserver, WindowKeyEvent,
    },
    var::StateCell,
};

pub(crate) struct ButtonAvailability {
    pub disabled: StateCell<bool>,
    pub native_disabled: StateCell<bool>,
    disabled_focus: FocusPolicy,
    native_button: bool,
}

impl ButtonAvailability {
    pub fn new(
        scope: &Bindings,
        fieldset: &Reading,
        authored_disabled: &StateCell<bool>,
        native_button: bool,
        focusable_when_disabled: bool,
    ) -> Self {
        let disabled = if native_button {
            fieldset.bind_disabled(scope, authored_disabled)
        } else {
            authored_disabled.clone()
        };
        let native_disabled = match (native_button, focusable_when_disabled) {
            (true, false) => disabled.clone(),
            (true, true) => fieldset.source(),
            (false, _) => StateCell::default(),
        };
        let disabled_focus = if focusable_when_disabled {
            FocusPolicy::PreserveOnPointer
        } else if native_button {
            FocusPolicy::Default
        } else {
            FocusPolicy::ProgrammaticOnly
        };
        Self {
            disabled,
            native_disabled,
            disabled_focus,
            native_button,
        }
    }

    /// Apply semantic availability after registering the control's activation handler.
    pub fn install(&self, widget: &mut impl Widget, scope: &Bindings) {
        self.install_with_disabled_clicks(widget, scope, false);
    }

    /// A nonnative root may still dispatch its authored click handler while aria-disabled.
    pub(crate) fn install_with_disabled_clicks(
        &self,
        widget: &mut impl Widget,
        scope: &Bindings,
        deliver_disabled_clicks: bool,
    ) {
        widget.semantic_disabled(&self.disabled);
        let handle = widget.interaction_handle();
        let disabled_focus = self.disabled_focus;
        scope.watch(&self.disabled, move |disabled| {
            handle.set_activation_target(!disabled || deliver_disabled_clicks);
            handle.set_focus_policy(if disabled {
                disabled_focus
            } else {
                FocusPolicy::Default
            });
        });
    }
}

#[derive(Clone, Default)]
pub(crate) struct Control {
    // Palette state only: focused is the visible keyboard affordance. Native focus ownership
    // and transition provenance come from Focused/Blurred, independently of this paint state.
    pub state: StateCell<Interaction>,
    focus_visible: StateCell<bool>,
    pointer_pressed: StateCell<bool>,
    space_pressed: StateCell<bool>,
    descendant_pointer: Option<PointerButtonObserver>,
}

#[derive(Default)]
struct PressPolicy<'a> {
    keyboard_disabled: Option<&'a StateCell<bool>>,
    pointer_survives_blur: bool,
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
    pub(crate) fn space_changed(&self, pressed: bool) {
        self.space_pressed
            .set_if_changed(pressed && !self.state.get_val().disabled);
        self.refresh_press();
    }
    /// Project the physical press of authored children onto their containing control.
    /// The child's raw capture and click propagation remain in the renderer.
    pub(crate) fn observe_descendant_pointer(
        &mut self,
        ctx: &mut BuildContext,
        widget: &impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        let owner = widget.id();
        let interaction = widget.interaction_handle();
        let control = self.clone();
        self.descendant_pointer = Some(ctx.pointer_button_observer(owner, move |event| {
            match event.change {
                PointerButtonChange::Pressed {
                    button: MouseButton::Left,
                    first: true,
                } if interaction.is_enabled() && event.pointer.is_within(owner) => {
                    control.pointer_changed(true);
                }
                PointerButtonChange::Released {
                    button: MouseButton::Left,
                    ..
                }
                | PointerButtonChange::Cancelled {
                    button: None | Some(MouseButton::Left),
                } => control.pointer_changed(false),
                _ => {}
            }
            Ok(())
        })?);
        Ok(())
    }

    /// Listen to window cancellation only while keyboard pressed paint exists.
    pub(crate) fn observe_space_cancellation(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        let control = self.clone();
        let observer = ctx.keyboard_observer(owner, move |event| {
            if matches!(event, WindowKeyEvent::Cancelled) {
                control.space_changed(false);
            }
            Ok(())
        })?;
        let watch = self.space_pressed.watch(move |pressed| {
            observer.set_enabled(pressed);
        });
        ctx.on_unmount(owner, move |_| {
            drop(watch);
            Ok(())
        })?;
        Ok(())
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
        ctx: &mut impl EventHandler,
        scope: &Bindings,
        disabled: &StateCell<bool>,
        keys: gfx_ui::interaction::ActivationKeys,
    ) {
        self.install_control(widget, ctx, scope, disabled, keys, PressPolicy::default());
    }

    pub(crate) fn install_link(
        &self,
        widget: &mut impl Widget,
        ctx: &mut impl EventHandler,
        scope: &Bindings,
        disabled: &StateCell<bool>,
    ) {
        let interaction = widget.interaction_handle();
        interaction.set_space_activation_on_press(false);
        interaction.set_space_capture_repeats(false);
        interaction.set_space_activation_on_focused_release(false);
        self.install_control(
            widget,
            ctx,
            scope,
            disabled,
            ActivationKeys::Enter,
            PressPolicy {
                // Chromium keeps a held anchor active even when another element receives focus.
                pointer_survives_blur: true,
                ..Default::default()
            },
        );
    }

    pub fn install_button(
        &self,
        widget: &mut impl Widget,
        ctx: &mut impl EventHandler,
        scope: &Bindings,
        availability: &ButtonAvailability,
        keys: gfx_ui::interaction::ActivationKeys,
        composite: bool,
    ) {
        let interaction = widget.interaction_handle();
        interaction.set_space_activation_on_press(composite);
        interaction.set_space_capture_repeats(availability.native_button && !composite);
        interaction
            .set_space_activation_on_focused_release(!availability.native_button && !composite);
        // Composite buttons prevent the UA Space press. Custom roots have no UA pressed paint.
        let keyboard_disabled = if !availability.native_button || composite {
            Some(StateCell::new(true))
        } else if availability.disabled_focus != FocusPolicy::Default {
            Some(availability.disabled.clone())
        } else {
            None
        };
        self.install_control(
            widget,
            ctx,
            scope,
            &availability.native_disabled,
            keys,
            PressPolicy {
                keyboard_disabled: keyboard_disabled.as_ref(),
                // Chromium drops a native button's active state on focus transfer. A custom
                // root keeps the pointer state until the physical transaction ends.
                pointer_survives_blur: self.descendant_pointer.is_some()
                    && !availability.native_button,
            },
        );
    }

    fn install_control(
        &self,
        widget: &mut impl Widget,
        ctx: &mut impl EventHandler,
        scope: &Bindings,
        disabled: &StateCell<bool>,
        keys: gfx_ui::interaction::ActivationKeys,
        policy: PressPolicy<'_>,
    ) {
        let PressPolicy {
            keyboard_disabled,
            pointer_survives_blur,
        } = policy;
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
        if let Some(gate) = keyboard_disabled {
            let control = self.clone();
            scope.watch(gate, move |disabled| {
                if disabled {
                    control.space_changed(false);
                }
            });
        }
        let handle = widget.interaction_handle();
        let control = self.clone();
        scope.watch(disabled, move |disabled| {
            handle.set_enabled(!disabled);
            if let Some(pointer) = &control.descendant_pointer {
                pointer.set_enabled(!disabled);
            }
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
        if self.descendant_pointer.is_none() {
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
        }
        let control = self.clone();
        let keyboard_disabled = keyboard_disabled.cloned();
        widget.on_passive_keyboard_input(ctx, move |e, _| {
            // Native button Enter activates immediately; Space retains the pressed visual until release.
            if accepts_space && e.event.logical_key == Key::Named(NamedKey::Space) {
                let disabled = keyboard_disabled.as_ref().is_some_and(StateCell::get_val);
                control.space_changed(!disabled && e.event.state == ElementState::Pressed);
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
            control.space_changed(false);
            if !pointer_survives_blur {
                control.pointer_changed(false);
            }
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
