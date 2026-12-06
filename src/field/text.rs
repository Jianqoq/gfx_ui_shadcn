//! Standalone textual Field parts; custom content remains caller-owned.
use super::{FieldContext, FieldTextProps};
use crate::{
    bindings::Bindings,
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    lib::taffy::LengthPercentageAuto,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::TextWeight,
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LegendVariant {
    #[default]
    Legend,
    Label,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DescriptionPosition {
    #[default]
    Normal,
    BeforeFinalSibling,
    AfterLegend,
}
#[component(hierarchy:root {text content},initialize:initialize)]
pub struct FieldLegend {
    #[child]
    pub root: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl FieldLegend {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure<'a>(
        &mut self,
        theme: &Theme,
        props: impl Into<FieldTextProps<'a>>,
        variant: LegendVariant,
    ) {
        let props = props.into();
        let text = props.text;
        self.content.visible(props.custom);
        self.bindings.clear();
        let style = theme.style.clone();
        self.root
            .color(Color::TRANSPARENT)
            .visible(!text.is_empty() || props.custom)
            .default_width(gfx_ui::lib::taffy::Dimension::fit_content())
            .flex_direction(flex_row())
            .semantic_role(SemanticRole::Label)
            .accessible_name(text)
            .margin_bottom(&self.bindings.cell([style.dependency()], move || {
                LengthPercentageAuto::length(if style.get_val() == Style::Nova {
                    6.0
                } else {
                    12.0
                })
            }));
        self.text
            .text(text.to_owned())
            .visible(!text.is_empty())
            .family(FONT_FAMILY)
            .font_size(if variant == LegendVariant::Legend {
                16.0
            } else {
                14.0
            })
            .line_height(if variant == LegendVariant::Legend {
                24.0
            } else {
                20.0
            })
            .weight(TextWeight::MEDIUM);
        let t = theme.tokens.clone();
        self.text
            .color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(t.get_val().foreground)
            }));
        self.content
            .flex_direction(flex_row())
            .align_items(align_center());
    }
}
#[component(hierarchy:root {text content},initialize:initialize)]
pub struct FieldTitle {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl FieldTitle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure<'a>(
        &mut self,
        theme: &Theme,
        props: impl Into<FieldTextProps<'a>>,
        field: &FieldContext,
    ) {
        let props = props.into();
        let text = props.text;
        self.content.visible(props.custom);
        self.bindings.clear();
        self.root
            .color(Color::TRANSPARENT)
            .default_width(gfx_ui::lib::taffy::Dimension::fit_content())
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0))
            .semantic_role(SemanticRole::Label)
            .accessible_name(text);
        let disabled = field.disabled.clone();
        self.root
            .opacity(&self.bindings.cell([disabled.dependency()], move || {
                if disabled.get_val() { 0.5 } else { 1.0 }
            }));
        self.text
            .text(text.to_owned())
            .visible(!text.is_empty())
            .family(FONT_FAMILY)
            .font_size(14.0)
            // Official installation merges the later text-sm utility over leading-snug.
            // FieldTitle is 20px; FieldLabel keeps its separate 19.25px recipe.
            .line_height(20.0)
            .weight(TextWeight::MEDIUM);
        let t = theme.tokens.clone();
        let invalid = field.invalid.clone();
        self.text.color(
            self.bindings
                .value([t.dependency(), invalid.dependency()], move || {
                    Brush::Solid(if invalid.get_val() {
                        t.get_val().destructive
                    } else {
                        t.get_val().foreground
                    })
                }),
        );
        self.content
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0));
    }
}
#[component(hierarchy:root {text content},initialize:initialize)]
pub struct FieldDescription {
    #[default(None)]
    labelable: Option<super::labelable::Member>,
    #[child]
    pub root: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl FieldDescription {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.labelable = Some(super::labelable::Member::attach(
            ctx,
            self.root.as_ref(),
            super::labelable::Role::Message,
            false,
        )?);
        self.bindings.attach(ctx, self.id())
    }

    /// Render Base Field.Description and publish it to the nearest Field scope.
    pub fn configure_base<'a>(
        &mut self,
        theme: &Theme,
        props: impl Into<FieldTextProps<'a>>,
        position: DescriptionPosition,
    ) {
        self.configure(theme, props, position);
        self.labelable.as_ref().unwrap().set_active(true);
    }
    pub fn configure<'a>(
        &mut self,
        theme: &Theme,
        props: impl Into<FieldTextProps<'a>>,
        position: DescriptionPosition,
    ) {
        let props = props.into();
        self.labelable.as_ref().unwrap().set_active(false);
        let text = props.text;
        self.content.visible(props.custom);
        self.bindings.clear();
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_column())
            .semantic_role(SemanticRole::Label)
            .accessible_name(text)
            .margin_top(px(match position {
                DescriptionPosition::Normal => 0.0,
                DescriptionPosition::BeforeFinalSibling => -4.0,
                DescriptionPosition::AfterLegend => -6.0,
            }));
        self.text
            .text(text.to_owned())
            .visible(!text.is_empty())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(21.0)
            .weight(TextWeight::NORMAL)
            .default_width(pct(100.0))
            .min_width(px(0.0));
        let t = theme.tokens.clone();
        self.text
            .color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(t.get_val().muted_foreground)
            }));
        self.content
            .flex_direction(flex_row())
            .flex_wrap(gfx_ui::lib::taffy::FlexWrap::Wrap);
    }
}
