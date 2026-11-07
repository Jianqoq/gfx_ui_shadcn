//! One native anchor, inheriting its resting color before the source color transition.
use super::{BreadcrumbLinkEvents, BreadcrumbLinkProps};
use crate::{bindings::Bindings, motion, prose::TextLink, theme::Theme};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    macros::component,
    text::{TextColorReading, TextColorScope, TextStyle},
};
#[component(hierarchy:root, initialize:initialize, prepare:prepare)]
pub struct BreadcrumbLink {
    #[child]
    pub root: TextLink,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    color: Option<TextColorReading>,
}
impl BreadcrumbLink {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.color = Some(ctx.text_color_reader(self.id(), TextColorScope::Ancestors)?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.color.as_ref().unwrap().prepare(ctx)?;
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: BreadcrumbLinkProps<'_>,
        events: BreadcrumbLinkEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.color.as_ref().unwrap().prepare(ctx)?;
        self.root.configure(ctx, theme, None, props, events)?;
        self.bindings.clear();
        let (base, state, tokens) = (
            self.color.as_ref().unwrap().source(),
            self.root.interaction_state(),
            theme.tokens.clone(),
        );
        let target = self.bindings.cell(
            [base.dependency(), state.dependency(), tokens.dependency()],
            move || {
                if state.get_val().hovered {
                    return tokens.get_val().foreground;
                }
                match base.get_ref().as_ref() {
                    Some(Brush::Solid(color)) => *color,
                    None => Color::WHITE,
                    Some(_) => tokens.get_val().foreground,
                }
            },
        );
        let paint = motion::bind(
            ctx,
            self.id(),
            &self.bindings,
            target.as_state(),
            &theme.motion,
        );
        let (base, state, tokens) = (
            self.color.as_ref().unwrap().source(),
            self.root.interaction_state(),
            theme.tokens.clone(),
        );
        ctx.provide_default_text_style(
            self.id(),
            self.bindings.value(
                [
                    base.dependency(),
                    state.dependency(),
                    tokens.dependency(),
                    paint.dependency(),
                ],
                move || {
                    // Non-solid native text brushes are an extension beyond CSS color. Preserve them
                    // at rest and use a discrete hover declaration instead of fabricating a solid base.
                    let discrete = base
                        .get_ref()
                        .as_ref()
                        .is_some_and(|brush| !matches!(brush, Brush::Solid(_)));
                    TextStyle {
                        color: if discrete {
                            state
                                .get_val()
                                .hovered
                                .then(|| Brush::Solid(tokens.get_val().foreground))
                        } else {
                            Some(Brush::Solid(paint.get_val()))
                        },
                        ..Default::default()
                    }
                },
            ),
        )?;
        Ok(())
    }
}
