//! Independently composable native parts of the pinned Base Marker recipe.
mod anchor;
mod context;
mod skin;
use crate::{
    data,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    prose::{ProseContext, ProseScope, TextLink},
    theme::Theme,
};
use context::{Kind, Part};
use gfx_ui::{
    Color,
    build::BuildContext,
    elements::{DynChildren, Rect, Svg, SvgDocument},
    layout::StyleExt,
    macros::component,
    text::TextStyleOverlay,
    var::{State, StateCell},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkerVariant {
    #[default]
    Default,
    Separator,
    Border,
}
impl MarkerVariant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Separator => "separator",
            Self::Border => "border",
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct MarkerProps<'a> {
    pub variant: MarkerVariant,
    pub variant_source: Option<&'a StateCell<MarkerVariant>>,
}
/// Native counterpart of markerVariants: variant-owned layout declarations only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkerRecipe {
    pub separator: bool,
    pub border_bottom: f32,
    pub padding_bottom: f32,
}
pub fn marker_variants(variant: MarkerVariant) -> MarkerRecipe {
    MarkerRecipe {
        separator: variant == MarkerVariant::Separator,
        border_bottom: if variant == MarkerVariant::Border {
            1.
        } else {
            0.
        },
        padding_bottom: if variant == MarkerVariant::Border {
            8.
        } else {
            0.
        },
    }
}

/// A native render target whose border and background paint on the same root as its layout.
pub trait MarkerSurface: StyleExt + 'static {
    fn marker_surface_mut(&mut self) -> &mut Rect;
}

impl MarkerSurface for Rect {
    fn marker_surface_mut(&mut self) -> &mut Rect {
        self
    }
}

impl MarkerSurface for DynChildren {
    fn marker_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

impl MarkerSurface for TextLink {
    fn marker_surface_mut(&mut self) -> &mut Rect {
        self.root.as_mut()
    }
}

/// Marker with a dynamic authored child host.
pub type Marker = MarkerRender<DynChildren>;

/// The source render slot represented by one retained caller-supplied native root.
#[component(hierarchy:root {before after},initialize:initialize,prepare:prepare)]
pub struct MarkerRender<W: MarkerSurface = DynChildren> {
    #[child]
    pub root: W,
    /// Native generated before-box; ordered independently of authored children.
    #[child]
    pub before: Rect,
    /// Native generated after-box; ordered independently of authored children.
    #[child]
    pub after: Rect,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    data: Option<data::Provider>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(anchor::Anchor::default())]
    anchor: anchor::Anchor,
    #[default(None)]
    text: Option<TextStyleOverlay>,
}
impl<W: MarkerSurface> MarkerRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Marker)?);
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        self.direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        self.text = Some(ctx.text_style_overlay(self.root.as_ref())?);
        skin::provide_icons(ctx, self.root.as_ref())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        let part = self.part.as_ref().unwrap();
        part.prepare(ctx)?;
        self.anchor
            .prepare(ctx, self.root.as_mut(), part.facts().get_val().anchor)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: MarkerProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        part.bindings.clear();
        let variant = props
            .variant_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.variant));
        let attributes = State::new(
            data::Attributes::default()
                .with("slot", "marker")
                .with("variant", variant.get_val().as_str()),
        );
        self.data.as_ref().unwrap().bind(ctx, &attributes)?;
        part.bindings.watch(&variant, move |v| {
            attributes.set_if_changed(
                data::Attributes::default()
                    .with("slot", "marker")
                    .with("variant", v.as_str()),
            );
        });
        skin::root(
            ctx,
            self.root.as_mut(),
            part,
            theme,
            variant.clone(),
            self.anchor.hovered(),
            self.text.as_ref().unwrap(),
        )?;
        // Taffy's flex direction is a local declaration. Resolve the authored
        // direction through the same window scope as other native flex recipes.
        let flow = self.direction.as_ref().unwrap().source();
        self.root
            .layout_direction(&part.bindings.cell([flow.dependency()], move || {
                flow.get_val().unwrap_or_default()
            }));
        skin::line(&mut self.before, part, theme, variant.clone(), true);
        skin::line(&mut self.after, part, theme, variant, false);
        Ok(())
    }
}

#[component(hierarchy:root {glyph},initialize:initialize,prepare:prepare)]
pub struct MarkerIcon {
    #[child]
    pub root: DynChildren,
    /// Optional ordinary SVG child. Arbitrary caller content can also be added to root.
    #[child]
    pub glyph: Svg,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    data: Option<data::Provider>,
}
impl MarkerIcon {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Icon)?);
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        skin::provide_icons(ctx, self.root.as_ref())?;
        self.glyph.visible(false);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        svg: Option<&str>,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        // Parse before mutating the current icon or its inherited style/metadata.
        let document = svg
            .map(|s| SvgDocument::parse(s, Color::BLACK))
            .transpose()?;
        part.bindings.clear();
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "marker-icon")),
        )?;
        skin::icon(&mut self.root, &mut self.glyph);
        self.glyph.inherit_current_color(ctx)?;
        self.glyph.visible(document.is_some());
        if let Some(document) = document {
            self.glyph.document(document);
        }
        Ok(())
    }
}

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct MarkerContent {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<Part>,
    #[default(None)]
    data: Option<data::Provider>,
    #[default(None)]
    prose: Option<ProseScope>,
}
impl MarkerContent {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::Content)?);
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        // A retained child keeps this weak recipe across configure calls. Replacing the
        // provider there would retire its style while the native Content node still exists.
        self.prose = Some(ProseScope::direct_links_with_style(
            ctx,
            self.root.as_mut(),
            3,
            false,
        )?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        part.validate(ctx)?;
        part.bindings.clear();
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "marker-content")),
        )?;
        skin::content(ctx, &mut self.root, part)
    }
    /// Direct-child anchor recipe for shared native inline formatting or TextLink content.
    pub fn prose(&self) -> Option<ProseContext> {
        self.prose.as_ref().map(ProseScope::context)
    }
}

#[cfg(test)]
mod tests;
