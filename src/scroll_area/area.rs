use super::{
    ScrollBar,
    bar::ScrollBarProps,
    model::{OverflowEdges, ScrollAreaContext, ScrollOrientation},
};
use crate::{
    bindings::Bindings,
    direction::Direction,
    native_alias::native_alias,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Empty, Rect},
    input::{ElementState, Key, NamedKey},
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Display, Overflow},
    },
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
    var::StateCell,
};
#[derive(Clone, Copy, Default)]
pub struct ScrollAreaProps<'a> {
    /// Opt in to the additional horizontal ScrollBar part; the official wrapper supplies vertical by default.
    pub horizontal_scrollbar: bool,
    pub horizontal_scrollbar_source: Option<&'a StateCell<bool>>,
    /// Native equivalent of the scroll viewport's CSS direction.
    pub direction: Direction,
    pub direction_source: Option<&'a StateCell<Direction>>,
    pub overflow_edge_threshold: OverflowEdges,
    pub overflow_edge_threshold_source: Option<&'a StateCell<OverflowEdges>>,
    pub accessible_name: &'a str,
}
#[doc(hidden)]
#[component(hierarchy:root {viewport {frame {content}} vertical horizontal corner})]
pub struct Surface<C: Widget + StyleExt + 'static> {
    #[child]
    pub root: Rect,
    #[child]
    pub viewport: Rect,
    #[child]
    #[view_transform]
    pub frame: Empty,
    #[child]
    pub content: C,
    #[child]
    pub vertical: ScrollBar,
    #[child]
    pub horizontal: ScrollBar,
    #[child]
    pub corner: Rect,
}
/// Typed content stays mounted. Metrics and presentation transforms update without rebuilding it.
#[derive(WidgetTrace)]
pub struct ScrollArea<C: Widget + StyleExt + 'static = DynChildren> {
    #[widget_trace]
    pub inner: Box<Surface<C>>,
    context: ScrollAreaContext,
    bindings: Bindings,
    focused: StateCell<bool>,
}
fn build<C: Widget + StyleExt + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<ScrollArea<C>>> {
    ctx.construct(|ctx| {
        let mut inner = Surface::build(ctx)?;
        inner.root.display(Display::Block).color(Color::TRANSPARENT);
        inner
            .viewport
            .display(Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .overflow_x(Overflow::Scroll)
            .overflow_y(Overflow::Scroll)
            .clip_children(true)
            .color(Color::TRANSPARENT);
        inner.frame.display(Display::Block).width(pct(100.));
        inner
            .corner
            .position(absolute())
            .inset_bottom(px(0.))
            .color(Color::TRANSPARENT);
        let context = ScrollAreaContext::new(ctx, inner.root.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let corner = context.0.corner.clone();
        inner
            .corner
            .width(&bindings.cell([corner.dependency()], move || {
                gfx_ui::lib::taffy::Dimension::length(corner.get_val().0)
            }));
        let corner = context.0.corner.clone();
        inner
            .corner
            .height(&bindings.cell([corner.dependency()], move || {
                gfx_ui::lib::taffy::Dimension::length(corner.get_val().1)
            }));
        let snapshot = context.0.snapshot.clone();
        inner
            .corner
            .inset_left(&bindings.cell([snapshot.dependency()], move || {
                if snapshot.get_val().direction == Direction::Rtl {
                    gfx_ui::lib::taffy::LengthPercentageAuto::length(0.)
                } else {
                    gfx_ui::lib::taffy::LengthPercentageAuto::auto()
                }
            }));
        let snapshot = context.0.snapshot.clone();
        inner
            .corner
            .inset_right(&bindings.cell([snapshot.dependency()], move || {
                if snapshot.get_val().direction == Direction::Rtl {
                    gfx_ui::lib::taffy::LengthPercentageAuto::auto()
                } else {
                    gfx_ui::lib::taffy::LengthPercentageAuto::length(0.)
                }
            }));
        let focused = StateCell::new(false);
        let focus = focused.clone();
        inner.viewport.on_focused(ctx, move |e| {
            focus.set_if_changed(e.event.focus_visible);
            Ok(())
        });
        let focus = focused.clone();
        inner.viewport.on_blurred(ctx, move |_| {
            focus.set_if_changed(false);
            Ok(())
        });
        let s = context.0.snapshot.clone();
        inner
            .frame
            .translate(&bindings.cell([s.dependency()], move || {
                Affine::translate(s.get_val().translation())
            }));
        let (snapshot, horizontal) = (context.0.snapshot.clone(), context.0.horizontal.clone());
        inner.corner.visible(&bindings.cell(
            [snapshot.dependency(), horizontal.dependency()],
            move || {
                let (x, y) = snapshot.get_val().has_overflow();
                x && y && horizontal.get_val()
            },
        ));
        let handle = inner.viewport.interaction_handle();
        let s = context.0.snapshot.clone();
        bindings.watch(&s, move |s| {
            let (x, y) = s.has_overflow();
            handle.set_focus_target(true);
            handle.set_tab_stop(x || y);
        });
        let c = context.clone();
        inner.root.on_scroll_by(ctx, move |e| {
            let (x, y) = e.remaining_delta();
            let s = c.snapshot()?;
            let sign = if s.direction == Direction::Rtl {
                -1.
            } else {
                1.
            };
            let d = c.scroll_by(-x * sign, -y)?;
            e.consume_delta(-d.0 * sign, -d.1);
            Ok(())
        });
        let c = context.clone();
        inner.root.on_wheel(ctx, move |e| {
            if e.event.modifiers.control_key() {
                return Ok(());
            }
            let (x, y) = e.remaining_delta();
            let s = c.snapshot()?;
            let sign = if s.direction == Direction::Rtl {
                -1.
            } else {
                1.
            };
            // gfx_ui wheel events are native wheel units; semantic scrolling remains exact pixels.
            let d = c.scroll_by(-x * 40. * sign, -y * 40.)?;
            e.consume_delta(-d.0 * sign / 40., -d.1 / 40.);
            Ok(())
        });
        let c = context.clone();
        let viewport = inner.viewport.id();
        inner.viewport.on_keyboard_input(ctx, move |e, mods| {
            if e.event.state != ElementState::Pressed
                || !e.is_focused(viewport)
                || mods.control_key()
                || mods.alt_key()
                || mods.super_key()
            {
                return Ok(());
            }
            let s = c.snapshot()?;
            let sign = if s.direction == Direction::Rtl {
                -1.
            } else {
                1.
            };
            let mut next = s.offset;
            match e.event.logical_key {
                Key::Named(NamedKey::ArrowDown) => next.1 += 40.,
                Key::Named(NamedKey::ArrowUp) => next.1 -= 40.,
                Key::Named(NamedKey::ArrowRight) => next.0 += 40. * sign,
                Key::Named(NamedKey::ArrowLeft) => next.0 -= 40. * sign,
                Key::Named(NamedKey::PageDown) => next.1 += s.viewport.1 * 0.875,
                Key::Named(NamedKey::PageUp) => next.1 -= s.viewport.1 * 0.875,
                Key::Named(NamedKey::Home) => next.1 = 0.,
                Key::Named(NamedKey::End) => next.1 = s.maximum().1,
                Key::Named(NamedKey::Space) => {
                    next.1 += s.viewport.1 * 0.875 * if mods.shift_key() { -1. } else { 1. }
                }
                _ => return Ok(()),
            }
            c.scroll_to(next.0, next.1)?;
            Ok(())
        });
        let redraw = inner.root.get_base().get_redraw_signal();
        bindings.watch(&context.0.snapshot, move |_| redraw.set(true));
        let redraw = inner.root.get_base().get_redraw_signal();
        bindings.watch(&context.0.horizontal, move |_| redraw.set(true));
        let redraw = inner.root.get_base().get_redraw_signal();
        bindings.watch(&context.0.threshold, move |_| redraw.set(true));
        // Construction bindings are retained by their node lease; reconfiguration owns a separate scope.
        let configuration = Bindings::default();
        configuration.attach(ctx, inner.id())?;
        Ok(Box::new(ScrollArea {
            inner,
            context,
            bindings: configuration,
            focused,
        }))
    })
}
fn before<C: Widget + StyleExt + 'static>(
    v: &mut ScrollArea<C>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.context.validate(ctx)?;
    v.context.0.threshold.get_val().validate()?;
    v.inner.horizontal.enabled(v.context.0.horizontal.get_val());
    v.inner.before_compute_layout(ctx, visible)
}
fn after<C: Widget + StyleExt + 'static>(
    v: &mut ScrollArea<C>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    let viewport = ctx.tree.layout(v.inner.viewport.id())?;
    let changed = v.context.measure(
        (viewport.size.width, viewport.size.height),
        (
            viewport.scrollable_overflow_rect.right,
            viewport.scrollable_overflow_rect.bottom,
        ),
    )?;
    if changed {
        ctx.request_redraw();
    }
    Ok(changed)
}

fn hit<C: Widget + StyleExt + 'static>(
    v: &ScrollArea<C>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(out, p, clip)
}
native_alias!([<C:Widget+StyleExt+'static>] ScrollArea<C> => Surface<C>,build:build,before:before,hit:hit,after:after);
impl<C: Widget + StyleExt + 'static> ScrollArea<C> {
    /// Apply the root radius and the source viewport's inherited radius from one authored value.
    pub fn border_radius<'a>(
        &mut self,
        radius: impl Into<gfx_ui::var::VarCellArg<'a, gfx_ui::props::BorderRadius>>,
    ) -> &mut Self {
        match radius.into() {
            gfx_ui::var::VarCellArg::Value(v) => {
                self.inner.root.border_radius(v);
                self.inner.viewport.border_radius(v);
            }
            gfx_ui::var::VarCellArg::State(v) => {
                self.inner.root.border_radius(v);
                self.inner.viewport.border_radius(v);
            }
        }
        self
    }
    pub fn context(&self) -> ScrollAreaContext {
        self.context.clone()
    }
    pub fn content(&self) -> &C {
        self.inner.content.as_ref()
    }
    pub fn content_mut(&mut self) -> &mut C {
        self.inner.content.as_mut()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ScrollAreaProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.context.validate(ctx)?;
        ctx.validate_owner(self.id())?;
        props
            .overflow_edge_threshold_source
            .map_or(props.overflow_edge_threshold, StateCell::get_val)
            .validate()?;
        // Retire old inputs before installing replacements; construction-time scroll/focus lives separately.
        self.bindings.clear();
        self.inner
            .vertical
            .configure(ctx, theme, &self.context, ScrollBarProps::default())?;
        self.inner.horizontal.configure(
            ctx,
            theme,
            &self.context,
            ScrollBarProps {
                orientation: ScrollOrientation::Horizontal,
                ..Default::default()
            },
        )?;
        let horizontal = self.context.0.horizontal.clone();
        if let Some(s) = props.horizontal_scrollbar_source {
            self.bindings
                .watch(s, move |v| horizontal.set_if_changed(v));
        } else {
            horizontal.set_if_changed(props.horizontal_scrollbar);
        }
        let snapshot = self.context.0.snapshot.clone();
        let direction = move |value| {
            let mut s = snapshot.get_val();
            s.direction = value;
            snapshot.set_if_changed(s);
        };
        if let Some(s) = props.direction_source {
            self.bindings.watch(s, direction);
        } else {
            direction(props.direction);
        }
        let threshold = self.context.0.threshold.clone();
        if let Some(s) = props.overflow_edge_threshold_source {
            self.bindings.watch(s, move |v| threshold.set_if_changed(v));
        } else {
            threshold.set_if_changed(props.overflow_edge_threshold);
        }
        self.inner
            .viewport
            .accessible_name(props.accessible_name.to_owned());
        let (tokens, focus) = (theme.tokens.clone(), self.focused.clone());
        self.inner.viewport.ring(
            &self.bindings.cell(
                [focus.dependency()],
                move || if focus.get_val() { 3. } else { 0. },
            ),
            self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(alpha(tokens.get_val().ring, 0.5))
            }),
        );
        Ok(())
    }
}
