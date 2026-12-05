//! Toggle's CSS properties retarget independently on the shared native Motion clock.
use super::Toggle;
use crate::{
    motion::{self, RingShadows},
    style::{ControlColors, Style},
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    motion::MotionPolicy,
    var::StateCell,
};

impl Toggle {
    pub(super) fn bind_paint(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        palette: &StateCell<ControlColors>,
        disabled: &StateCell<bool>,
        subtle_outline_shadow: &StateCell<bool>,
    ) {
        let owner = self.id();
        let bindings = &self.skin_bindings;
        let style = theme.style.clone();
        let policy = theme.motion.clone();
        // Nova transitions all these paint channels; Vega limits transitions to color and shadow.
        let nova_policy = bindings.cell([style.dependency(), policy.dependency()], move || {
            if style.get_val() == Style::Nova {
                policy.get_val()
            } else {
                MotionPolicy::Instant
            }
        });
        let property = |get: fn(ControlColors) -> Color| {
            let palette = palette.clone();
            bindings.cell([palette.dependency()], move || get(palette.get_val()))
        };

        // Box-shadow is one CSS property. Its ring and outline layers animate together,
        // independently of the fill, border and foreground that change on hover or activation.
        let focus = self.control.state.clone();
        let color = palette.clone();
        let outline = subtle_outline_shadow.clone();
        let shadow_target = bindings.cell(
            [focus.dependency(), color.dependency(), outline.dependency()],
            move || {
                let state = focus.get_val();
                RingShadows::target(
                    color.get_val().ring,
                    state.focused && !state.disabled,
                    outline.get_val(),
                )
            },
        );
        let shadows = motion::bind(
            ctx,
            owner,
            bindings,
            shadow_target.as_state(),
            &theme.motion,
        );

        let background = motion::bind(
            ctx,
            owner,
            bindings,
            property(|p| p.background).as_state(),
            nova_policy.as_state(),
        );
        let border = motion::bind(
            ctx,
            owner,
            bindings,
            property(|p| p.border).as_state(),
            nova_policy.as_state(),
        );
        let foreground = motion::bind(
            ctx,
            owner,
            bindings,
            property(|p| p.foreground).as_state(),
            &theme.motion,
        );
        let unavailable = disabled.clone();
        let opacity_target = bindings.cell([unavailable.dependency()], move || {
            if unavailable.get_val() { 0.5 } else { 1.0 }
        });
        let opacity = motion::bind(
            ctx,
            owner,
            bindings,
            opacity_target.as_state(),
            nova_policy.as_state(),
        );
        let output = self.foreground.clone();
        bindings.watch(&foreground, move |value| output.set_if_changed(value));

        // The border-box knockout needs no overlay node. Keep the two shadows in the same
        // composited opacity scope as the border, fill and text, including during disable/reverse.
        self.surface
            .color(bindings.value([background.dependency()], move || {
                Brush::Solid(background.get_val())
            }))
            .border_color(bindings.value([border.dependency()], move || {
                Brush::Solid(border.get_val())
            }))
            .shadows(bindings.value([shadows.dependency()], move || shadows.get_val().layers()))
            .opacity(&opacity);
    }
}
