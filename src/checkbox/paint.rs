//! The pinned checkbox box and independently timed paint properties.
use super::CheckboxRender;
use crate::{
    checkable::{self, CheckableState},
    motion::{self, RingShadows},
    style::{ControlColors, Interaction, Style},
    theme::{Theme, Tokens},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    layout::StyleExt,
    motion::MotionPolicy,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    var::StateCell,
};

const CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m20 6-11 11-5-5"/></svg>"#;

fn colors(
    t: Tokens,
    interaction: Interaction,
    checked: bool,
    mixed: bool,
    invalid: bool,
    field_label_focus: bool,
) -> ControlColors {
    checkable::colors(
        t,
        // Checkbox disabled paint uses the same ring alpha in the root opacity scope.
        Interaction {
            focused: interaction.focused && !interaction.disabled,
            disabled: false,
            ..interaction
        },
        checked && !mixed,
        invalid,
        field_label_focus,
    )
}

impl<W: Widget + StyleExt + 'static> CheckboxRender<W> {
    pub(super) fn configure_paint(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CheckableState,
        field_label_focus: Option<StateCell<bool>>,
        mixed: StateCell<bool>,
    ) -> gfx_ui::errors::Result<()> {
        self.surface
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .border_radius(BorderRadius::all(4.0))
            .border_widths(BorderWidths::all(1.0));
        let tokens = theme.tokens.clone();
        let interaction = self.control.state.clone();
        let checked = state.checked.clone();
        let invalid = state.invalid.clone();
        let paint_mixed = mixed.clone();

        let parent_focus = field_label_focus.unwrap_or_default();
        let shadow_interaction = interaction.clone();
        let shadow_invalid = invalid.clone();
        let shadow_parent_focus = parent_focus.clone();
        let palette = self.bindings.cell(
            [
                tokens.dependency(),
                interaction.dependency(),
                checked.dependency(),
                mixed.dependency(),
                invalid.dependency(),
                parent_focus.dependency(),
            ],
            move || {
                colors(
                    tokens.get_val(),
                    interaction.get_val(),
                    checked.get_val(),
                    paint_mixed.get_val(),
                    invalid.get_val(),
                    parent_focus.get_val(),
                )
            },
        );
        let policy_for = |animated_style| {
            let style = theme.style.clone();
            let policy = theme.motion.clone();
            self.bindings
                .cell([style.dependency(), policy.dependency()], move || {
                    if style.get_val() == animated_style {
                        policy.get_val()
                    } else {
                        MotionPolicy::Instant
                    }
                })
        };
        let nova = policy_for(Style::Nova);
        let vega = policy_for(Style::Vega);
        let owner = self.id();
        let paint = |pick: fn(ControlColors) -> Color, ctx: &mut BuildContext| {
            let p = palette.clone();
            let target = self
                .bindings
                .cell([p.dependency()], move || pick(p.get_val()));
            motion::bind(
                ctx,
                owner,
                &self.bindings,
                target.as_state(),
                nova.as_state(),
            )
        };
        let background = paint(|p| p.background, ctx);
        let border = paint(|p| p.border, ctx);
        let foreground = paint(|p| p.foreground, ctx);
        let style = theme.style.clone();
        let target = self.bindings.cell(
            [
                style.dependency(),
                palette.dependency(),
                shadow_interaction.dependency(),
                shadow_invalid.dependency(),
                shadow_parent_focus.dependency(),
            ],
            move || {
                let interaction = shadow_interaction.get_val();
                let ring = !shadow_parent_focus.get_val()
                    && (shadow_invalid.get_val() || (interaction.focused && !interaction.disabled));
                RingShadows::target(palette.get_val().ring, ring, style.get_val() == Style::Vega)
            },
        );
        // Nova transitions each color independently and applies its shadow immediately.
        // Vega transitions the ring as part of the same CSS shadow list as its elevation.
        let shadows = motion::bind(
            ctx,
            owner,
            &self.bindings,
            target.as_state(),
            vega.as_state(),
        );
        self.surface
            .color(self.bindings.value([background.dependency()], move || {
                Brush::Solid(background.get_val())
            }))
            .border_color(self.bindings.value([border.dependency()], move || {
                Brush::Solid(border.get_val())
            }))
            .shadows(
                self.bindings
                    .value([shadows.dependency()], move || shadows.get_val().layers()),
            );
        self.indicator
            .current_color(&foreground)
            .width(px(14.0))
            .height(px(14.0))
            .flex_shrink(0.0)
            .data(CHECK)?;

        let checked = state.checked.clone();
        self.indicator.visible(
            &self
                .bindings
                .cell([checked.dependency(), mixed.dependency()], move || {
                    checked.get_val() || mixed.get_val()
                }),
        );

        Ok(())
    }
}

#[cfg(test)]
mod field_label_tests {
    use super::*;
    use crate::theme::Mode;
    #[test]
    fn a_focused_containing_label_owns_the_ring_and_control_border_priority() {
        for mode in [Mode::Light, Mode::Dark] {
            let t = Tokens::neutral(mode);
            for (checked, mixed) in [(false, false), (true, false), (true, true)] {
                let interaction = Interaction {
                    focused: true,
                    ..Default::default()
                };
                let normal = colors(t, interaction, checked, mixed, true, false);
                let contained = colors(t, interaction, checked, mixed, true, true);
                assert_ne!(normal.ring, Color::TRANSPARENT);
                assert_eq!(contained.ring, Color::TRANSPARENT);
                assert_eq!(
                    contained.border,
                    if checked && !mixed {
                        t.primary
                    } else {
                        t.input
                    }
                );
                assert_eq!(contained.background, normal.background);
                assert_eq!(contained.foreground, normal.foreground);
            }
        }
    }
}
