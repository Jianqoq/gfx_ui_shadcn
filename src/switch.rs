//! Official Base Switch with both sizes and native keyboard/accessibility activation.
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
    elements::Rect,
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwitchSize {
    #[default]
    Default,
    Sm,
}
impl SwitchSize {
    fn metrics(self) -> (f32, f32, f32) {
        match self {
            Self::Default => (32.0, 18.4, 16.0),
            Self::Sm => (24.0, 14.0, 12.0),
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct SwitchProps<'a> {
    pub accessible_name: &'a str,
    pub size: SwitchSize,
}
#[component(hierarchy:root {surface {thumb} ring},initialize:initialize,prepare:prepare)]
pub struct Switch {
    #[child]
    pub root: Rect,
    // Keep the external status ring outside the opacity layer's bounded clip.
    #[child]
    #[opacity]
    pub surface: Rect,
    #[child]
    pub thumb: Rect,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Control::default())]
    control: Control,
    #[default(None)]
    model: Option<checkable::Model>,
}
fn colors(t: Tokens, interaction: Interaction, checked: bool, invalid: bool) -> ControlColors {
    let dark = t.mode == Mode::Dark;
    ControlColors {
        background: if checked {
            t.primary
        } else {
            alpha(t.input, if dark { 0.8 } else { 1.0 })
        },
        foreground: if !dark {
            t.background
        } else if checked {
            t.primary_foreground
        } else {
            t.foreground
        },
        border: if invalid {
            alpha(t.destructive, if dark { 0.5 } else { 1.0 })
        } else if interaction.focused && !interaction.disabled {
            t.ring
        } else {
            Color::TRANSPARENT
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
    }
}
impl Switch {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.ring
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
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
        props: SwitchProps<'_>,
        events: CheckableEvents,
    ) -> gfx_ui::errors::Result<()> {
        if props.accessible_name.trim().is_empty() {
            return Err(anyhow::anyhow!("Switch requires an accessible name").into());
        }
        self.model.as_ref().unwrap().configure(
            ctx,
            state,
            gfx_ui::var::StateCell::new(false),
            events,
        )?;
        self.drop_events(ctx)?;
        self.bindings.clear();
        let context = self.context();
        checkable::install(
            self.root.as_mut(),
            ctx,
            &self.bindings,
            &self.control,
            state,
            props.accessible_name,
            context,
        );
        let (width, height, thumb) = props.size.metrics();
        self.root
            .semantic_role(SemanticRole::Switch)
            .width(px(width))
            .height(px(height))
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .border_radius(BorderRadius::all(height / 2.0));
        self.surface
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .border_radius(BorderRadius::all(height / 2.0))
            .border_widths(BorderWidths::all(1.0));
        let tokens = theme.tokens.clone();
        let interaction = self.control.state.clone();
        let checked = state.checked.clone();
        let invalid = state.invalid.clone();
        let palette = self.bindings.cell(
            [
                tokens.dependency(),
                interaction.dependency(),
                checked.dependency(),
                invalid.dependency(),
            ],
            move || {
                colors(
                    tokens.get_val(),
                    interaction.get_val(),
                    checked.get_val(),
                    invalid.get_val(),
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
        self.thumb
            .width(px(thumb))
            .height(px(thumb))
            .flex_shrink(0.0)
            .border_radius(BorderRadius::all(thumb / 2.0))
            .color(paint(|p| p.foreground));
        let checked = state.checked.clone();
        self.thumb
            .translate(&self.bindings.cell([checked.dependency()], move || {
                gfx_ui::lib::peniko::kurbo::Affine::translate((
                    if checked.get_val() {
                        f64::from(thumb - 2.0)
                    } else {
                        0.0
                    },
                    0.0,
                ))
            }));
        self.ring
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(-3.0))
            .inset_right(px(-3.0))
            .inset_top(px(-3.0))
            .inset_bottom(px(-3.0))
            .border_widths(BorderWidths::all(3.0))
            .border_radius(BorderRadius::all(height / 2.0 + 3.0))
            .border_color(paint(|p| p.ring));
        let disabled = state.disabled.clone();
        self.surface
            .opacity(&self.bindings.cell([disabled.dependency()], move || {
                if disabled.get_val() { 0.5 } else { 1.0 }
            }));
        Ok(())
    }
}

impl Drop for Switch {
    fn drop(&mut self) {
        self.bindings.clear();
        if let Some(model) = &self.model {
            model.retire();
        }
    }
}
impl crate::form::FormControl for Switch {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<crate::form::Control> {
        self.model.as_ref().unwrap().form_control(ctx)
    }
}
