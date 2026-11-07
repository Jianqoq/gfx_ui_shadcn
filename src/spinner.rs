//! The official Loader2 indicator, rotated on a native reusable timeline with Status semantics.
use crate::{
    animation_cycle::RetainedCycle,
    bindings::Bindings,
    data::{Attributes, Provider},
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::Svg,
    layout::StyleExt,
    lib::peniko::kurbo::Affine,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::{TextColorReading, TextColorScope},
    var::{State, StateCell},
};
use std::time::Duration;
// Lucide LoaderCircle / Loader2, version 0.474.0. ISC notice: assets/ISC-Lucide.txt.
const LOADER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-6.219-8.56"/></svg>"#;
#[derive(Clone, Copy)]
pub struct SpinnerProps<'a> {
    pub label: &'a str,
    pub size: f32,
}
impl Default for SpinnerProps<'_> {
    fn default() -> Self {
        Self {
            label: "Loading",
            size: 16.0,
        }
    }
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Spinner {
    /// The rotating SVG and the status node are the same native root.
    #[child]
    pub root: Svg,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    attributes: Option<Provider>,
    #[default(None)]
    inherited: Option<TextColorReading>,
    #[default(None)]
    cycle: Option<RetainedCycle>,
}
impl Spinner {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let attributes = Provider::new(ctx, self.root.as_ref())?;
        attributes.bind(
            ctx,
            &State::new(Attributes::default().with("slot", "spinner")),
        )?;
        self.attributes = Some(attributes);
        self.inherited = Some(ctx.text_color_reader(self.id(), TextColorScope::SelfAndAncestors)?);

        let defaults = SpinnerProps::default();
        self.root
            .width(px(defaults.size))
            .height(px(defaults.size))
            .semantic_role(SemanticRole::Status)
            .accessible_name(defaults.label)
            .data(LOADER)?;
        let measured = StateCell::new((defaults.size, defaults.size));
        let layout_size = measured.clone();
        let owner = self.id();
        self.root.on_layout_update(ctx, move |event| {
            layout_size.set_if_changed(event.build_context()?.tree.node(owner)?.size());
            Ok(())
        });
        let cycle = RetainedCycle::new(ctx, self.root.as_mut(), Duration::from_secs(1))?;
        let phase = cycle.phase.clone();
        self.root.translate(&cycle.bindings.cell(
            [measured.dependency(), phase.dependency()],
            move || {
                let (width, height) = measured.get_val();
                let center = (f64::from(width) * 0.5, f64::from(height) * 0.5);
                Affine::translate(center)
                    * Affine::rotate(f64::from(phase.get_val()) * std::f64::consts::TAU)
                    * Affine::translate((-center.0, -center.1))
            },
        ));
        self.cycle = Some(cycle);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.inherited.as_ref().unwrap().prepare(ctx)?;
        Ok(())
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: SpinnerProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        if !props.size.is_finite() || props.size < 0.0 {
            return Err(anyhow::anyhow!("Spinner size must be finite and nonnegative").into());
        }
        self.attributes.as_ref().unwrap().validate(ctx)?;
        self.bindings.clear();
        self.root
            .width(px(props.size))
            .height(px(props.size))
            .accessible_name(props.label);
        let inherited = self.inherited.as_ref().unwrap().source();
        let tokens = theme.tokens.clone();
        let color = self
            .bindings
            .cell(
                [inherited.dependency(), tokens.dependency()],
                move || match inherited.get_ref().as_ref() {
                    Some(Brush::Solid(color)) => *color,
                    _ => tokens.get_val().foreground,
                },
            );
        self.root.current_color(&color);
        self.cycle
            .as_ref()
            .unwrap()
            .bind_policy(&self.bindings, &theme.motion);
        Ok(())
    }
}
