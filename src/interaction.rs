//! Native pointer, keyboard and focus policy shared by interactive parts.
use crate::{bindings::Bindings, style::Interaction};
use gfx_ui::{
    build::{BuildContext, Widget},
    input::MouseButton,
    var::StateCell,
};

#[derive(Default)]
pub(crate) struct Control {
    pub state: StateCell<Interaction>,
}
fn change(state: &StateCell<Interaction>, edit: impl FnOnce(&mut Interaction)) {
    let mut value = state.get_val();
    edit(&mut value);
    state.set_if_changed(value);
}
impl Control {
    pub fn install<W: Widget>(
        &self,
        widget: &mut W,
        ctx: &mut BuildContext,
        scope: &Bindings,
        disabled: &StateCell<bool>,
    ) {
        let handle = widget.interaction_handle();
        let state = self.state.clone();
        scope.watch(disabled, move |disabled| {
            handle.set_enabled(!disabled);
            change(&state, |s| {
                s.disabled = disabled;
                if disabled {
                    s.hovered = false;
                    s.pressed = false;
                    s.focused = false;
                }
            });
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
        let state = self.state.clone();
        widget.on_focused(ctx, move |e| {
            change(&state, |s| s.focused = e.event.focus_visible);
            Ok(())
        });
        let state = self.state.clone();
        widget.on_blurred(ctx, move |_| {
            change(&state, |s| {
                s.focused = false;
                s.pressed = false;
            });
            Ok(())
        });
    }
}
