use super::{AccordionContentProps, model::Model};
use crate::{bindings::Bindings, style::Style, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, DynSlot, Rect},
    layout::StyleExt,
    lib::taffy::{Display, LengthPercentage},
    macros::component,
    prelude::*,
};

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub(super) struct ContentView {
    #[child]
    pub root: DynSlot,
    #[default(None)]
    pub model: Option<Model>,
}
impl ContentView {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .clip_children(true)
            .display(Display::Block)
            .width(pct(100.0));
        let model = Model::new(ctx, &mut self.root)?;
        self.model = Some(model);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.model().prepare(ctx)?;
        Ok(())
    }
    pub fn model(&self) -> &Model {
        self.model.as_ref().expect("initialized Content")
    }
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        item: &super::super::AccordionItemContext,
        props: AccordionContentProps<'_>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + gfx_ui::build::WidgetTraceNode + 'static,
        F: Fn(&mut Box<C>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
    {
        self.model()
            .configure::<C, F>(ctx, theme, item, props, factory)?;
        Ok(())
    }
}

#[component(hierarchy:root {content},initialize:initialize)]
pub(super) struct ContentBody<C: Widget + StyleExt + 'static> {
    #[child]
    pub root: Rect,
    #[child]
    pub content: C,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<C: Widget + StyleExt + 'static> ContentBody<C> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.root
            .display(Display::Block)
            .color(gfx_ui::Color::TRANSPARENT)
            .width(pct(100.0))
            .min_width(px(0.0))
            .flex_shrink(0.0);
        if std::any::TypeId::of::<C>() == std::any::TypeId::of::<DynChildren>()
            || std::any::TypeId::of::<C>() == std::any::TypeId::of::<DynSlot>()
        {
            self.content.display(Display::Block);
        }
        Ok(())
    }
    pub fn configure(&mut self, theme: &Theme) {
        let style = theme.style.clone();
        self.root
            .pad_bottom(&self.bindings.cell([style.dependency()], move || {
                LengthPercentage::length(if style.get_val() == Style::Nova {
                    10.0
                } else {
                    16.0
                })
            }));
    }
}
