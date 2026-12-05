//! Official Base Checkbox, including independently controlled mixed and checked states.
use crate::{
    bindings::Bindings,
    checkable::{self, CheckableEvents, CheckableState, HitArea},
    interaction::{ButtonAvailability, Control},
    style::{ControlColors, Interaction},
    theme::{Theme, Tokens},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg},
    interaction::{ActivationKeys, PointerEvents},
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
#[component(hierarchy:root {surface {indicator} ring hit_target},initialize:initialize,prepare:prepare)]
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
    #[child]
    hit_target: HitArea,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Control::default())]
    control: Control,
    #[default(None)]
    model: Option<checkable::Model>,
}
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
        interaction,
        checked && !mixed,
        invalid,
        field_label_focus,
    )
}

impl Checkbox {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.surface.set_pointer_events(PointerEvents::None);
        self.ring.set_pointer_events(PointerEvents::None);
        // The child owns hit geometry. The original root still owns focus and one activation.
        self.root
            .interaction_handle()
            .set_descendant_click_activation(true);
        self.model = Some(checkable::Model::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.model.as_ref().unwrap().prepare(ctx)
    }
    pub fn context(&self) -> checkable::CheckableContext {
        self.model.as_ref().unwrap().context()
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CheckableState,
        props: CheckboxProps<'_>,
        events: CheckableEvents,
    ) -> gfx_ui::errors::Result<()> {
        let mixed = props
            .indeterminate
            .cloned()
            .unwrap_or_else(|| StateCell::new(false));
        self.model
            .as_ref()
            .unwrap()
            .configure(ctx, state, mixed.clone(), events)?;
        self.drop_events(ctx)?;
        self.bindings.clear();
        let model = self.model.as_ref().unwrap();
        let availability = ButtonAvailability::new(
            &self.bindings,
            model.fieldset(),
            &state.disabled,
            false,
            false,
        );
        let root = self.root.as_mut();
        // Base Checkbox reserves Enter for its form; only Space toggles keyboard selection.
        self.control.install_with_keys(
            root,
            ctx,
            &self.bindings,
            &availability.native_disabled,
            ActivationKeys::Space,
        );
        checkable::install_semantics(root, state, props.accessible_name);
        let context = model.context();
        root.on_activated(ctx, move |event| context.activate(event));
        // The aria-disabled span keeps its pointer geometry and programmatic focus.
        availability.install(root, &self.bindings);
        root.semantic_role(SemanticRole::Checkbox)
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
        let paint_disabled = state.disabled.clone();
        let parent_focus = props.field_label_focus.cloned().unwrap_or_default();
        let palette = self.bindings.cell(
            [
                tokens.dependency(),
                interaction.dependency(),
                checked.dependency(),
                mixed.dependency(),
                invalid.dependency(),
                parent_focus.dependency(),
                paint_disabled.dependency(),
            ],
            move || {
                let mut interaction = interaction.get_val();
                interaction.disabled = paint_disabled.get_val();
                colors(
                    tokens.get_val(),
                    interaction,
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

impl Drop for Checkbox {
    fn drop(&mut self) {
        self.bindings.clear();
        if let Some(model) = &self.model {
            model.retire();
        }
    }
}
impl crate::form::FormControl for Checkbox {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<crate::form::Control> {
        self.model.as_ref().unwrap().form_control(ctx)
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
