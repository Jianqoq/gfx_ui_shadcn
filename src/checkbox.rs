//! Official Base Checkbox, including independently controlled mixed and checked states.
use crate::{
    bindings::Bindings,
    checkable::{self, CheckableEvents, CheckableState},
    interaction::Control,
    style::{ControlColors, Interaction},
    theme::{Mode, Theme, Tokens, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    var::StateCell,
};

const CHECK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m20 6-11 11-5-5"/></svg>"#;

#[derive(Clone, Copy, Default)]
pub struct CheckboxProps<'a> {
    pub accessible_name: &'a str,
    pub indeterminate: Option<&'a StateCell<bool>>,
    /// The containing FieldLabel's native focus-visible state suppresses the inner ring.
    pub field_label_focus: Option<&'a StateCell<bool>>,
}
#[component(hierarchy:root {surface {indicator} ring},initialize:initialize)]
pub struct Checkbox {
    #[child]
    pub root: Rect,
    // Keep the external status ring outside the opacity layer's bounded clip.
    #[child]
    #[opacity]
    pub surface: Rect,
    #[child]
    pub indicator: Svg,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Control::default())]
    control: Control,
}
fn colors(
    t: Tokens,
    interaction: Interaction,
    checked: bool,
    mixed: bool,
    invalid: bool,
    field_label_focus: bool,
) -> ControlColors {
    let dark = t.mode == Mode::Dark;
    // Base suppresses data-checked while mixed; the pinned wrapper still renders its Check glyph.
    let selected = checked && !mixed;
    let mut colors = ControlColors {
        background: if selected {
            t.primary
        } else if dark {
            alpha(t.input, 0.3)
        } else {
            Color::TRANSPARENT
        },
        foreground: if selected {
            t.primary_foreground
        } else {
            t.foreground
        },
        border: if invalid {
            if selected {
                t.primary
            } else {
                alpha(t.destructive, if dark { 0.5 } else { 1.0 })
            }
        } else if interaction.focused && !interaction.disabled {
            t.ring
        } else if selected {
            t.primary
        } else {
            t.input
        },
        ring: if invalid {
            alpha(
                t.destructive,
                (if dark { 0.4 } else { 0.2 }) * if interaction.disabled { 0.5 } else { 1.0 },
            )
        } else if interaction.focused && !interaction.disabled {
            alpha(t.ring, 0.5)
        } else {
            Color::TRANSPARENT
        },
    };
    if field_label_focus {
        colors.border = if selected { t.primary } else { t.input };
        colors.ring = Color::TRANSPARENT;
    }
    colors
}
impl Checkbox {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CheckableState,
        props: CheckboxProps<'_>,
        events: CheckableEvents,
    ) -> gfx_ui::errors::Result<()> {
        if props.accessible_name.trim().is_empty() {
            return Err(anyhow::anyhow!("Checkbox requires an accessible name").into());
        }
        self.drop_events(ctx)?;
        self.bindings.clear();
        checkable::install(
            self.root.as_mut(),
            ctx,
            &self.bindings,
            &self.control,
            state,
            props.accessible_name,
            events,
        );
        let mixed = props
            .indeterminate
            .cloned()
            .unwrap_or_else(|| StateCell::new(false));
        // Base Checkbox reserves Enter for its form; only Space toggles keyboard selection.
        self.root
            .activation_keys(gfx_ui::interaction::ActivationKeys::Space)
            .semantic_role(SemanticRole::Checkbox)
            .semantic_indeterminate(&mixed)
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .border_radius(BorderRadius::all(4.0));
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
        let parent_focus = props.field_label_focus.cloned().unwrap_or_default();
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
        let paint = |pick: fn(ControlColors) -> Color| {
            let p = palette.clone();
            self.bindings
                .value([p.dependency()], move || Brush::Solid(pick(p.get_val())))
        };
        self.surface
            .color(paint(|p| p.background))
            .border_color(paint(|p| p.border));
        let p = palette.clone();
        self.indicator
            .current_color(
                &self
                    .bindings
                    .cell([p.dependency()], move || p.get_val().foreground),
            )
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
        self.ring
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(-3.0))
            .inset_right(px(-3.0))
            .inset_top(px(-3.0))
            .inset_bottom(px(-3.0))
            .border_widths(BorderWidths::all(3.0))
            .border_radius(BorderRadius::all(7.0))
            .border_color(paint(|p| p.ring));
        let disabled = state.disabled.clone();
        self.surface
            .opacity(&self.bindings.cell([disabled.dependency()], move || {
                if disabled.get_val() { 0.5 } else { 1.0 }
            }));
        Ok(())
    }
}

#[cfg(test)]
mod field_label_tests {
    use super::*;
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
