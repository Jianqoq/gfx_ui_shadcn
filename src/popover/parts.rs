use crate::{
    bindings::Bindings,
    dialog::DialogContext,
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::{TextStyle, TextWeight},
};
#[component(hierarchy:root,initialize:initialize)]
pub struct PopoverHeader<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> PopoverHeader<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        let style = theme.style.clone();
        self.root
            .flex_direction(flex_column())
            .gap(&self.bindings.cell([style.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                    2.0
                } else {
                    4.0
                })
            }));
        ctx.provide_default_text_style(
            self.id(),
            TextStyle {
                family: Some(FONT_FAMILY),
                font_size: Some(14.0),
                line_height: Some(20.0.into()),
                ..Default::default()
            },
        )?;
        Ok(())
    }
}
macro_rules! text_part {
    ($name:ident,$title:literal) => {
        #[component(hierarchy:root,initialize:initialize)]
        pub struct $name<W: Widget + StyleExt + 'static = Text> {
            #[child]
            pub root: W,
            #[default(Bindings::default())]
            bindings: Bindings,
        }
        impl<W: Widget + StyleExt + 'static> $name<W> {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.bindings.attach(ctx, self.id())
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
            ) -> gfx_ui::errors::Result<()> {
                self.bindings.clear();
                let tokens = theme.tokens.clone();
                ctx.provide_default_text_style(
                    self.id(),
                    self.bindings
                        .value([tokens.dependency()], move || TextStyle {
                            family: Some(FONT_FAMILY),
                            font_size: Some(14.0),
                            line_height: Some(20.0.into()),
                            weight: Some(if $title {
                                TextWeight::MEDIUM
                            } else {
                                TextWeight::NORMAL
                            }),
                            color: Some(Brush::Solid(if $title {
                                tokens.get_val().popover_foreground
                            } else {
                                tokens.get_val().muted_foreground
                            })),
                            ..Default::default()
                        }),
                )?;
                if $title {
                    self.root
                        .semantic_role(SemanticRole::Heading)
                        .semantic_heading_level(std::num::NonZeroUsize::new(2).unwrap());
                }
                Ok(())
            }
            pub fn configure_in<P: Clone + 'static>(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                context: &DialogContext<P>,
            ) -> gfx_ui::errors::Result<()> {
                self.configure(ctx, theme)?;
                context.register_text(ctx, self.id(), $title, &self.bindings)?;
                Ok(())
            }
        }
    };
}
text_part!(PopoverTitle, true);
text_part!(PopoverDescription, false);
