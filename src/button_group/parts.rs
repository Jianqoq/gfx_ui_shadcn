//! Text and separator parts retain their own native surfaces and arbitrary caller content.
use super::{ButtonGroupItem, ButtonGroupMember, Orientation};
use crate::{
    bindings::Bindings,
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg, SvgDocument, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow},
    semantics::{SemanticOrientation, SemanticRole},
    text::TextWeight,
};
#[derive(Clone, Copy, Default)]
pub struct ButtonGroupTextProps<'a> {
    pub text: &'a str,
    pub icon: Option<&'a str>,
    pub custom: bool,
}
#[component(hierarchy:root {icon text content},initialize:initialize)]
pub struct ButtonGroupText {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Svg,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    group: Option<ButtonGroupItem>,
}
impl ButtonGroupText {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        theme: &Theme,
        props: ButtonGroupTextProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let document = props
            .icon
            .map(|icon| SvgDocument::parse(icon, theme.tokens.get_val().foreground))
            .transpose()?;
        self.bindings.clear();
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0))
            .pad_left(px(10.0))
            .pad_right(px(10.0))
            .border_widths(BorderWidths::all(1.0));
        let t = theme.tokens.clone();
        self.root.color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().muted)),
        );
        let t = theme.tokens.clone();
        self.root.border_color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().border)),
        );
        let t = theme.tokens.clone();
        let s = theme.style.clone();
        let base = self
            .bindings
            .cell([t.dependency(), s.dependency()], move || {
                BorderRadius::all(
                    t.get_val().radius * if s.get_val() == Style::Nova { 1.0 } else { 0.8 },
                )
            });
        if let Some(group) = &self.group {
            self.root
                .border_radius(&group.radius(&self.bindings, &base, false))
                .border_widths(&group.border_widths(&self.bindings, 1.0));
        } else {
            self.root.border_radius(&base);
        }
        let style = theme.style.clone();
        self.root.shadow(
            RectShadow::new(0.0, 1.0, 1.0),
            self.bindings.value([style.dependency()], move || {
                Brush::Solid(if style.get_val() == Style::Vega {
                    Color::rgba(0, 0, 0, 0.05)
                } else {
                    Color::TRANSPARENT
                })
            }),
        );
        self.text
            .text(props.text.to_owned())
            .visible(!props.text.is_empty())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .weight(TextWeight::MEDIUM);
        let t = theme.tokens.clone();
        self.text
            .color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(t.get_val().foreground)
            }));
        let t = theme.tokens.clone();
        let foreground = self
            .bindings
            .cell([t.dependency()], move || t.get_val().foreground);
        self.icon
            .visible(document.is_some())
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .current_color(&foreground);
        self.icon.set_enabled(false);
        if let Some(document) = document {
            self.icon.document(document);
        }
        self.content
            .visible(props.custom)
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0));
        Ok(())
    }
}
impl ButtonGroupMember for ButtonGroupText {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
}
#[derive(Clone, Copy, Debug)]
pub struct ButtonGroupSeparatorProps {
    pub orientation: Orientation,
}
impl Default for ButtonGroupSeparatorProps {
    fn default() -> Self {
        Self {
            orientation: Orientation::Vertical,
        }
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct ButtonGroupSeparator {
    #[child]
    pub root: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    group: Option<ButtonGroupItem>,
}
impl ButtonGroupSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    /// Default part orientation is vertical. Supply native width/height overrides after configure.
    pub fn configure(&mut self, theme: &Theme, props: ButtonGroupSeparatorProps) {
        self.bindings.clear();
        self.root
            .semantic_role(SemanticRole::Separator)
            .semantic_orientation(match props.orientation {
                Orientation::Horizontal => SemanticOrientation::Horizontal,
                Orientation::Vertical => SemanticOrientation::Vertical,
            })
            .flex_shrink(0.0)
            .align_self(Some(gfx_ui::lib::taffy::AlignSelf::STRETCH))
            .width(gfx_ui::lib::taffy::Dimension::auto())
            .height(gfx_ui::lib::taffy::Dimension::auto());
        // Official custom variants map data-horizontal/vertical to data-orientation.
        // Missing that stylesheet in the reference had incorrectly collapsed this part to zero.
        self.root.margin(px(0.0));
        match props.orientation {
            Orientation::Vertical => {
                self.root
                    .width(px(1.0))
                    .margin_top(px(1.0))
                    .margin_bottom(px(1.0));
            }
            Orientation::Horizontal => {
                self.root
                    .height(px(1.0))
                    .margin_left(px(1.0))
                    .margin_right(px(1.0));
            }
        }
        let t = theme.tokens.clone();
        self.root.color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().input)),
        );
        let base = self.bindings.cell([], || BorderRadius::all(0.0));
        if let Some(group) = &self.group {
            self.root
                .border_radius(&group.radius(&self.bindings, &base, false));
        } else {
            self.root.border_radius(&base);
        }
    }
}
impl ButtonGroupMember for ButtonGroupSeparator {
    fn set_button_group_item(&mut self, item: ButtonGroupItem) {
        self.group = Some(item);
    }
}
