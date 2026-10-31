//! The official Loader2 indicator, rotated on a native reusable timeline with Status semantics.
use crate::{animation_cycle, bindings::Bindings, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{Rect, Svg, SvgDocument},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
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
#[component(hierarchy:root {icon},initialize:initialize)]
pub struct Spinner {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl Spinner {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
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
        let document = SvgDocument::parse(LOADER, theme.tokens.get_val().foreground)?;
        self.drop_events(ctx)?;
        self.bindings.clear();
        self.drop_animations(ctx)?;
        self.root
            .width(px(props.size))
            .height(px(props.size))
            .flex_shrink(0.0)
            .semantic_role(SemanticRole::Status)
            .accessible_name(props.label);
        let t = theme.tokens.clone();
        let color = self
            .bindings
            .cell([t.dependency()], move || t.get_val().foreground);
        self.icon
            .document(document)
            .current_color(&color)
            .width(pct(100.0))
            .height(pct(100.0));
        let phase = animation_cycle::bind(
            ctx,
            self.root.as_mut(),
            &self.bindings,
            &theme.motion,
            Duration::from_secs(1),
        );
        let center = f64::from(props.size) * 0.5;
        self.icon
            .translate(&self.bindings.cell([phase.dependency()], move || {
                let a = gfx_ui::lib::peniko::kurbo::Affine::translate((center, center));
                a * gfx_ui::lib::peniko::kurbo::Affine::rotate(
                    f64::from(phase.get_val()) * std::f64::consts::TAU,
                ) * gfx_ui::lib::peniko::kurbo::Affine::translate((-center, -center))
            }));
        Ok(())
    }
}
