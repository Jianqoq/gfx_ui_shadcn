use crate::{
    bindings::Bindings,
    data::Provider,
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
    text::TextWeight,
};
#[component(hierarchy:root,initialize:initialize)]
pub struct SheetTitle {
    #[child]
    pub root: Text,
    #[default(None)]
    slot: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl SheetTitle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.slot = Some(Provider::slot(ctx, self.root.as_ref(), "sheet-title")?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure_in<P: Clone + 'static>(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        text: &str,
        context: &DialogContext<P>,
    ) -> anyhow::Result<()> {
        context.validate_window(ctx)?;
        self.configure(theme, text);
        context.register_text(ctx, self.id(), true, &self.bindings)
    }
    pub fn configure(&mut self, theme: &Theme, text: &str) {
        self.bindings.clear();
        let style = theme.style.clone();
        let size = self.bindings.cell([style.dependency()], move || {
            if style.get_val() == Style::Nova {
                16.0
            } else {
                14.0
            }
        });
        let style = theme.style.clone();
        let line = self.bindings.cell([style.dependency()], move || {
            if style.get_val() == Style::Nova {
                24.0
            } else {
                20.0
            }
        });
        let tokens = theme.tokens.clone();
        self.root
            .semantic_role(SemanticRole::Heading)
            .semantic_heading_level(std::num::NonZeroUsize::new(2).unwrap())
            .accessible_name(text.to_owned())
            .text(text.to_owned())
            .family(FONT_FAMILY)
            .font_size(&size)
            .line_height(&line)
            .weight(TextWeight::MEDIUM)
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().foreground)
            }));
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct SheetHeader<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    slot: Option<Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> SheetHeader<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.slot = Some(Provider::slot(ctx, self.root.as_ref(), "sheet-header")?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme) {
        self.bindings.clear();
        let style = theme.style.clone();
        self.root
            .flex_direction(flex_column())
            .pad(px(16.0))
            .gap(&self.bindings.cell([style.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                    2.0
                } else {
                    6.0
                })
            }));
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct SheetFooter<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    slot: Option<Provider>,
}
impl<W: Widget + StyleExt + 'static> SheetFooter<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.slot = Some(Provider::slot(ctx, self.root.as_ref(), "sheet-footer")?);
        Ok(())
    }
    pub fn configure(&mut self) {
        self.root
            .flex_direction(flex_column())
            .margin_top(auto())
            .pad(px(16.0))
            .gap(px(8.0));
    }
}
