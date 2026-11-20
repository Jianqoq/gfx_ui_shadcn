//! The default anchor or a caller-owned render root with the same inherited color transition.
use super::{BreadcrumbLinkEvents, BreadcrumbLinkProps};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider, SourceElement},
    interaction::HoverObservers,
    motion,
    prose::TextLink,
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    layout::StyleExt,
    macros::component,
    text::{TextColorReading, TextStyle, TextStyleOverlay},
    var::{State, StateCell},
};

#[derive(Clone, Copy, Default)]
pub struct BreadcrumbLinkRenderProps<'a> {
    /// Override the root's source tag for selectors. Native accessibility remains root-owned.
    pub element: Option<SourceElement>,
    /// Declarations on BreadcrumbLink.
    pub attributes: Option<&'a State<Attributes>>,
    /// Declarations on the authored render element take precedence, including explicit removals.
    pub render_attributes: Option<&'a State<Attributes>>,
}

#[component(hierarchy:root, initialize:initialize, prepare:prepare)]
pub struct BreadcrumbLink<W: Widget + StyleExt + 'static = TextLink> {
    #[child]
    pub root: W,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    color: Option<TextColorReading>,
    #[default(None)]
    text_overlay: Option<TextStyleOverlay>,
    #[default(None)]
    data: Option<Provider>,
    #[default(None)]
    hover: Option<HoverObservers>,
}

impl BreadcrumbLink<TextLink> {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: BreadcrumbLinkProps<'_>,
        events: BreadcrumbLinkEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.root.configure(ctx, theme, None, props, events)?;
        // The native Text child represents the anchor's inline text, which uses its assigned width.
        self.root.label.min_width(gfx_ui::prelude::px(0.0));
        self.hover = None;
        self.bindings.clear();
        self.bind_attributes(ctx, Default::default())?;
        let interaction = self.root.interaction_state();
        let hovered = self.bindings.cell([interaction.dependency()], move || {
            interaction.get_val().hovered
        });
        self.bind_color(ctx, theme, hovered.as_state())
    }
}

impl<W: Widget + StyleExt + 'static> BreadcrumbLink<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let text_overlay = ctx.text_style_overlay(self.root.as_ref())?;
        self.color = Some(text_overlay.underlying_color(ctx)?);
        self.text_overlay = Some(text_overlay);
        self.data = Some(Provider::new(ctx, self.root.as_ref())?);
        // A disabled HTML button still matches CSS :hover. Native activation, focus and
        // pointer-events keep their own policy on the authored element.
        self.root.interaction_handle().set_hover_when_disabled(true);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.color.as_ref().unwrap().prepare(ctx)?;
        if let Some(hover) = &mut self.hover {
            hover.prepare(ctx, self.root.as_mut());
        }
        Ok(())
    }

    /// Apply the breadcrumb declaration to the actual authored widget. The widget retains its
    /// child content, role, focus and activation. Set up its own behavior before calling this.
    pub fn configure_render(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: BreadcrumbLinkRenderProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.data.as_ref().unwrap().validate(ctx)?;
        self.bindings.clear();
        self.bind_attributes(ctx, props)?;
        let hover = self.hover.get_or_insert_with(HoverObservers::default);
        hover.prepare(ctx, self.root.as_mut());
        let hovered = hover.hovered.clone();
        self.bind_color(ctx, theme, &hovered)
    }

    fn bind_attributes(
        &self,
        ctx: &BuildContext,
        props: BreadcrumbLinkRenderProps<'_>,
    ) -> anyhow::Result<()> {
        let data = self.data.as_ref().unwrap();
        let base = Attributes::default().with("slot", "breadcrumb-link");
        let sources = [props.attributes, props.render_attributes];
        if sources.iter().all(Option::is_none) {
            data.bind(ctx, &State::new(base))?;
        } else {
            let sources = sources.map(|source| source.cloned());
            let inputs = sources
                .each_ref()
                .map(|source| source.as_ref().map(State::dependency));
            let attributes = self.bindings.value(inputs.into_iter().flatten(), move || {
                let mut attributes = base.clone();
                for source in sources.iter().flatten() {
                    attributes.overlay(&source.get_ref());
                }
                attributes
            });
            data.bind(ctx, attributes.as_state())?;
        }
        data.set_source_element(props.element);
        Ok(())
    }

    fn bind_color(
        &self,
        ctx: &mut BuildContext,
        theme: &Theme,
        hovered: &StateCell<bool>,
    ) -> gfx_ui::errors::Result<()> {
        let inherited = self.color.as_ref().unwrap();
        inherited.prepare(ctx)?;
        let (base, hover, tokens) = (inherited.source(), hovered.clone(), theme.tokens.clone());
        let target = self.bindings.cell(
            [base.dependency(), hover.dependency(), tokens.dependency()],
            move || {
                if hover.get_val() {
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
        let (base, hover, tokens) = (inherited.source(), hovered.clone(), theme.tokens.clone());
        self.text_overlay.as_ref().unwrap().set(
            ctx,
            self.bindings.value(
                [
                    base.dependency(),
                    hover.dependency(),
                    tokens.dependency(),
                    paint.dependency(),
                ],
                move || {
                    // Keep inherited non-solid brushes at rest. CSS color animation is solid.
                    let discrete = base
                        .get_ref()
                        .as_ref()
                        .is_some_and(|brush| !matches!(brush, Brush::Solid(_)));
                    TextStyle {
                        color: if discrete {
                            hover
                                .get_val()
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

#[cfg(test)]
mod tests;
