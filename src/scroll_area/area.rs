mod focus;
mod input;
mod touch;
use super::{
    ScrollBar,
    attributes::{Kind, Part},
    bar::ScrollBarProps,
    model::{OverflowEdges, ScrollAreaContext, ScrollOrientation},
};
use crate::{
    bindings::Bindings,
    direction::{Direction, DirectionReading, use_direction},
    motion::{self, RingShadows},
    native_alias::native_alias,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, SceneInfo, Widget},
    elements::{DynChildren, Empty, Rect, RectPixelSnapGrid},
    ids::ElementId,
    layout::{LayoutTree, StyleExt},
    lib::{
        peniko::kurbo::Affine,
        taffy::{Display, Overflow},
    },
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
    text::{TextDirection, TextStyle},
    var::StateCell,
};
#[derive(Clone, Copy, Default)]
pub struct ScrollAreaProps<'a> {
    /// Opt in to the additional horizontal ScrollBar part; the official wrapper supplies vertical by default.
    pub horizontal_scrollbar: bool,
    pub horizontal_scrollbar_source: Option<&'a StateCell<bool>>,
    /// CSS direction for viewport coordinates and inherited paragraph direction.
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
type PostMeasure = dyn Fn(&LayoutTree, ElementId, &ScrollAreaContext) -> anyhow::Result<bool>;

/// Typed content stays mounted. Metrics and presentation transforms update without rebuilding it.
#[derive(WidgetTrace)]
pub struct ScrollArea<C: Widget + StyleExt + 'static = DynChildren> {
    #[widget_trace]
    pub inner: Box<Surface<C>>,
    context: ScrollAreaContext,
    direction: DirectionReading,
    css_direction: StateCell<Direction>,
    bindings: Bindings,
    focused: StateCell<bool>,
    viewport_focusable: StateCell<bool>,
    user_scroll: StateCell<bool>,
    viewport_tab_stop: StateCell<Option<bool>>,
    measure_native_rails: bool,
    prepared_overflow: (bool, bool),
    attributes: [Part; 2],
    pointer: input::Pointer,
    touch: touch::TouchPan,
    reveal: focus::Reveal,
    post_measure: Option<Box<PostMeasure>>,
}
fn build<C: Widget + StyleExt + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<ScrollArea<C>>> {
    ctx.construct(|ctx| {
        let mut inner = Surface::build(ctx)?;
        // CSS fits the outer box in layout pixels before scaling the border to the
        // backing surface. Fitting the backing pixels changes the stroke thickness.
        inner
            .root
            .display(Display::Block)
            .color(Color::TRANSPARENT)
            .pixel_snap_grid(RectPixelSnapGrid::Layout);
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
        let direction = use_direction(ctx, inner.viewport.as_ref())?;
        let context = ScrollAreaContext::new(ctx, inner.root.as_ref(), direction.source())?;
        let attributes = [
            Part::new(ctx, inner.root.as_ref(), Kind::Root)?,
            Part::new(ctx, inner.viewport.as_ref(), Kind::Viewport)?,
        ];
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
        let css_direction = StateCell::default();
        let css = css_direction.clone();
        let layout_direction =
            bindings.cell([css_direction.dependency()], move || match css.get_val() {
                Direction::Ltr => gfx_ui::lib::taffy::Direction::Ltr,
                Direction::Rtl => gfx_ui::lib::taffy::Direction::Rtl,
            });
        // Place fitting and overflowing children at the same CSS inline start in layout.
        // The view transform then applies only the actual signed scroll coordinates.
        // The root is the rails' containing block. CSS resolves overconstrained
        // absolute inline insets using this direction.
        inner.root.layout_direction(&layout_direction);
        inner.viewport.layout_direction(&layout_direction);
        inner.frame.layout_direction(&layout_direction);
        // The same CSS direction reaches content text. Scrollbar behavior still uses DirectionProvider.
        let css = css_direction.clone();
        ctx.provide_text_style(
            inner.viewport.id(),
            bindings.value([css_direction.dependency()], move || TextStyle {
                direction: Some(match css.get_val() {
                    Direction::Ltr => TextDirection::Ltr,
                    Direction::Rtl => TextDirection::Rtl,
                }),
                ..Default::default()
            }),
        )?;
        let redraw = inner.root.get_base().get_redraw_signal();
        bindings.watch(&css_direction, move |_| redraw.set(true));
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
        let snapshot = context.0.measured.clone();
        inner
            .corner
            .visible(&bindings.cell([snapshot.dependency()], move || {
                let (x, y) = snapshot.get_val().source_metrics().has_overflow();
                x && y
            }));
        let handle = inner.viewport.interaction_handle();
        let viewport_focusable = StateCell::new(true);
        let viewport_tab_stop = StateCell::new(None);
        let tab_stop = viewport_tab_stop.clone();
        let focusable = viewport_focusable.clone();
        let s = context.0.measured.clone();
        let focus = bindings.cell(
            [
                focusable.dependency(),
                s.dependency(),
                tab_stop.dependency(),
            ],
            move || {
                let (x, y) = s.get_val().source_metrics().has_overflow();
                let enabled = focusable.get_val();
                (enabled, enabled && tab_stop.get_val().unwrap_or(x || y))
            },
        );
        bindings.watch(focus.as_state(), move |(enabled, tab_stop)| {
            handle.set_focus_target(enabled);
            handle.set_tab_stop(tab_stop);
        });
        let user_scroll = StateCell::new(true);
        let reveal = focus::Reveal::install(ctx, inner.viewport.id(), &user_scroll)?;
        super::nesting::ScrollViewports::register(
            ctx,
            inner.viewport.as_mut(),
            &context,
            &user_scroll,
        )?;
        let pointer = input::install(
            ctx,
            inner.root.as_mut(),
            inner.viewport.as_mut(),
            &context,
            &user_scroll,
        )?;
        let touch = touch::TouchPan::install(ctx, inner.viewport.id())?;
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
            direction,
            css_direction,
            bindings: configuration,
            focused,
            viewport_focusable,
            user_scroll,
            viewport_tab_stop,
            measure_native_rails: false,
            prepared_overflow: (false, false),
            attributes,
            pointer,
            touch,
            reveal,
            post_measure: None,
        }))
    })
}
fn before<C: Widget + StyleExt + 'static>(
    v: &mut ScrollArea<C>,
    ctx: &mut BuildContext,
    parent_visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.context.validate(ctx)?;
    v.direction.prepare(ctx)?;
    v.context.set_css_direction(v.css_direction.get_val())?;
    v.context.0.threshold.get_val().validate()?;
    v.prepared_overflow = v
        .context
        .measured_snapshot()?
        .source_metrics()
        .has_overflow();
    v.inner.horizontal.enabled(v.context.0.horizontal.get_val());
    let visible = v.inner.before_compute_layout(ctx, parent_visible)?;
    // A visible parent can contain a hidden area. Retire hover from effective visibility.
    v.pointer.set_enabled(visible);
    v.touch
        .prepare(visible && v.user_scroll.get_val(), ctx.viewport_size());
    if !visible {
        v.context.viewport_motion().cancel();
        if v.context.0.activity.state.get_val().hovering {
            v.context.0.activity.hover(false)?;
        }
    }
    v.refresh_attributes()?;
    Ok(visible)
}
fn scene<C: Widget + StyleExt + 'static>(
    v: &mut ScrollArea<C>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<SceneInfo> {
    // A focus transfer can arrive in the same input transaction as a resize. Publish
    // the new range before the nested scene so outer ancestors see the inner reveal.
    if v.reveal.has_pending() && v.measure_viewport(ctx.tree)? {
        ctx.request_redraw();
    }
    v.reveal.scene(ctx, v.inner.viewport.id(), |ctx| {
        v.inner.after_compute_layout(ctx)
    })
}
fn after<C: Widget + StyleExt + 'static>(
    v: &mut ScrollArea<C>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    let mut changed = v.measure_viewport(ctx.tree)?;
    let measured = v.context.measured_snapshot()?;
    // The source measures again after overflow changes have mounted or removed the rails.
    if measured.source_metrics().has_overflow() == v.prepared_overflow {
        changed |= v.context.0.rails.measure(
            ctx.tree,
            measured,
            v.context.0.viewport_direction.get_val(),
            v.measure_native_rails,
        )?;
    }
    if let Some(post_measure) = &v.post_measure {
        changed |= post_measure(ctx.tree, v.inner.viewport.id(), &v.context)?;
    }
    // Metrics and post-measure updates may replace the translation sampled by the scene.
    // The alias rebuilds in that case and the pending focus reads the next committed scene.
    if !changed {
        changed |= v.reveal.apply(&v.context)?;
    }
    v.refresh_attributes()?;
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
native_alias!([<C:Widget+StyleExt+'static>] ScrollArea<C> => Surface<C>,build:build,before:before,hit:hit,scene:scene,after:after);
impl<C: Widget + StyleExt + 'static> ScrollArea<C> {
    fn measure_viewport(&self, tree: &LayoutTree) -> gfx_ui::errors::Result<bool> {
        let viewport = tree.layout(self.inner.viewport.id())?;
        let observed_box = (!self.measure_native_rails).then(|| {
            (
                viewport.content_box_width().max(0.),
                viewport.content_box_height().max(0.),
            )
        });
        Ok(self.context.measure_layout(
            (viewport.size.width, viewport.size.height),
            (
                viewport.scrollable_overflow_rect.right,
                viewport.scrollable_overflow_rect.bottom,
            ),
            observed_box,
        )?)
    }

    /// Run after scroll metrics are updated, including on frames with unchanged dimensions.
    pub(crate) fn set_post_measure(
        &mut self,
        callback: impl Fn(&LayoutTree, ElementId, &ScrollAreaContext) -> anyhow::Result<bool> + 'static,
    ) {
        self.post_measure = Some(Box::new(callback));
    }

    fn refresh_attributes(&self) -> anyhow::Result<()> {
        for part in &self.attributes {
            part.refresh(&self.context, ScrollOrientation::Vertical)?;
        }
        Ok(())
    }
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
    // Composite listboxes provide their own keyboard target while keeping viewport scrolling.
    pub(crate) fn set_viewport_focusable(&self, focusable: bool) {
        self.viewport_focusable.set_if_changed(focusable);
    }

    /// Use the same viewport with CSS overflow-hidden behavior and no scrollbar ink.
    pub(crate) fn set_bare_viewport(&mut self, user_scroll: &StateCell<bool>) {
        self.measure_native_rails();
        self.inner.vertical.enabled(false);
        let enabled = self.user_scroll.clone();
        let focusable = self.viewport_focusable.clone();
        let context = self.context.clone();
        self.bindings.watch(user_scroll, move |value| {
            enabled.set_if_changed(value);
            focusable.set_if_changed(value);
            if !value {
                context.viewport_motion().cancel();
            }
        });
    }

    /// Native rails (such as CSS thin scrollbars) track the live overflow range.
    pub(crate) fn measure_native_rails(&mut self) {
        self.measure_native_rails = true;
    }

    pub(crate) fn set_viewport_tab_stop(&self, tab_stop: Option<bool>) {
        self.viewport_tab_stop.set_if_changed(tab_stop);
    }
    pub(crate) fn focus_visible_source(&self) -> StateCell<bool> {
        self.focused.clone()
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
        self.configure_viewport(ctx, theme, props, true)
    }

    /// Composite viewports can provide focus paint on their own surface.
    pub(crate) fn configure_viewport(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: ScrollAreaProps<'_>,
        show_focus_ring: bool,
    ) -> gfx_ui::errors::Result<()> {
        self.context.validate(ctx)?;
        self.direction.prepare(ctx)?;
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
        let css = self.css_direction.clone();
        if let Some(s) = props.direction_source {
            self.bindings
                .watch(s, move |value| css.set_if_changed(value));
        } else {
            css.set_if_changed(props.direction);
        }
        self.context
            .set_css_direction(self.css_direction.get_val())?;
        let context = self.context.clone();
        let errors = ctx.error_reporter();
        self.bindings.watch(&theme.motion, move |policy| {
            if let Err(error) = context.viewport_motion().set_policy(&context, policy) {
                errors.report(error);
            }
        });
        let threshold = self.context.0.threshold.clone();
        if let Some(s) = props.overflow_edge_threshold_source {
            self.bindings.watch(s, move |v| threshold.set_if_changed(v));
        } else {
            threshold.set_if_changed(props.overflow_edge_threshold);
        }
        self.inner
            .viewport
            .accessible_name(props.accessible_name.to_owned());
        if show_focus_ring {
            self.bind_focus_ring(ctx, theme);
        } else {
            self.inner.viewport.clear_ring();
        }
        self.refresh_attributes()?;
        Ok(())
    }

    fn bind_focus_ring(&mut self, ctx: &mut BuildContext, theme: &Theme) {
        let (tokens, focus) = (theme.tokens.clone(), self.focused.clone());
        let target = self
            .bindings
            .cell([tokens.dependency(), focus.dependency()], move || {
                let focused = focus.get_val();
                let color = if focused {
                    alpha(tokens.get_val().ring, 0.5)
                } else {
                    Color::TRANSPARENT
                };
                RingShadows::target(color, focused, false)
            });
        // Chromium computes outline-style: none. The visible ring is its 150 ms
        // box-shadow transition from a transparent zero-spread shadow.
        let ring = motion::bind(
            ctx,
            self.inner.viewport.id(),
            &self.bindings,
            target.as_state(),
            &theme.motion,
        );
        let spread = ring.clone();
        self.inner.viewport.ring(
            &self
                .bindings
                .cell([spread.dependency()], move || spread.get_val().ring().0),
            self.bindings.value([ring.dependency()], move || {
                Brush::Solid(ring.get_val().ring().1)
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::testing::with_build_context;

    #[test]
    fn bare_viewport_tab_stop_tracks_live_overflow() {
        with_build_context(|ctx| {
            let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
            area.width(px(200.)).height(px(100.));
            area.content_mut().height(px(70.));
            area.configure(ctx, &Theme::default(), ScrollAreaProps::default())
                .unwrap();
            area.set_bare_viewport(&StateCell::new(true));

            let viewport = area.inner.viewport.interaction_handle();
            let window = (200., 100.);
            crate::test_frames::idle(area.as_mut(), ctx, window).unwrap();
            assert!(!viewport.is_tab_stop());

            area.content_mut().height(px(300.));
            crate::test_frames::idle(area.as_mut(), ctx, window).unwrap();
            assert!(viewport.is_tab_stop());
            assert!(!area.inner.vertical.is_visible());

            area.content_mut().height(px(70.));
            crate::test_frames::idle(area.as_mut(), ctx, window).unwrap();
            assert!(!viewport.is_tab_stop());
        });
    }

    #[test]
    fn viewport_focus_ring_interpolates_with_the_authored_shadow_timing() {
        use gfx_ui::motion::MotionPolicy;
        use std::time::Duration;

        with_build_context(|ctx| {
            let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
            let theme = Theme::default();
            area.configure(ctx, &theme, ScrollAreaProps::default())
                .unwrap();
            let viewport = area.inner.viewport.id();
            assert_eq!(area.inner.viewport.get_ring_width(), Some(0.));

            area.focused.set(true);
            ctx.motion_manager.update_animations().unwrap();
            for id in ctx.motion_manager.get_component_animations(&viewport) {
                ctx.motion_manager.pause_animation(id);
            }
            ctx.motion_manager
                .seek_component_animations(&viewport, Duration::from_millis(75))
                .unwrap();
            ctx.motion_manager.update_animations().unwrap();
            let middle = area.inner.viewport.get_ring_width().unwrap();
            assert!(
                (middle - 2.32668).abs() < 0.00002,
                "expected CSS midpoint, reached {middle}"
            );

            area.focused.set(false);
            ctx.motion_manager.update_animations().unwrap();
            let tracks = ctx.motion_manager.get_component_animations(&viewport);
            assert_eq!(tracks.len(), 1);
            let duration = ctx.motion_manager.get(tracks[0]).unwrap().duration;
            assert!((duration.as_secs_f64() - 0.116334).abs() < 0.000002);
            assert_eq!(area.inner.viewport.get_ring_width(), Some(middle));

            theme.motion.set(MotionPolicy::Instant);
            ctx.motion_manager.update_animations().unwrap();
            assert_eq!(area.inner.viewport.get_ring_width(), Some(0.));
            area.focused.set(true);
            ctx.motion_manager.update_animations().unwrap();
            assert_eq!(area.inner.viewport.get_ring_width(), Some(3.));
            theme
                .motion
                .set(MotionPolicy::Animated(Duration::from_millis(150)));
            area.focused.set(false);
            ctx.motion_manager.update_animations().unwrap();
            assert!(ctx.motion_manager.has_running_animations());
            area.configure_viewport(ctx, &theme, ScrollAreaProps::default(), false)
                .unwrap();
            ctx.motion_manager.update_animations().unwrap();
            assert!(!ctx.motion_manager.has_running_animations());
            assert_eq!(area.inner.viewport.get_ring_width(), None);
            area.focused.set(true);
            ctx.motion_manager.update_animations().unwrap();
            assert!(!ctx.motion_manager.has_running_animations());
        });
    }

    #[test]
    fn hiding_the_area_root_clears_pointer_activity_with_a_visible_parent() {
        with_build_context(|ctx| {
            let mut area = ScrollArea::<Rect>::build(ctx).unwrap();
            let visible = StateCell::new(true);
            area.visible(&visible);
            assert!(area.before_compute_layout(ctx, true).unwrap());
            area.context.0.activity.hover(true).unwrap();

            visible.set(false);
            assert!(!area.before_compute_layout(ctx, true).unwrap());
            assert!(!area.context().activity().unwrap().hovering);

            visible.set(true);
            assert!(area.before_compute_layout(ctx, true).unwrap());
            assert!(!area.context().activity().unwrap().hovering);
        });
    }
}
