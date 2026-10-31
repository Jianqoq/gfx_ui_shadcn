//! Card anatomy from the Base registry, with independent header/action/content/footer slots.
use crate::{
    bindings::Bindings,
    style::Style,
    theme::{FONT_FAMILY, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynSlot, Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    text::TextWeight,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardSize {
    #[default]
    Default,
    Sm,
}
#[derive(Clone, Copy, Default)]
pub struct CardProps<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub size: CardSize,
    pub spacing: Option<f32>,
    pub footer: bool,
    pub action: bool,
}

#[component(hierarchy:root {title},initialize:initialize)]
pub struct CardTitle {
    #[child]
    pub root: Rect,
    #[child]
    pub title: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl CardTitle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, text: &str, small: bool) {
        self.bindings.clear();
        self.root.min_width(px(0.0));
        let tokens = theme.tokens.clone();
        self.title
            .text(text.to_owned())
            .family(FONT_FAMILY)
            .font_size(if small { 14.0 } else { 16.0 })
            .weight(TextWeight::MEDIUM)
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().card_foreground)
            }));
        let style = theme.style.clone();
        self.title
            .line_height(&self.bindings.cell([style.dependency()], move || {
                if small {
                    20.0
                } else if style.get_val() == Style::Nova {
                    22.0
                } else {
                    24.0
                }
            }));
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct CardDescription {
    #[child]
    pub root: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl CardDescription {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, text: &str) {
        self.bindings.clear();
        let t = theme.tokens.clone();
        self.root
            .text(text.to_owned())
            .font_size(14.0)
            .line_height(20.0)
            .family(FONT_FAMILY)
            .color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(t.get_val().muted_foreground)
            }));
    }
}
#[component(hierarchy:root {content})]
pub struct CardAction {
    #[child]
    pub root: Rect,
    #[child]
    pub content: DynSlot,
}
#[component(hierarchy:root {copy {title description} action})]
pub struct CardHeader {
    #[child]
    pub root: Rect,
    #[child]
    copy: Rect,
    #[child]
    pub title: CardTitle,
    #[child]
    pub description: CardDescription,
    #[child]
    pub action: CardAction,
}
#[component(hierarchy:root {body})]
pub struct CardContent {
    #[child]
    pub root: Rect,
    #[child]
    pub body: DynChildren,
}
#[component(hierarchy:root {body rule})]
pub struct CardFooter {
    #[child]
    pub root: Rect,
    #[child]
    pub body: DynChildren,
    #[child]
    rule: Rect,
}
#[component(hierarchy:root {surface {header content footer} ring},initialize:initialize)]
pub struct Card {
    #[child]
    pub root: Rect,
    #[child]
    #[clip]
    pub surface: Rect,
    #[child]
    #[overlay]
    ring: Rect,
    #[child]
    pub header: CardHeader,
    #[child]
    pub content: CardContent,
    #[child]
    pub footer: CardFooter,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl Card {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme, props: CardProps<'_>) -> gfx_ui::errors::Result<()> {
        if props.spacing.is_some_and(|s| !s.is_finite() || s < 0.0) {
            return Err(anyhow::anyhow!("Card spacing must be finite and nonnegative").into());
        }
        self.bindings.clear();
        let style = theme.style.clone();
        let small = props.size == CardSize::Sm;
        let override_spacing = props.spacing;
        let spacing = self.bindings.cell([style.dependency()], move || {
            override_spacing.unwrap_or_else(|| style.get_val().card_spacing(small))
        });
        let length = || {
            let s = spacing.clone();
            self.bindings.cell([s.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(s.get_val())
            })
        };
        let t = theme.tokens.clone();
        self.surface.color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().card)),
        );
        let t = theme.tokens.clone();
        self.ring
            .position(absolute())
            .inset_left(px(-1.0))
            .inset_right(px(-1.0))
            .inset_top(px(-1.0))
            .inset_bottom(px(-1.0))
            .color(Color::TRANSPARENT)
            .border_color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(alpha(t.get_val().foreground, 0.1))
            }))
            .border_widths(BorderWidths::all(1.0));
        let t = theme.tokens.clone();
        let radius = self.bindings.cell([t.dependency()], move || {
            BorderRadius::all(t.get_val().radius * 1.4)
        });
        self.root
            .border_radius(&radius)
            .border_widths(BorderWidths::all(0.0))
            .flex_direction(flex_column());
        self.surface.border_radius(&radius).width(pct(100.0));
        let t = theme.tokens.clone();
        self.ring
            .border_radius(&self.bindings.cell([t.dependency()], move || {
                BorderRadius::all(t.get_val().radius * 1.4 + 1.0)
            }));
        // A CSS ring paints outside; it must not add a border to the content layout.
        self.surface
            .flex_direction(flex_column())
            .gap(&length())
            .pad_top(&length())
            .pad_bottom(&{
                let s = spacing.clone();
                let style = theme.style.clone();
                let footer = props.footer;
                self.bindings
                    .cell([s.dependency(), style.dependency()], move || {
                        gfx_ui::lib::taffy::LengthPercentage::length(
                            if footer && style.get_val() == Style::Nova {
                                0.0
                            } else {
                                s.get_val()
                            },
                        )
                    })
            });
        self.header
            .root
            .flex_direction(flex_row())
            .align_items(align_start())
            .gap(px(4.0))
            .pad_left(&length())
            .pad_right(&length());
        self.header
            .copy
            .flex_direction(flex_column())
            .gap(px(4.0))
            .flex_grow(1.0)
            .min_width(px(0.0));
        self.header.title.configure(theme, props.title, small);
        self.header.description.configure(theme, props.description);
        self.header
            .description
            .visible(!props.description.is_empty());
        self.header.action.visible(props.action).flex_shrink(0.0);
        self.header
            .root
            .visible(!props.title.is_empty() || !props.description.is_empty() || props.action);
        self.content.root.pad_left(&length()).pad_right(&length());
        self.content.body.flex_direction(flex_column());
        self.footer
            .root
            .visible(props.footer)
            .flex_direction(flex_row())
            .align_items(align_center());
        self.footer
            .body
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0))
            .width(pct(100.0));
        self.footer
            .root
            .pad_left(&length())
            .pad_right(&length())
            .pad_top(&{
                let s = spacing.clone();
                let style = theme.style.clone();
                self.bindings
                    .cell([s.dependency(), style.dependency()], move || {
                        gfx_ui::lib::taffy::LengthPercentage::length(
                            if style.get_val() == Style::Nova {
                                s.get_val()
                            } else {
                                0.0
                            },
                        )
                    })
            })
            .pad_bottom(&{
                let s = spacing.clone();
                let style = theme.style.clone();
                self.bindings
                    .cell([s.dependency(), style.dependency()], move || {
                        gfx_ui::lib::taffy::LengthPercentage::length(
                            if style.get_val() == Style::Nova {
                                s.get_val()
                            } else {
                                0.0
                            },
                        )
                    })
            });
        let style = theme.style.clone();
        self.footer
            .root
            .border_top(&self.bindings.cell([style.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                    1.0
                } else {
                    0.0
                })
            }));
        let t = theme.tokens.clone();
        self.footer
            .root
            .border_radius(&self.bindings.cell([t.dependency()], move || BorderRadius {
                top_left: 0.0,
                top_right: 0.0,
                bottom_left: t.get_val().radius * 1.4,
                bottom_right: t.get_val().radius * 1.4,
            }));
        let style = theme.style.clone();
        let t = theme.tokens.clone();
        self.footer.root.color(self.bindings.value(
            [style.dependency(), t.dependency()],
            move || {
                Brush::Solid(if style.get_val() == Style::Nova {
                    alpha(t.get_val().muted, 0.5)
                } else {
                    Color::TRANSPARENT
                })
            },
        ));
        let style = theme.style.clone();
        self.footer
            .rule
            .position(absolute())
            .inset_top(px(-1.0))
            .inset_left(px(0.0))
            .width(pct(100.0))
            .height(px(1.0))
            .visible(
                &self
                    .bindings
                    .cell([style.dependency()], move || style.get_val() == Style::Nova),
            );
        let t = theme.tokens.clone();
        self.footer.rule.color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().border)),
        );
        Ok(())
    }
}
