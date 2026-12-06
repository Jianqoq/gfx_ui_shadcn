//! Trace applies a visual recipe to the shared Collapsible lifecycle.
use super::family;
use crate::{
    bindings::Bindings,
    collapsible::{
        Collapsible, CollapsibleContent, CollapsibleContentContext, CollapsibleContentProps,
        CollapsibleContext, CollapsibleEvents, CollapsibleState,
    },
    data,
    direction::{Direction, DirectionReading, use_direction},
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, DynSlot, Rect},
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    prelude::*,
    props::BorderWidths,
    text::{TextAlign, TextStyle, TextWrap},
};
use std::{any::TypeId, time::Duration};

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct TraceCollapsible {
    #[child]
    pub root: Collapsible,
    #[default(None)]
    metadata: Option<data::Provider>,
    #[default(None)]
    direction: Option<DirectionReading>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl TraceCollapsible {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = self.root.root.as_mut();
        self.bindings.attach(ctx, root.id())?;
        self.metadata = Some(family::metadata(ctx, root, "trace-collapsible")?);
        let direction = use_direction(ctx, root)?;
        family::stack(root, &self.bindings, &direction, 0.0);
        self.direction = Some(direction);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }

    pub fn context(&self) -> CollapsibleContext {
        self.root.context()
    }

    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        state: &CollapsibleState,
        events: CollapsibleEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.root.configure(ctx, state, events)
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct TraceCollapsibleContent {
    #[child]
    root: CollapsibleContent,
    #[default(None)]
    metadata: Option<data::Provider>,
}
impl TraceCollapsibleContent {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.metadata = Some(family::metadata(
            ctx,
            self.root.as_ref(),
            "trace-collapsible-content",
        )?);
        self.root.width(pct(100.0)).min_width(px(0.0));
        Ok(())
    }

    pub fn context(&self) -> CollapsibleContentContext {
        self.root.context()
    }

    pub fn surface_mut(&mut self) -> &mut Rect {
        self.root.surface_mut()
    }

    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        root: &CollapsibleContext,
        props: CollapsibleContentProps<'_>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: Fn(&mut Box<C>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
    {
        self.root.configure_height_transition(
            ctx,
            &theme.motion,
            Duration::from_millis(200),
            crate::motion::STANDARD,
        )?;
        let theme = theme.clone();
        self.root
            .configure::<Details<C>, _>(ctx, root, props, move |body, ctx| {
                body.configure(ctx, &theme)?;
                factory(&mut body.content, ctx)
            })
    }
}

#[component(hierarchy:root {inner {content}},initialize:initialize,prepare:prepare)]
struct Details<C: Widget + StyleExt + 'static> {
    #[child]
    root: Rect,
    #[child]
    inner: Rect,
    #[child]
    content: C,
    #[default(None)]
    metadata: Option<data::Provider>,
    #[default(None)]
    direction: Option<DirectionReading>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<C: Widget + StyleExt + 'static> Details<C> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.metadata = Some(family::metadata(
            ctx,
            self.inner.as_ref(),
            "trace-collapsible-content-inner",
        )?);
        self.direction = Some(use_direction(ctx, self.inner.as_ref())?);
        // Include the source inner margins in the measured panel height. The actual border
        // begins after those margins and is not stretched during the outer height transition.
        self.root
            .display(Display::Block)
            .width(pct(100.0))
            .min_width(px(0.0))
            .pad_top(px(8.0))
            .pad_bottom(px(4.0))
            .pad_left(px(7.0))
            .color(Color::TRANSPARENT);
        self.inner
            .display(Display::Block)
            .min_width(px(0.0))
            .color(Color::TRANSPARENT)
            .pad_left(px(16.0))
            .pad_right(px(4.0))
            .border_left(px(1.0))
            .border_widths(BorderWidths {
                left: 1.0,
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
            });
        if TypeId::of::<C>() == TypeId::of::<DynChildren>()
            || TypeId::of::<C>() == TypeId::of::<DynSlot>()
        {
            self.content.display(Display::Block);
        }
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)
    }

    fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        let tokens = theme.tokens.clone();
        self.inner
            .border_color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().border)
            }));
        let tokens = theme.tokens.clone();
        let direction = self.direction.as_ref().unwrap().source();
        ctx.provide_default_text_style(
            self.inner.id(),
            self.bindings
                .value([tokens.dependency(), direction.dependency()], move || {
                    TextStyle {
                        color: Some(Brush::Solid(tokens.get_val().muted_foreground)),
                        font_size: Some(14.0),
                        line_height: Some(22.75.into()),
                        wrap: Some(TextWrap::WordOrGlyph),
                        align: Some(if direction.get_val() == Direction::Rtl {
                            TextAlign::Right
                        } else {
                            TextAlign::Left
                        }),
                        ..Default::default()
                    }
                }),
        )?;
        Ok(())
    }
}
