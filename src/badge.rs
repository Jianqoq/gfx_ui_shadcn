//! Native Badge and the same skin on caller-owned render roots.
mod recipe;
mod skin;

pub use crate::style::Variant as BadgeVariant;
use crate::{
    data,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg, SvgDocument, Text},
    interaction::PointerEvents,
    layout::StyleExt,
    macros::component,
    prelude::*,
    text::TextUnderline,
    var::{State, StateCell},
};
pub use recipe::{BadgeRecipe, BadgeVisualState, badge_variants};
use skin::Skin;

#[derive(Clone, Copy, Default)]
pub struct BadgeProps<'a> {
    pub label: &'a str,
    pub variant: BadgeVariant,
    pub icon: Option<&'a str>,
}

/// Convenience Badge with a text label and an optional leading SVG.
#[component(hierarchy:root {icon label},initialize:initialize,prepare:prepare)]
pub struct Badge {
    #[child]
    pub root: Rect,
    #[child]
    pub label: Text,
    #[child]
    pub icon: Svg,
    #[default(None)]
    skin: Option<Skin>,
    #[default(None)]
    icon_data: Option<data::Provider>,
    #[default(State::new(data::Attributes::default()))]
    icon_attributes: State<data::Attributes>,
}

impl Badge {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin = Some(Skin::new(ctx, self.root.as_mut())?);
        self.label
            .family(FONT_FAMILY)
            .underline(&self.skin.as_ref().unwrap().underline());
        style_icon(ctx, self.icon.as_mut())?;
        self.icon.visible(false);
        let provider = data::Provider::new(ctx, self.icon.as_ref())?;
        provider.bind(ctx, &self.icon_attributes)?;
        self.icon_data = Some(provider);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin.as_mut().unwrap().prepare(ctx, self.root.as_mut())
    }

    pub fn configure(
        &mut self,
        theme: &Theme,
        props: BadgeProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        // Parse before replacing the label, variant or registered icon marker.
        let document = props
            .icon
            .map(|svg| SvgDocument::parse(svg, Color::BLACK))
            .transpose()?;
        self.skin.as_ref().unwrap().configure(
            theme,
            BadgeRenderProps {
                variant: props.variant,
                ..Default::default()
            },
        )?;
        self.label.text(props.label.to_owned());
        self.icon_attributes.set_if_changed(if document.is_some() {
            BadgeIconEdge::Start.attributes()
        } else {
            data::Attributes::default()
        });
        self.icon.visible(document.is_some());
        if let Some(document) = document {
            self.icon.document(document);
        }
        Ok(())
    }
}

/// A render target with a Rect surface on its actual native root.
pub trait BadgeSurface: Widget + StyleExt + 'static {
    fn badge_surface_mut(&mut self) -> &mut Rect;
}
impl BadgeSurface for Rect {
    fn badge_surface_mut(&mut self) -> &mut Rect {
        self
    }
}
impl BadgeSurface for DynChildren {
    fn badge_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

#[derive(Clone, Copy, Default)]
pub struct BadgeRenderProps<'a> {
    pub variant: BadgeVariant,
    pub variant_source: Option<&'a StateCell<BadgeVariant>>,
    pub invalid: Option<&'a StateCell<bool>>,
    /// Use the source's anchor-only hover selectors, including for an anchor placeholder.
    /// Focus, URL and activation remain owned by the render target.
    pub anchor: bool,
}

/// Compose the Badge recipe directly onto an authored native root and its children.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct BadgeRender<W: BadgeSurface = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    skin: Option<Skin>,
}

impl<W: BadgeSurface> BadgeRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin = Some(Skin::new(ctx, self.root.as_mut())?);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin.as_mut().unwrap().prepare(ctx, self.root.as_mut())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: BadgeRenderProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let skin = self.skin.as_mut().unwrap();
        skin.prepare(ctx, self.root.as_mut())?;
        skin.configure(theme, props)
    }

    /// Bind this to authored text to apply the Link variant's decoration to its shaped lines.
    pub fn underline(&self) -> StateCell<Option<TextUnderline>> {
        self.skin.as_ref().unwrap().underline()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeIconEdge {
    #[default]
    Unmarked,
    Start,
    End,
}
impl BadgeIconEdge {
    fn attributes(self) -> data::Attributes {
        let attrs = data::Attributes::default();
        match self {
            Self::Unmarked => attrs,
            Self::Start => attrs.with("icon", "inline-start"),
            Self::End => attrs.with("icon", "inline-end"),
        }
    }
}

/// A direct native Badge SVG. The alias preserves its SVG root, with inherited currentColor.
#[component(hierarchy:root,initialize:initialize)]
pub struct BadgeIcon {
    #[child]
    pub root: Svg,
    #[default(None)]
    data: Option<data::Provider>,
}

impl BadgeIcon {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        style_icon(ctx, self.root.as_mut())?;
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        Ok(())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        svg: &str,
        edge: BadgeIconEdge,
    ) -> gfx_ui::errors::Result<()> {
        let document = SvgDocument::parse(svg, Color::BLACK)?;
        self.data
            .as_ref()
            .unwrap()
            .bind(ctx, &State::new(edge.attributes()))?;
        self.root.document(document);
        Ok(())
    }
}

fn style_icon(ctx: &mut BuildContext, icon: &mut Svg) -> gfx_ui::errors::Result<()> {
    icon.width(px(12.0)).height(px(12.0));
    icon.set_pointer_events(PointerEvents::None);
    icon.inherit_current_color(ctx)?;
    Ok(())
}
