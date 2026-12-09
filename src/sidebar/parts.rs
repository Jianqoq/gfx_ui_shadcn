use super::{
    panel::small_shadow,
    structure::{Kind, Part},
};
use crate::{
    input::{Input, InputEvents, InputProps, InputState},
    motion,
    scroll_area::{ScrollArea, ScrollAreaProps},
    separator::{Orientation, Separator},
    skeleton::Skeleton,
    style::Style,
    theme::{FONT_FAMILY, Theme, alpha},
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{LengthPercentage, LengthPercentageAuto},
    },
    macros::component,
    motion::Ease,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    text::{TextStyle, TextWeight},
};
use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
};

#[derive(Clone, Copy)]
enum Layout {
    End,
    Group,
    GroupContent,
    Menu,
    Item,
}
fn layout(
    root: &mut impl StyleExt,
    ctx: &mut BuildContext,
    theme: &Theme,
    part: &Part,
    recipe: Layout,
) -> gfx_ui::errors::Result<()> {
    let b = part.bindings();
    b.clear();
    match recipe {
        Layout::End => {
            root.flex_direction(flex_column()).gap(px(8.0)).pad(px(8.0));
        }
        Layout::Group => {
            root.width(pct(100.0))
                .min_width(px(0.0))
                .flex_direction(flex_column())
                .pad(px(8.0));
        }
        Layout::GroupContent => {
            root.width(pct(100.0));
            ctx.provide_default_text_style(
                root.id(),
                TextStyle {
                    font_size: Some(14.0),
                    line_height: Some(20.0.into()),
                    ..Default::default()
                },
            )?;
        }
        Layout::Menu => {
            let style = theme.style.clone();
            root.width(pct(100.0))
                .min_width(px(0.0))
                .flex_direction(flex_column())
                .semantic_role(SemanticRole::List)
                .gap(&b.cell([style.dependency()], move || {
                    LengthPercentage::length(if style.get_val() == Style::Vega {
                        4.0
                    } else {
                        0.0
                    })
                }));
        }
        Layout::Item => {
            root.semantic_role(SemanticRole::ListItem)
                .min_width(px(0.0))
                .flex_direction(flex_column());
        }
    }
    Ok(())
}
macro_rules! plain {
    ($name:ident, $slot:literal, $kind:ident, $layout:ident) => {
        #[component(hierarchy:root,initialize:initialize,prepare:prepare)]
        pub struct $name<W: Widget + StyleExt + 'static = DynChildren> {
            #[child]
            pub root: W,
            #[default(None)]
            part: Option<Part>,
        }
        impl<W: Widget + StyleExt + 'static> $name<W> {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part = Some(Part::new(ctx, self.root.as_ref(), Kind::$kind, $slot)?);
                Ok(())
            }
            fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.part.as_ref().unwrap().prepare(ctx)
            }
            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
            ) -> gfx_ui::errors::Result<()> {
                layout(
                    &mut *self.root,
                    ctx,
                    theme,
                    self.part.as_ref().unwrap(),
                    Layout::$layout,
                )
            }
        }
    };
}
plain!(SidebarHeader, "sidebar-header", Part, End);
plain!(SidebarFooter, "sidebar-footer", Part, End);
plain!(SidebarGroup, "sidebar-group", Part, Group);
plain!(
    SidebarGroupContent,
    "sidebar-group-content",
    Part,
    GroupContent
);
plain!(SidebarMenu, "sidebar-menu", Part, Menu);
plain!(SidebarMenuItem, "sidebar-menu-item", MenuItem, Item);
plain!(SidebarMenuSubItem, "sidebar-menu-sub-item", Part, Item);

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct SidebarContent<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: ScrollArea<W>,
    #[default(None)]
    part: Option<Part>,
}
impl<W: Widget + StyleExt + 'static> SidebarContent<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(
            ctx,
            self.root.inner.root.as_ref(),
            Kind::Part,
            "sidebar-content",
        )?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        let b = part.bindings();
        b.clear();
        self.root
            .configure_viewport(ctx, theme, ScrollAreaProps::default(), false)?;
        let f = part.facts();
        let scroll = b.cell([f.dependency()], move || !f.get_val().icon());
        self.root.set_bare_viewport(scroll.as_state());
        self.root
            .min_height(px(0.0))
            .flex_basis(px(0.0))
            .flex_grow(1.0)
            .flex_shrink(1.0);
        let s = theme.style.clone();
        self.root
            .inner
            .content
            .flex_direction(flex_column())
            .width(pct(100.0))
            .min_width(px(0.0))
            .gap(&b.cell([s.dependency()], move || {
                LengthPercentage::length(if s.get_val() == Style::Vega { 8.0 } else { 0.0 })
            }));
        Ok(())
    }
}

#[component(hierarchy:root {content},initialize:initialize,prepare:prepare)]
pub struct SidebarInset<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    pub content: W,
    #[default(None)]
    part: Option<Part>,
}
impl<W: Widget + StyleExt + 'static> SidebarInset<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(
            ctx,
            self.root.as_ref(),
            Kind::Inset,
            "sidebar-inset",
        )?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(&mut self, theme: &Theme) {
        let part = self.part.as_ref().unwrap();
        let b = part.bindings();
        b.clear();
        let facts = part.facts();
        let f = facts.clone();
        let margin = b.cell([f.dependency()], move || {
            LengthPercentageAuto::length(if f.get_val().inset { 8.0 } else { 0.0 })
        });
        let f = facts.clone();
        let tokens = theme.tokens.clone();
        let t = tokens.clone();
        self.root
            .flex_grow(1.0)
            .flex_shrink(1.0)
            .min_width(px(0.0))
            .width(pct(100.0))
            .flex_direction(flex_column())
            .margin_top(&margin)
            .margin_right(&margin)
            .margin_bottom(&margin)
            .margin_left(&b.cell([f.dependency()], move || {
                let f = f.get_val();
                LengthPercentageAuto::length(if f.inset && f.inset_collapsed {
                    8.0
                } else {
                    0.0
                })
            }))
            .color(b.value([t.dependency()], move || {
                Brush::Solid(t.get_val().background)
            }));
        let f = facts.clone();
        self.root
            .border_radius(&b.cell([f.dependency(), tokens.dependency()], move || {
                BorderRadius::all(if f.get_val().inset {
                    tokens.get_val().radius * 1.4
                } else {
                    0.0
                })
            }))
            .shadows(b.value([facts.dependency()], move || {
                if facts.get_val().inset {
                    small_shadow()
                } else {
                    Vec::new()
                }
            }));
        self.content
            .width(pct(100.0))
            .min_width(px(0.0))
            .flex_grow(1.0)
            .flex_direction(flex_column());
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct SidebarInput {
    #[child]
    pub root: Input,
    #[default(None)]
    part: Option<Part>,
}
impl SidebarInput {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(
            ctx,
            self.root.root.root.as_ref(),
            Kind::Part,
            "sidebar-input",
        )?);
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &InputState,
        props: InputProps<'_>,
        events: InputEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.root.root.sidebar_input = true;
        self.root.configure(ctx, theme, state, props, events)?;
        self.root.width(pct(100.0)).height(px(32.0));
        self.root.root.surface.shadows(Vec::new());
        Ok(())
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct SidebarSeparator {
    #[child]
    pub root: Separator,
    #[default(None)]
    part: Option<Part>,
}
impl SidebarSeparator {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(
            ctx,
            self.root.root.as_ref(),
            Kind::Part,
            "sidebar-separator",
        )?);
        Ok(())
    }
    pub fn configure(&mut self, theme: &Theme) {
        self.root.configure(theme, Orientation::Horizontal);
        let b = self.part.as_ref().unwrap().bindings();
        b.clear();
        let tokens = theme.tokens.clone();
        self.root
            .root
            .width(pct(100.0))
            .margin_left(px(8.0))
            .margin_right(px(8.0))
            .color(b.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().sidebar_border)
            }));
    }
}

#[component(hierarchy:root {content},initialize:initialize,prepare:prepare)]
pub struct SidebarGroupLabel<W: Widget + StyleExt + 'static = Text> {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub content: W,
    #[default(None)]
    part: Option<Part>,
}
impl<W: Widget + StyleExt + 'static> SidebarGroupLabel<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(
            ctx,
            self.root.as_ref(),
            Kind::Part,
            "sidebar-group-label",
        )?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure_content(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        let part = self.part.as_ref().unwrap();
        let b = part.bindings();
        b.clear();
        let f = part.facts();
        let target = b.cell(
            [f.dependency()],
            move || if f.get_val().icon() { 0.0 } else { 1.0 },
        );
        let policy = super::control::transition(b, theme, 200);
        let p = motion::bind_with_easing(
            ctx,
            self.id(),
            b,
            target.as_state(),
            policy.as_state(),
            Ease::Linear,
        );
        let t = theme.tokens.clone();
        self.root
            .height(px(32.0))
            .flex_shrink(0.0)
            .align_items(align_center())
            .pad_left(px(8.0))
            .pad_right(px(8.0))
            .opacity(&p)
            .margin_top(&b.cell([p.dependency()], move || {
                LengthPercentageAuto::length((p.get_val() - 1.0) * 32.0)
            }))
            .border_radius(&b.cell([t.dependency()], move || {
                BorderRadius::all(t.get_val().radius * 0.8)
            }));
        let t = theme.tokens.clone();
        ctx.provide_default_text_style(
            self.id(),
            b.value([t.dependency()], move || TextStyle {
                family: Some(FONT_FAMILY),
                font_size: Some(12.0),
                line_height: Some(16.0.into()),
                color: Some(Brush::Solid(alpha(t.get_val().sidebar_foreground, 0.7))),
                weight: Some(TextWeight::MEDIUM),
                ..Default::default()
            }),
        )?;
        Ok(())
    }
}
impl SidebarGroupLabel<Text> {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        label: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.content.text(label.to_owned());
        self.configure_content(ctx, theme)
    }
}

#[component(hierarchy:root {label},initialize:initialize,prepare:prepare)]
pub struct SidebarMenuBadge {
    #[child]
    pub root: Rect,
    #[child]
    pub label: Text,
    #[default(None)]
    part: Option<Part>,
}
impl SidebarMenuBadge {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(
            ctx,
            self.root.as_ref(),
            Kind::MenuBadge,
            "sidebar-menu-badge",
        )?);
        self.root
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(&mut self, theme: &Theme, label: &str) {
        let part = self.part.as_ref().unwrap();
        let b = part.bindings();
        b.clear();
        let facts = part.facts();
        let f = facts.clone();
        self.root
            .position(absolute())
            .inset_right(px(4.0))
            .height(px(20.0))
            .min_width(px(20.0))
            .align_items(align_center())
            .justify_content(justify_center())
            .pad_left(px(4.0))
            .pad_right(px(4.0))
            .inset_top(&b.cell([f.dependency()], move || {
                LengthPercentageAuto::length(f.get_val().peer.size.accessory_top())
            }));
        let f = facts.clone();
        self.root
            .visible(&b.cell([f.dependency()], move || !f.get_val().icon()));
        let t = theme.tokens.clone();
        self.label
            .text(label.to_owned())
            .family(FONT_FAMILY)
            .font_size(12.0)
            .line_height(16.0)
            .weight(TextWeight::MEDIUM)
            .font_features(gfx_ui::text::FontFeatures::tabular_numbers())
            .color(b.value([facts.dependency(), t.dependency()], move || {
                let (f, t) = (facts.get_val().peer, t.get_val());
                Brush::Solid(if f.active || f.hovered {
                    t.sidebar_accent_foreground
                } else {
                    t.sidebar_foreground
                })
            }));
    }
}

#[component(hierarchy:root {icon line},initialize:initialize)]
pub struct SidebarMenuSkeleton {
    #[child]
    pub root: Rect,
    #[child]
    pub icon: Skeleton,
    #[child]
    pub line: Skeleton,
    #[default(None)]
    part: Option<Part>,
    #[default((50 + (RandomState::new().build_hasher().finish() % 40)) as f32)]
    width: f32,
}
impl SidebarMenuSkeleton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(
            ctx,
            self.root.as_ref(),
            Kind::Part,
            "sidebar-menu-skeleton",
        )?);
        self.root.exclude_from_semantics();
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        show_icon: bool,
        width_percent: Option<f32>,
    ) -> gfx_ui::errors::Result<()> {
        let width = width_percent.unwrap_or(self.width);
        if !(50.0..=89.0).contains(&width) {
            return Err(anyhow::anyhow!("Sidebar skeleton width must be 50–89 percent").into());
        }
        self.icon.configure(ctx, theme)?;
        self.line.configure(ctx, theme)?;
        self.root
            .height(px(32.0))
            .gap(px(8.0))
            .pad_left(px(8.0))
            .pad_right(px(8.0))
            .align_items(align_center());
        self.icon
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .visible(show_icon);
        self.line
            .height(px(16.0))
            .max_width(pct(width))
            .flex_grow(1.0)
            .min_width(px(0.0));
        Ok(())
    }
}

#[component(hierarchy:root {content},initialize:initialize,prepare:prepare)]
pub struct SidebarMenuSub<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    #[view_transform]
    pub root: Rect,
    #[child]
    pub content: W,
    #[default(None)]
    part: Option<Part>,
}
impl<W: Widget + StyleExt + 'static> SidebarMenuSub<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part = Some(Part::new(
            ctx,
            self.root.as_ref(),
            Kind::Part,
            "sidebar-menu-sub",
        )?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(&mut self, theme: &Theme) {
        let part = self.part.as_ref().unwrap();
        let b = part.bindings();
        b.clear();
        let f = part.facts();
        let t = theme.tokens.clone();
        self.root
            .min_width(px(0.0))
            .flex_direction(flex_column())
            .margin_left(px(14.0))
            .margin_right(px(14.0))
            .translate(Affine::translate((1.0, 0.0)))
            .pad_left(px(10.0))
            .pad_right(px(10.0))
            .pad_top(px(2.0))
            .pad_bottom(px(2.0))
            .border_left(px(1.0))
            .border_widths(BorderWidths::left(1.0))
            .border_color(b.value([t.dependency()], move || {
                Brush::Solid(t.get_val().sidebar_border)
            }))
            .semantic_role(SemanticRole::List)
            .visible(&b.cell([f.dependency()], move || !f.get_val().icon()));
        self.content
            .flex_direction(flex_column())
            .min_width(px(0.0))
            .gap(px(4.0));
    }
}
