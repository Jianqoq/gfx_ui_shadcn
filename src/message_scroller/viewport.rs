//! Physical Source viewport: Core ScrollBar owns wheel/drag/clamping; native Motion owns time.
mod body;
mod fade;
mod gutter;
mod input;
mod measure;
mod motion;
#[cfg(test)]
mod performance_tests;
mod visibility;
use super::{
    MessageScrollerContent, MessageScrollerProvider, geometry::SCROLL_POSITION_EPSILON,
    provider::Inner, types::*,
};
use crate::{
    bindings::Bindings,
    data,
    native_alias::native_alias,
    theme::{Theme, alpha},
};
use body::{Body, ClientClip};
use fade::BottomFade;
use gfx_ui::{
    Color,
    build::{BuildContext, Recording, RenderCtx, SceneInfo, Widget},
    elements::{GeometryHandle, Rect, ScrollBarX, ScrollBarY},
    ids::ElementId,
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Direction, Display, Overflow},
    },
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::{PresentationFrame, SceneCtx},
    semantics::SemanticRole,
    var::{State, StateCell, VarCellArg},
};
use gutter::HorizontalGutter;
use measure::InlineRange;
use motion::ScrollMotion;
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};
pub(super) type Link = Rc<RefCell<Option<Weak<Inner>>>>;
const GUTTER: f32 = 10.;
#[component(hierarchy:root {body rail horizontal_rail})]
pub struct Surface<C: Widget + StyleExt + 'static> {
    #[child]
    pub root: Rect,
    #[child]
    pub body: Body<C>,
    #[child]
    pub rail: ScrollBarY,
    #[child]
    pub horizontal_rail: ScrollBarX,
}
#[derive(WidgetTrace)]
pub struct MessageScrollerViewport<C: Widget + StyleExt + 'static = MessageScrollerContent> {
    #[widget_trace]
    pub inner: Box<Surface<C>>,
    provider: Option<MessageScrollerProvider>,
    link: Link,
    _bindings: Bindings,
    configuration: Bindings,
    _data: data::Provider,
    _host: data::Provider,
    attributes: State<data::Attributes>,
    reading: data::Reading,
    geometry: GeometryHandle,
    visibility_geometry: Option<PresentationFrame>,
    position: StateCell<f32>,
    inline_range: StateCell<InlineRange>,
    hovered: StateCell<bool>,
    pointer: gfx_ui::interaction::PointerObserver,
    buttons: gfx_ui::interaction::PointerButtonObserver,
    scrolling: ScrollMotion,
    fade: BottomFade,
    gutter: HorizontalGutter,
    theme: Option<Theme>,
    held_request: Option<ScrollRequest>,
    last_content: Option<ElementId>,
    last_width: Option<f64>,
    preserve_prepend: bool,
}
struct Lifetime {
    link: Link,
    id: ElementId,
    motion: ScrollMotion,
}
impl Drop for Lifetime {
    fn drop(&mut self) {
        self.motion.retire();
        if let Some(inner) = self
            .link
            .borrow_mut()
            .take()
            .and_then(|weak| weak.upgrade())
        {
            MessageScrollerProvider(inner).clear_viewport(self.id);
        }
    }
}
fn build<C: Widget + StyleExt + 'static>(
    ctx: &mut BuildContext,
) -> gfx_ui::errors::Result<Box<MessageScrollerViewport<C>>> {
    ctx.construct(|ctx| {
        let mut inner = Surface::build(ctx)?;
        inner
            .root
            .display(Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .min_width(px(0.))
            .min_height(px(0.))
            .overflow_x(Overflow::Hidden)
            .overflow_y(Overflow::Scroll)
            .scrollbar_width(GUTTER)
            .clip_children(true)
            .semantic_role(SemanticRole::Region)
            .accessible_name("Messages")
            .color(Color::TRANSPARENT);
        let handle = inner.root.interaction_handle();
        handle.set_focus_target(true);
        handle.set_tab_stop(true);
        inner
            .rail
            .thickness(GUTTER)
            .show_endpoints(false)
            .min_thumb(20.);
        inner.rail.background.color(Color::TRANSPARENT);
        inner
            .horizontal_rail
            .thickness(GUTTER)
            .show_endpoints(false)
            .min_thumb(20.);
        inner.horizontal_rail.background.color(Color::TRANSPARENT);
        let geometry = inner.root.geometry_handle(ctx)?;
        let data = data::Provider::new(ctx, inner.root.as_ref())?;
        let attributes =
            State::new(data::Attributes::default().with("slot", "message-scroller-viewport"));
        data.bind(ctx, &attributes)?;
        let host = data::Provider::children_host(ctx, inner.body.inner.root.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let configuration = Bindings::default();
        configuration.attach(ctx, inner.id())?;
        let position = StateCell::new(0.);
        let output = position.clone();
        let watch = inner.rail.controller().watch_logical_offset(move |offset| {
            output.set_if_changed(offset);
        });
        bindings.on_retire(move || drop(watch));
        let horizontal = StateCell::new(0.);
        let output = horizontal.clone();
        let watch = inner
            .horizontal_rail
            .controller()
            .watch_logical_offset(move |offset| {
                output.set_if_changed(offset);
            });
        bindings.on_retire(move || drop(watch));
        let vertical = position.clone();
        let inline_range = StateCell::new(InlineRange::default());
        let range = inline_range.clone();
        inner.body.inner.root.translate(&bindings.cell(
            [
                horizontal.dependency(),
                vertical.dependency(),
                range.dependency(),
            ],
            move || {
                Affine::translate((
                    -f64::from(range.get_val().position(horizontal.get_val())),
                    -f64::from(vertical.get_val()),
                ))
            },
        ));
        let link = Rc::new(RefCell::new(None));
        let scrolling = ScrollMotion::new(ctx, inner.id(), inner.rail.controller(), link.clone())?;
        let lifetime = Lifetime {
            link: link.clone(),
            id: inner.id(),
            motion: scrolling.clone(),
        };
        ctx.on_unmount(inner.id(), move |_| {
            drop(lifetime);
            Ok(())
        })?;
        let hovered = StateCell::new(false);
        inner.rail.visible(&hovered);
        inner.horizontal_rail.visible(&hovered);
        let hover = hovered.clone();
        let root_id = inner.id();
        let pointer = ctx.pointer_observer(root_id, move |event| {
            hover.set_if_changed(event.is_within(root_id));
            Ok(())
        })?;
        let buttons = input::install(
            ctx,
            inner.root.as_mut(),
            inner.rail.as_mut(),
            inner.horizontal_rail.as_mut(),
            &link,
            &scrolling,
        )?;
        let reading = data::Reading::new(
            ctx,
            Rc::downgrade(&inner.root.get_base().get_redraw_signal()),
        );
        Ok(Box::new(MessageScrollerViewport {
            inner,
            provider: None,
            link,
            _bindings: bindings,
            configuration,
            _data: data,
            _host: host,
            attributes,
            reading,
            geometry,
            visibility_geometry: None,
            position,
            inline_range,
            hovered,
            pointer,
            buttons,
            scrolling,
            fade: BottomFade::default(),
            gutter: HorizontalGutter::default(),
            theme: None,
            held_request: None,
            last_content: None,
            last_width: None,
            preserve_prepend: true,
        }))
    })
}
fn before<C: Widget + StyleExt + 'static>(
    v: &mut MessageScrollerViewport<C>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.provider
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("MessageScrollerViewport requires a provider"))?
        .validate(ctx)?;
    v.pointer.set_enabled(visible);
    v.buttons.set_enabled(visible);
    if !visible {
        v.hovered.set_if_changed(false);
    }
    let root_visible = v.inner.before_compute_layout(ctx, visible)?;
    if root_visible {
        v.gutter.prepare(v.inner.root.as_mut(), ctx, visible)?;
    }
    Ok(root_visible)
}
fn hit<C: Widget + StyleExt + 'static>(
    v: &MessageScrollerViewport<C>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    if v.is_pending() {
        return Ok(false);
    }
    v.inner.hit_test(out, point, clip)
}
fn portal_hit<C: Widget + StyleExt + 'static>(
    v: &MessageScrollerViewport<C>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
) -> gfx_ui::errors::Result<bool> {
    if v.is_pending() {
        return Ok(false);
    }
    v.inner.hit_test_portals(out, point)
}
fn after<C: Widget + StyleExt + 'static>(
    v: &mut MessageScrollerViewport<C>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    measure::update(v, ctx)
}
fn scene<C: Widget + StyleExt + 'static>(
    v: &mut MessageScrollerViewport<C>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<SceneInfo> {
    if v.provider
        .as_ref()
        .is_some_and(|provider| provider.0.visibility_readers.get() > 0)
    {
        let frame = v
            .visibility_geometry
            .get_or_insert_with(PresentationFrame::default);
        ctx.capture_presentation(v.inner.id(), frame, |child| {
            v.inner.after_compute_layout(child)
        })
    } else {
        v.visibility_geometry = None;
        v.inner.after_compute_layout(ctx)
    }
}
fn render<C: Widget + StyleExt + 'static>(
    viewport: &mut MessageScrollerViewport<C>,
    ctx: &mut RenderCtx,
) -> Recording {
    if viewport.is_pending() {
        return Recording::Continue(());
    }
    let base = viewport.inner.root.get_base();
    let control = viewport.inner.rail.controller();
    let remaining = f64::from(control.max_offset()) - f64::from(control.logical_offset());
    viewport.fade.render(
        ctx,
        viewport.inner.id(),
        base.get_size(),
        base.world_transform(),
        remaining,
        |ctx| viewport.inner.render(ctx),
    )
}
fn portal_render<C: Widget + StyleExt + 'static>(
    viewport: &mut MessageScrollerViewport<C>,
    ctx: &mut RenderCtx,
) -> Recording {
    if viewport.is_pending() {
        return Recording::Continue(());
    }
    viewport.inner.render_portals(ctx)
}
native_alias!([<C:Widget+StyleExt+'static>] MessageScrollerViewport<C> => Surface<C>,build:build,before:before,hit:hit,scene:scene,after:after,portal_hit:portal_hit,render:render,portal_render:portal_render);
impl<C: Widget + StyleExt + 'static> MessageScrollerViewport<C> {
    fn is_pending(&self) -> bool {
        self.provider
            .as_ref()
            .is_some_and(|provider| provider.0.pending_default.get_val())
    }

    pub fn content_mut(&mut self) -> &mut C {
        self.inner.body.inner.content.as_mut()
    }
    pub fn content(&self) -> &C {
        self.inner.body.inner.content.as_ref()
    }
    pub fn position(&self) -> f32 {
        self.inner.rail.controller().logical_offset()
    }
    /// Horizontal position from inline start. This is negative while scrolling left in RTL.
    pub fn horizontal_position(&self) -> f32 {
        self.inline_range
            .get_val()
            .position(self.inner.horizontal_rail.controller().logical_offset())
    }
    /// Set the viewport and content flow direction. Caller-owned descendant layout and text
    /// retain their own native direction settings.
    pub fn inline_direction<'a>(
        &mut self,
        direction: impl Into<VarCellArg<'a, Direction>>,
    ) -> &mut Self {
        let direction = direction.into();
        let argument = || match direction {
            VarCellArg::Value(value) => VarCellArg::Value(value),
            VarCellArg::State(source) => VarCellArg::State(source),
        };
        self.inner.root.layout_direction(argument());
        self.inner.body.inner.root.layout_direction(argument());
        self.inner.body.inner.content.layout_direction(direction);
        self
    }
    pub fn client_size(&self) -> (f32, f32) {
        (
            self.inner.horizontal_rail.controller().viewport_extent(),
            self.inner.rail.controller().viewport_extent(),
        )
    }
    pub fn preserve_scroll_on_prepend(&mut self, preserve: bool) -> &mut Self {
        self.preserve_prepend = preserve;
        self
    }
    pub fn apply(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        provider: &MessageScrollerProvider,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_owner(self.id())?;
        provider.validate(ctx)?;
        let same_provider = self
            .provider
            .as_ref()
            .is_some_and(|current| Rc::ptr_eq(&current.0, &provider.0));
        let same_theme = self.theme.as_ref().is_some_and(|current| {
            Rc::ptr_eq(&current.tokens.get(), &theme.tokens.get())
                && Rc::ptr_eq(&current.motion.get(), &theme.motion.get())
        });
        if same_provider && same_theme {
            return Ok(());
        }
        // Provider identity governs scroll history, not visual configuration. A new live
        // Theme must be rebound even when the caller keeps the same transcript provider.
        if !same_provider {
            if let Some(old) = self.provider.take() {
                old.clear_viewport(self.id());
            }
            self.scrolling.cancel_movement();
            self.held_request = None;
            self.last_content = None;
            self.last_width = None;
            *self.link.borrow_mut() = Some(provider.downgrade());
        }
        self.configuration.clear();
        self.theme = Some(theme.clone());
        let animation = self.scrolling.clone();
        self.configuration.watch(&theme.motion, move |policy| {
            if policy.normalized() == gfx_ui::motion::MotionPolicy::Instant {
                animation
                    .finish_movement()
                    .expect("native scroll targets are finite and controller-clamped");
            }
        });
        let theme = theme.tokens.clone();
        let auto = provider.0.autoscrolling.clone();
        let thumb = self
            .configuration
            .cell([theme.dependency(), auto.dependency()], move || {
                if auto.get_val() {
                    Color::TRANSPARENT
                } else {
                    alpha(theme.get_val().muted_foreground, 0.5)
                }
            });
        self.inner.rail.thumb.color(&thumb);
        self.inner.horizontal_rail.thumb.color(&thumb);
        let edges = provider.0.edges.clone();
        let auto = provider.0.autoscrolling.clone();
        let pending = provider.0.pending_default.clone();
        let semantics = self.inner.root.semantics_handle();
        let viewport_input = self.inner.root.interaction_handle();
        let transcript_input = self.inner.body.inner.root.interaction_handle();
        let rail_input = self.inner.rail.interaction_handle();
        let horizontal_input = self.inner.horizontal_rail.interaction_handle();
        self.configuration.watch(&pending, move |pending| {
            // Keep geometry live for the first scroll. The private frame gates descendants'
            // native focus without changing their own authored tab stops or availability.
            semantics.set_excluded(pending);
            viewport_input.set_focus_target(!pending);
            transcript_input.set_enabled(!pending);
            rail_input.set_enabled(!pending);
            horizontal_input.set_enabled(!pending);
        });
        let flags = self.configuration.cell(
            [edges.dependency(), auto.dependency(), pending.dependency()],
            move || (edges.get_val(), auto.get_val(), pending.get_val()),
        );
        let attributes = self.attributes.clone();
        self.configuration
            .watch(flags.as_state(), move |(edges, auto, pending)| {
                let mut attrs =
                    data::Attributes::default().with("slot", "message-scroller-viewport");
                let value = match (edges.start, edges.end) {
                    (true, true) => Some("start end"),
                    (true, false) => Some("start"),
                    (false, true) => Some("end"),
                    _ => None,
                };
                if let Some(value) = value {
                    attrs = attrs.with("scrollable", value);
                }
                if auto {
                    attrs = attrs.with("autoscrolling", "");
                }
                if pending {
                    attrs = attrs.with("pending-scroll", "");
                }
                attributes.set_if_changed(attrs);
            });
        self.provider = Some(provider.clone());
        self.inner.root.get_base().request_redraw();
        Ok(())
    }
    fn apply_request(
        &mut self,
        request: ScrollRequest,
        provider: &MessageScrollerProvider,
    ) -> anyhow::Result<bool> {
        let control = self.inner.rail.controller();
        let current = control.logical_offset();
        let target = match request.target {
            Target::Start => 0.,
            Target::End => control.max_offset(),
            Target::Position(value) => value.clamp(0., f64::from(control.max_offset())) as f32,
        };
        if (f64::from(target) - f64::from(current)).abs() <= SCROLL_POSITION_EPSILON {
            self.scrolling.cancel_movement();
            return control.set_offset(target);
        }
        if request.mark_autoscrolling {
            provider.0.autoscrolling.set_if_changed(true);
            self.scrolling.mark_autoscrolling()?;
        }
        if request.behavior == Behavior::Smooth
            && self
                .theme
                .as_ref()
                .unwrap()
                .motion
                .get_val()
                .duration()
                .is_some()
        {
            self.scrolling.scroll(current, target)?;
            Ok(false)
        } else {
            self.scrolling.cancel_movement();
            control.set_offset(target)
        }
    }
}

#[cfg(test)]
mod tests;
