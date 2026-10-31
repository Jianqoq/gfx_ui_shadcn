//! Static keyboard hints with the official group anatomy and tooltip-context colors.
use crate::{
    bindings::Bindings,
    theme::{FONT_FAMILY, Mode, Theme, Tokens, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg, SvgDocument, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    text::{TextWeight, TextWrap},
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KbdContext {
    #[default]
    Default,
    Tooltip,
}
impl KbdContext {
    fn colors(self, t: Tokens) -> (Color, Color) {
        match self {
            Self::Default => (t.muted, t.muted_foreground),
            Self::Tooltip => (
                alpha(t.background, if t.mode == Mode::Dark { 0.1 } else { 0.2 }),
                t.background,
            ),
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct KbdProps<'a> {
    pub label: &'a str,
    pub icon: Option<&'a str>,
    pub context: KbdContext,
    /// Show the arbitrary content slot alongside optional label/icon parts.
    pub content: bool,
}
#[component(hierarchy:root {icon label content},initialize:initialize)]
pub struct Kbd {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[child]
    pub label: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl Kbd {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, props: KbdProps<'_>) -> gfx_ui::errors::Result<()> {
        // Parse before retirement: a bad icon must not replace the existing text or theme binding.
        let document = props
            .icon
            .map(|s| SvgDocument::parse(s, props.context.colors(theme.tokens.get_val()).1))
            .transpose()?;
        self.bindings.clear();
        self.root
            .height(px(20.0))
            .min_width(px(20.0))
            // Fit-content controls width without overriding vertical alignment in a row.
            .width(gfx_ui::lib::taffy::Dimension::fit_content())
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .gap(px(4.0))
            .pad_left(px(4.0))
            .pad_right(px(4.0));
        let t = theme.tokens.clone();
        self.root
            .border_radius(&self.bindings.cell([t.dependency()], move || {
                BorderRadius::all(t.get_val().radius * 0.6)
            }));
        let t = theme.tokens.clone();
        let context = props.context;
        self.root
            .color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(context.colors(t.get_val()).0)
            }));
        let t = theme.tokens.clone();
        let color = self
            .bindings
            .cell([t.dependency()], move || context.colors(t.get_val()).1);
        let c = color.clone();
        self.label
            .text(props.label.to_owned())
            .family(FONT_FAMILY)
            .font_size(12.0)
            .line_height(16.0)
            .weight(TextWeight::MEDIUM)
            .visible(!props.label.is_empty())
            .semantic_role(SemanticRole::Label)
            .accessible_name(props.label)
            .color(
                self.bindings
                    .value([c.dependency()], move || Brush::Solid(c.get_val())),
            );
        self.label.wrap(TextWrap::None);
        self.icon
            .visible(document.is_some())
            .width(px(12.0))
            .height(px(12.0))
            .flex_shrink(0.0)
            .current_color(&color);
        if let Some(document) = document {
            self.icon.document(document);
        }
        self.content
            .visible(props.content)
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(4.0));
        Ok(())
    }
}
#[component(hierarchy:root)]
pub struct KbdGroup {
    #[child]
    pub root: DynChildren,
}
impl KbdGroup {
    pub fn configure(&mut self) {
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(4.0));
    }
}
