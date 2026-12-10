//! Public shadcn parts; trigger and close compose the native Base activation path.
use super::{DrawerContext, DrawerDirection, model::Geometry, swipe};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    dialog::{
        DialogAction, DialogActionEvents, DialogButton, DialogClose, DialogOverlay, DialogPortal,
        DialogTrigger,
    },
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle, Rect, Text},
    input::{CursorIcon, MouseButton},
    interaction::PointerEvents,
    layout::{LayoutSlot, StyleExt},
    lib::taffy::{Dimension, LengthPercentage},
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    text::{TextAlign, TextStyle, TextWeight, TextWrapStyle},
    var::{State, StateCell},
};

pub(super) fn tag(
    ctx: &mut BuildContext,
    node: &impl Widget,
    slot: &str,
) -> gfx_ui::errors::Result<Provider> {
    let provider = Provider::new(ctx, node)?;
    provider.bind(ctx, &State::new(Attributes::default().with("slot", slot)))?;
    Ok(provider)
}

#[component(hierarchy:root,initialize:initialize)]
pub struct DrawerPortal<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: DialogPortal<W>,
    #[default(None)]
    data: Option<Provider>,
}
impl<W: Widget + StyleExt + 'static> DrawerPortal<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.data = Some(tag(ctx, self.root.surface.as_ref(), "drawer-portal")?);
        Ok(())
    }
}
impl DrawerPortal<DynChildren> {
    pub fn handle(&self) -> DynChildrenHandle {
        self.root.handle()
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct DrawerTrigger<W: DialogAction = DialogButton, P: Clone + 'static = ()> {
    #[child]
    pub root: DialogTrigger<W, P>,
    #[default(None)]
    data: Option<Provider>,
}
impl<W: DialogAction, P: Clone + 'static> DrawerTrigger<W, P> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.data = Some(tag(ctx, self.root.as_ref(), "drawer-trigger")?);
        swipe::exclude(ctx, self.id())
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &DrawerContext<P>,
        props: W::Props<'_>,
        payload: Option<P>,
        events: DialogActionEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .configure(ctx, theme, context, props, payload, events)
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct DrawerClose<W: DialogAction = DialogButton> {
    #[child]
    pub root: DialogClose<W>,
    #[default(None)]
    data: Option<Provider>,
}
impl<W: DialogAction> DrawerClose<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.data = Some(tag(ctx, self.root.as_ref(), "drawer-close")?);
        swipe::exclude(ctx, self.id())
    }
    pub fn configure<P: Clone + 'static>(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &DrawerContext<P>,
        props: W::Props<'_>,
        events: DialogActionEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.root.configure(ctx, theme, context, props, events)
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct DrawerOverlay {
    #[child]
    pub root: DialogOverlay,
    #[default(None)]
    data: Option<Provider>,
}
impl DrawerOverlay {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.data = Some(tag(ctx, self.root.as_ref(), "drawer-overlay")?);
        self.root.root.set_pointer_events(PointerEvents::Auto);
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        opacity: &StateCell<f32>,
    ) -> gfx_ui::errors::Result<()> {
        self.root.configure(ctx, opacity)
    }
}

#[component(hierarchy:root {pill},initialize:initialize)]
pub struct DrawerSwipeHandle {
    #[child]
    pub root: Rect,
    #[child]
    #[opacity]
    pub pill: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    data: Option<Provider>,
}
impl DrawerSwipeHandle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.data = Some(tag(ctx, self.root.as_ref(), "drawer-swipe-handle")?);
        self.bindings.attach(ctx, self.id())?;
        self.root.exclude_from_semantics();
        self.pill.exclude_from_semantics();
        self.root.cursor_icon(CursorIcon::Grab);
        self.root.on_mouse_down(ctx, MouseButton::Left, |_| Ok(()));
        self.pill.set_pointer_events(PointerEvents::None);
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        direction: DrawerDirection,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_geometry(
            ctx,
            theme,
            &StateCell::new(Geometry {
                direction,
                ..Default::default()
            }),
        )
    }
    pub(super) fn configure_geometry(
        &mut self,
        _: &BuildContext,
        theme: &Theme,
        geometry: &StateCell<Geometry>,
    ) -> gfx_ui::errors::Result<()> {
        let b = &self.bindings;
        b.clear();
        let track = |x| {
            let g = geometry.clone();
            b.cell([g.dependency()], move || {
                if g.get_val().direction.vertical() == x {
                    Dimension::percent(1.0)
                } else {
                    Dimension::length(12.0)
                }
            })
        };
        let g = geometry.clone();
        let order = b.cell([g.dependency()], move || match g.get_val().direction {
            DrawerDirection::Up | DrawerDirection::Left => LayoutSlot::After,
            DrawerDirection::Down | DrawerDirection::Right => LayoutSlot::Before,
        });
        let g = geometry.clone();
        let align = b.cell([g.dependency()], move || match g.get_val().direction {
            DrawerDirection::Down => align_end(),
            DrawerDirection::Up => align_start(),
            _ => align_center(),
        });
        let g = geometry.clone();
        let justify = b.cell([g.dependency()], move || match g.get_val().direction {
            DrawerDirection::Left => gfx_ui::lib::taffy::JustifyContent::FLEX_START,
            DrawerDirection::Right => gfx_ui::lib::taffy::JustifyContent::FLEX_END,
            _ => justify_center(),
        });
        self.root
            .color(Color::TRANSPARENT)
            .width(&track(true))
            .height(&track(false))
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .layout_slot(&order)
            .align_items(&align)
            .justify_content(&justify);
        let pill = |x| {
            let (g, style) = (geometry.clone(), theme.style.clone());
            b.cell([g.dependency(), style.dependency()], move || {
                let nova = style.get_val() == Style::Nova;
                let (long, short) = if nova { (96.0, 4.0) } else { (100.0, 6.0) };
                Dimension::length(if g.get_val().direction.vertical() == x {
                    long
                } else {
                    short
                })
            })
        };
        let tokens = theme.tokens.clone();
        self.pill
            .width(&pill(true))
            .height(&pill(false))
            .flex_shrink(0.0)
            .border_radius(BorderRadius::all(50.0))
            .color(b.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().muted)
            }));
        Ok(())
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct DrawerHeader<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    data: Option<Provider>,
}
impl<W: Widget + StyleExt + 'static> DrawerHeader<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.data = Some(tag(ctx, self.root.as_ref(), "drawer-header")?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure<P: Clone + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &DrawerContext<P>,
    ) -> gfx_ui::errors::Result<()> {
        context.validate_window(ctx)?;
        let controller = context.controller()?;
        let b = &self.bindings;
        b.clear();
        let (viewport, style) = (controller.viewport.clone(), theme.style.clone());
        let gap = b.cell([viewport.dependency(), style.dependency()], move || {
            LengthPercentage::length(
                if viewport.get_val().0 >= 768.0 && style.get_val() == Style::Vega {
                    6.0
                } else {
                    2.0
                },
            )
        });
        self.root
            .flex_direction(flex_column())
            .flex_shrink(0.0)
            .pad(px(16.0))
            .pad_bottom(px(0.0))
            .gap(&gap);
        let (viewport, geometry) = (controller.viewport.clone(), controller.geometry.clone());
        ctx.provide_default_text_style(
            self.id(),
            b.value([viewport.dependency(), geometry.dependency()], move || {
                TextStyle {
                    align: Some(
                        if viewport.get_val().0 < 768.0 && geometry.get_val().direction.vertical() {
                            TextAlign::Center
                        } else {
                            TextAlign::Left
                        },
                    ),
                    ..Default::default()
                }
            }),
        )?;
        Ok(())
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct DrawerFooter<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    data: Option<Provider>,
}
impl<W: Widget + StyleExt + 'static> DrawerFooter<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.data = Some(tag(ctx, self.root.as_ref(), "drawer-footer")?);
        self.root
            .flex_direction(flex_column())
            .flex_shrink(0.0)
            .margin_top(auto())
            .pad(px(16.0))
            .pad_top(px(0.0))
            .gap(px(8.0));
        Ok(())
    }
}

#[doc(hidden)]
#[component(hierarchy:root,initialize:initialize)]
pub struct DrawerText<const TITLE: bool> {
    #[child]
    pub root: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    data: Option<Provider>,
}
pub type DrawerTitle = DrawerText<true>;
pub type DrawerDescription = DrawerText<false>;

impl<const TITLE: bool> DrawerText<TITLE> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.data = Some(tag(
            ctx,
            self.root.as_ref(),
            if TITLE {
                "drawer-title"
            } else {
                "drawer-description"
            },
        )?);
        if !TITLE {
            // The official description balances legal soft breaks. Use the shared text
            // policy as a recipe so an authored description style still takes precedence.
            ctx.provide_default_text_style(
                self.id(),
                TextStyle {
                    wrap_style: Some(TextWrapStyle::Balance),
                    ..Default::default()
                },
            )?;
        }
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure<P: Clone + 'static>(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        text: &str,
        context: &DrawerContext<P>,
    ) -> gfx_ui::errors::Result<()> {
        context.validate_window(ctx)?;
        let b = &self.bindings;
        b.clear();
        let style = theme.style.clone();
        let size = b.cell([style.dependency()], move || {
            if TITLE && style.get_val() == Style::Nova {
                16.0
            } else {
                14.0
            }
        });
        let style = theme.style.clone();
        let line = b.cell([style.dependency()], move || {
            if TITLE && style.get_val() == Style::Nova {
                24.0
            } else {
                20.0
            }
        });
        let tokens = theme.tokens.clone();
        self.root
            .text(text.to_owned())
            .accessible_name(text.to_owned())
            .family(FONT_FAMILY)
            .font_size(&size)
            .line_height(&line)
            .color(b.value([tokens.dependency()], move || {
                let tokens = tokens.get_val();
                Brush::Solid(if TITLE {
                    tokens.foreground
                } else {
                    tokens.muted_foreground
                })
            }));
        if TITLE {
            self.root
                .semantic_role(SemanticRole::Heading)
                .semantic_heading_level(std::num::NonZeroUsize::new(2).unwrap())
                .weight(TextWeight::MEDIUM);
        } else {
            self.root.semantic_role(SemanticRole::Label);
        }
        context.register_text(ctx, self.id(), TITLE, b)?;
        Ok(())
    }
}
