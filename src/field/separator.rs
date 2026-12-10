//! Source separator text cuts out the positioned background rule without replacing its content.
use super::typography::{SMALL_LEADING, Typography};
use crate::{
    bindings::Bindings,
    data,
    separator::{Orientation, Separator},
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::TextStyle,
    var::{State, StateCell},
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
    #[default(Typography::default())]
    content_typography: Typography,
    #[default(StateCell::default())]
    has_content: StateCell<bool>,
    #[default(State::new(separator_attributes(false)))]
    source_attributes: State<data::Attributes>,
    #[default(None)]
    _source: Option<(data::Provider, data::Provider, data::Presence)>,
}

fn separator_attributes(has_content: bool) -> data::Attributes {
    data::Attributes::default()
        .with("slot", "field-separator")
        .with("content", if has_content { "true" } else { "false" })
}

impl FieldSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = data::Provider::new(ctx, self.root.as_ref())?;
        root.bind(ctx, &self.source_attributes)?;
        let content = self.content.as_ref();
        self._source = Some((
            root,
            data::Provider::slot(ctx, content, "field-separator-content")?,
            data::Presence::new(ctx, content, &self.has_content)?,
        ));
        self.content.visible(&self.has_content);
        ctx.provide_default_text_style(
            self.id(),
            TextStyle {
                font_size: Some(14.0),
                line_height: Some(SMALL_LEADING),
                ..Default::default()
            },
        )?;
        self.content_typography.attach(ctx, self.content.id())?;
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, text: &str, has_custom_content: bool) {
        self.bindings.clear();
        let has_content = !text.is_empty() || has_custom_content;
        self.source_attributes
            .set_if_changed(separator_attributes(has_content));
        self.has_content.set_if_changed(has_content);
        self.root
            .color(Color::TRANSPARENT)
            .default_width(pct(100.0))
            .height(px(20.0))
            .margin_top(px(-8.0))
            .margin_bottom(px(-8.0));
        self.rule.configure(theme, Orientation::Horizontal);
        // Keep Separator's 1px rule. The old auto-height compensation came from a reference
        // that omitted the official data-horizontal variant stylesheet.
        self.rule
            .root
            .position(absolute())
            .inset_left(px(0.0))
            .inset_right(px(0.0))
            .inset_top(pct(50.0))
            .inset_bottom(px(0.0));
        self.content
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
            .semantic_role(SemanticRole::Label)
            .accessible_name(text);
        let tokens = theme.tokens.clone();
        self.content_typography
            .bind(&self.bindings, [tokens.dependency()], move || TextStyle {
                color: Some(Brush::Solid(tokens.get_val().muted_foreground)),
                ..Default::default()
            });
        self.custom
            .visible(has_custom_content)
            .flex_direction(flex_row())
            .align_items(align_center());
    }
}
