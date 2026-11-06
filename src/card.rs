//! Independently composable native parts of the pinned Base Card. No part creates another part.
mod context;
mod media;
#[cfg(test)]
mod selector_tests;
mod skin;
#[cfg(test)]
mod tests;
/// Native text children for mixed inline content and literal source text.
pub use crate::prose::{InlineText, TextNode};
use crate::theme::Theme;
use context::{CardPart, Kind};
use gfx_ui::{build::BuildContext, elements::DynChildren, macros::component, var::StateCell};
pub use media::CardImage;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardSize {
    #[default]
    Default,
    Sm,
}
#[derive(Clone, Copy, Default)]
pub struct CardProps<'a> {
    pub size: CardSize,
    /// Optional live size. Replacing a source retires the old subscription without remounting.
    pub size_source: Option<&'a StateCell<CardSize>>,
    /// The native equivalent of a caller's --card-spacing declaration.
    pub spacing: Option<f32>,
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
        self.part = Some(CardPart::new(ctx, self.root.as_ref(), Kind::Card)?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().part.prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: CardProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        if props.spacing.is_some_and(|s| !s.is_finite() || s < 0.0) {
            return Err(anyhow::anyhow!("Card spacing must be finite and nonnegative").into());
        }
        let node = self.part.as_ref().unwrap();
        node.part.validate(ctx)?;
        node.part.bindings.clear();
        node.bind_card(ctx, theme, props)?;
        skin::install(ctx, &mut self.root, &node.part, theme, false)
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
                self.part = Some(CardPart::new(ctx, self.root.as_ref(), Kind::$kind)?);
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part.as_ref().unwrap().part.prepare(ctx)
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
            ) -> gfx_ui::errors::Result<()> {
                let part = &self.part.as_ref().unwrap().part;
                part.validate(ctx)?;
                part.bindings.clear();
                skin::install(ctx, &mut self.root, part, theme, false)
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
                self.part = Some(CardPart::new(ctx, self.root.as_ref(), Kind::$kind)?);
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part.as_ref().unwrap().part.prepare(ctx)
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                props: CardSectionProps,
            ) -> gfx_ui::errors::Result<()> {
                let part = &self.part.as_ref().unwrap().part;
                part.validate(ctx)?;
                part.bindings.clear();
                skin::install(ctx, &mut self.root, part, theme, props.border)
            }
        }
    };
}
section_part!(CardHeader, Header);
section_part!(CardFooter, Footer);
