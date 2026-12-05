//! Independently composable native parts of the pinned Base Card. No part creates another part.
mod container;
mod context;
#[cfg(test)]
mod direction_tests;
mod media;
#[cfg(test)]
mod selector_frames;
#[cfg(test)]
mod selector_tests;
mod skin;
#[cfg(test)]
mod spacing_tests;
#[cfg(test)]
mod tests;
mod typography;
/// Native text children for mixed inline content and literal source text.
pub use crate::prose::{InlineText, TextNode};
use crate::theme::Theme;
pub use container::{CardHeaderInlineSize, use_card_header_inline_size};
use context::{CardPart, Kind};
use gfx_ui::{
    build::BuildContext,
    elements::DynChildren,
    macros::component,
    var::{DerivedCell, StateCell},
};
pub use media::{CardImage, CardImageRender, CardImageSurface};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardSize {
    #[default]
    Default,
    Sm,
}
/// A live Card spacing override. The default value uses the current style and Card size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CardSpacing(Option<f32>);

impl CardSpacing {
    pub fn pixels(value: f32) -> gfx_ui::errors::Result<Self> {
        if !value.is_finite() || value < 0.0 {
            return Err(anyhow::anyhow!("Card spacing must be finite and nonnegative").into());
        }
        Ok(Self(Some(value)))
    }
}

#[derive(Clone, Copy, Default)]
pub struct CardProps<'a> {
    pub size: CardSize,
    /// Optional live size. Replacing a source retires the old subscription without remounting.
    pub size_source: Option<&'a StateCell<CardSize>>,
    /// The native equivalent of a caller's --card-spacing declaration.
    pub spacing: Option<f32>,
    /// Live declaration with priority over `spacing`. Publish `CardSpacing::default()`
    /// to remove the override and use the current style and effective size.
    pub spacing_source: Option<&'a StateCell<CardSpacing>>,
}
/// The caller-added border-b (Header) or border-t (Footer) class. The class controls padding;
/// a separately authored numeric border width does not implicitly acquire that class.
#[derive(Clone, Copy, Default)]
pub struct CardSectionProps {
    pub border: bool,
}

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Card {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<CardPart>,
}
impl Card {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(CardPart::new(ctx, self.root.as_mut(), Kind::Card)?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    /// Observe the same resolved spacing that drives this Card's native layout.
    /// Retain the returned producer while binding caller-authored styles to it.
    pub fn resolved_spacing(&self) -> DerivedCell<f32> {
        self.part.as_ref().unwrap().resolved_spacing()
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: CardProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let spacing = props
            .spacing
            .map(CardSpacing::pixels)
            .transpose()?
            .unwrap_or_default();
        let node = self.part.as_ref().unwrap();
        node.part.validate(ctx)?;
        node.part.bindings.clear();
        node.bind_card(ctx, theme, props, spacing)?;
        skin::install(ctx, &mut self.root, node, theme, false)
    }
}
macro_rules! plain_part {
    ($name:ident,$kind:ident) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            pub root: DynChildren,
            #[default(None)]
            part: Option<CardPart>,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part = Some(CardPart::new(ctx, self.root.as_mut(), Kind::$kind)?);
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part.as_ref().unwrap().prepare(ctx)
            }
            /// Observe inherited Card spacing. Retain the returned producer while
            /// binding caller-authored styles to it.
            pub fn resolved_spacing(&self) -> DerivedCell<f32> {
                self.part.as_ref().unwrap().resolved_spacing()
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
            ) -> gfx_ui::errors::Result<()> {
                let node = self.part.as_ref().unwrap();
                node.part.validate(ctx)?;
                node.part.bindings.clear();
                skin::install(ctx, &mut self.root, node, theme, false)
            }
        }
    };
}
plain_part!(CardTitle, Title);
plain_part!(CardDescription, Description);
plain_part!(CardAction, Action);
plain_part!(CardContent, Content);
macro_rules! section_part {
    ($name:ident,$kind:ident) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name {
            #[child]
            pub root: DynChildren,
            #[default(None)]
            part: Option<CardPart>,
        }
        impl $name {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part = Some(CardPart::new(ctx, self.root.as_mut(), Kind::$kind)?);
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part.as_ref().unwrap().prepare(ctx)
            }
            /// Observe inherited Card spacing. Retain the returned producer while
            /// binding caller-authored styles to it.
            pub fn resolved_spacing(&self) -> DerivedCell<f32> {
                self.part.as_ref().unwrap().resolved_spacing()
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                props: CardSectionProps,
            ) -> gfx_ui::errors::Result<()> {
                let node = self.part.as_ref().unwrap();
                node.part.validate(ctx)?;
                node.part.bindings.clear();
                skin::install(ctx, &mut self.root, node, theme, props.border)
            }
        }
    };
}
section_part!(CardHeader, Header);
section_part!(CardFooter, Footer);
