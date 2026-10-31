pub use crate::style::Variant as BadgeVariant;
use crate::{
    bindings::Bindings,
    theme::{FONT_FAMILY, Mode, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    text::TextWeight,
};
#[derive(Clone, Copy, Default)]
pub struct BadgeProps<'a> {
    pub label: &'a str,
    pub variant: BadgeVariant,
    pub icon: Option<&'a str>,
}
#[component(hierarchy:root {icon label},initialize:initialize)]
pub struct Badge {
    #[child]
    pub root: Rect,
    #[child]
    pub label: Text,
    #[child]
    pub icon: Svg,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl Badge {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        theme: &Theme,
        props: BadgeProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        self.root
            .height(px(20.0))
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .gap(px(4.0))
            .pad_left(px(8.0))
            .pad_right(px(8.0))
            .border_radius(BorderRadius::all(26.0))
            .border_widths(BorderWidths::all(1.0));
        let t = theme.tokens.clone();
        let v = props.variant;
        self.root
            .color(self.bindings.value([t.dependency()], move || {
                let t = t.get_val();
                Brush::Solid(match v {
                    BadgeVariant::Default => t.primary,
                    BadgeVariant::Secondary => t.secondary,
                    BadgeVariant::Destructive => {
                        alpha(t.destructive, if t.mode == Mode::Dark { 0.2 } else { 0.1 })
                    }
                    _ => Color::TRANSPARENT,
                })
            }));
        let t = theme.tokens.clone();
        self.root
            .border_color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(if v == BadgeVariant::Outline {
                    t.get_val().border
                } else {
                    Color::TRANSPARENT
                })
            }));
        let t = theme.tokens.clone();
        let color = self.bindings.cell([t.dependency()], move || {
            let t = t.get_val();
            match v {
                BadgeVariant::Default => t.primary_foreground,
                BadgeVariant::Secondary => t.secondary_foreground,
                BadgeVariant::Destructive => t.destructive,
                BadgeVariant::Link => t.primary,
                _ => t.foreground,
            }
        });
        let c = color.clone();
        self.label
            .text(props.label.to_owned())
            .family(FONT_FAMILY)
            .font_size(12.0)
            .line_height(16.0)
            .weight(TextWeight::MEDIUM)
            .color(
                self.bindings
                    .value([c.dependency()], move || Brush::Solid(c.get_val())),
            );
        self.icon
            .visible(props.icon.is_some())
            .width(px(12.0))
            .height(px(12.0))
            .current_color(&color);
        if let Some(svg) = props.icon {
            self.icon.data(svg)?;
        }
        Ok(())
    }
}
