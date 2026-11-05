//! Small source parts retain their own native surfaces and caller-owned composition.
use super::ComboboxContext;
use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::TextAlign,
};
#[component(hierarchy:root)]
pub struct ComboboxGroup {
    #[child]
    pub root: DynChildren,
}
impl ComboboxGroup {
    pub fn configure(
        &mut self,
        _: &mut BuildContext,
        _: &Theme,
        accessible_name: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .width(pct(100.))
            .flex_direction(flex_column())
            .semantic_role(SemanticRole::Group)
            .accessible_name(accessible_name.to_owned());
        Ok(())
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct ComboboxLabel {
    #[child]
    pub root: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl ComboboxLabel {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        _: &mut BuildContext,
        theme: &Theme,
        label: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        self.root
            .text(label.to_owned())
            .pad_left(px(8.))
            .pad_right(px(8.))
            .pad_top(px(6.))
            .pad_bottom(px(6.))
            .font_size(12.)
            .line_height(16.);
        let t = theme.tokens.clone();
        self.root
            .color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(t.get_val().muted_foreground)
            }));
        Ok(())
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct ComboboxSeparator {
    #[child]
    pub root: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl ComboboxSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, _: &mut BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        self.root
            .height(px(1.))
            .flex_shrink(0.)
            .margin_left(px(-4.))
            .margin_right(px(-4.))
            .margin_top(px(4.))
            .margin_bottom(px(4.))
            .semantic_role(SemanticRole::Separator);
        let t = theme.tokens.clone();
        self.root.color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().border)),
        );
        Ok(())
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct ComboboxEmpty {
    #[child]
    pub root: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl ComboboxEmpty {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure<T: Clone + PartialEq + 'static>(
        &mut self,
        _: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
        label: &str,
    ) -> gfx_ui::errors::Result<()> {
        let m = context.model()?;
        self.bindings.clear();
        self.root
            .text(label.to_owned())
            .width(pct(100.))
            .pad_top(px(8.))
            .pad_bottom(px(8.))
            .font_size(14.)
            .line_height(20.)
            .align(TextAlign::Center);
        let empty = m.0.view.empty.clone();
        self.root
            .display(&self.bindings.cell([empty.dependency()], move || {
                if empty.get_val() {
                    flex()
                } else {
                    gfx_ui::lib::taffy::Display::None
                }
            }));
        let t = theme.tokens.clone();
        self.root
            .color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(t.get_val().muted_foreground)
            }));
        Ok(())
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct ComboboxValue {
    #[child]
    pub root: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl ComboboxValue {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure<T: Clone + PartialEq + 'static>(
        &mut self,
        _: &mut BuildContext,
        context: &ComboboxContext<T>,
        placeholder: &str,
    ) -> gfx_ui::errors::Result<()> {
        let m = context.model()?;
        self.bindings.clear();
        let text = m.0.view.text.clone();
        let fallback = placeholder.to_owned();
        self.root
            .text(self.bindings.value([text.dependency()], move || {
                let text = text.get_ref().clone();
                if text.is_empty() {
                    fallback.clone()
                } else {
                    text
                }
            }));
        Ok(())
    }
}
