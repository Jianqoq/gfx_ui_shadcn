//! Source separator text cuts out the positioned background rule without replacing its content.
use crate::{
    bindings::Bindings,
    separator::{Orientation, Separator},
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::TextWeight,
};
#[component(hierarchy:root {rule content {text custom}},initialize:initialize)]
pub struct FieldSeparator {
    #[child]
    pub root: Rect,
    #[child]
    pub rule: Separator,
    #[child]
    pub content: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub custom: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl FieldSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, text: &str, has_custom_content: bool) {
        self.bindings.clear();
        self.root
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .height(px(20.0))
            .margin_top(px(-8.0))
            .margin_bottom(px(-8.0));
        self.rule.configure(theme, Orientation::Horizontal);
        // The pinned Base 1.6 Separator emits data-orientation, not data-horizontal. Its official
        // positioned wrapper therefore stretches from top:50% to bottom:0 in the real browser.
        self.rule
            .root
            .position(absolute())
            .inset_left(px(0.0))
            .inset_right(px(0.0))
            .inset_top(pct(50.0))
            .inset_bottom(px(0.0))
            .height(gfx_ui::lib::taffy::Dimension::auto());
        self.content
            .visible(!text.is_empty() || has_custom_content)
            .width(gfx_ui::lib::taffy::Dimension::fit_content())
            .height(px(20.0))
            .margin_left(auto())
            .margin_right(auto())
            .pad_left(px(8.0))
            .pad_right(px(8.0))
            .flex_direction(flex_row())
            .align_items(align_center());
        let t = theme.tokens.clone();
        self.content
            .color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(t.get_val().background)
            }));
        self.text
            .text(text.to_owned())
            .visible(!text.is_empty())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .weight(TextWeight::NORMAL)
            .semantic_role(SemanticRole::Label)
            .accessible_name(text);
        let t = theme.tokens.clone();
        self.text
            .color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(t.get_val().muted_foreground)
            }));
        self.custom
            .visible(has_custom_content)
            .flex_direction(flex_row())
            .align_items(align_center());
    }
}
