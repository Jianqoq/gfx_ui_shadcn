//! Retained horizontal scrolling: native content stays mounted while its view transform moves.
mod snap;

use super::context::{Kind, Part};
use crate::{
    bindings::Bindings,
    data,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    native_alias::native_alias,
};
use gfx_ui::{
    Color,
    build::{BuildContext, FrameCallbackTrigger, Widget},
    elements::{DynChildren, Empty},
    ids::ElementId,
    input::{ElementState, Key, NamedKey},
    layout::{LayoutTree, StyleExt},
    lib::{peniko::kurbo::Affine, taffy::Display},
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
    var::State,
};
use snap::{Area, Geometry, Scroll};
use std::{rc::Rc, time::Duration};

const WHEEL_PIXELS: f32 = 40.;
// The SDK reports wheel deltas, without a native gesture-end event. One owner-scoped
// deferred callback coalesces a burst without running a timer or polling in idle frames.
const WHEEL_SETTLE: Duration = Duration::from_millis(120);

#[doc(hidden)]
#[component(hierarchy:root {frame {content}})]
pub struct GroupSurface {
    #[child]
    pub root: DynChildren,
    #[child]
    #[view_transform]
    pub frame: Empty,
    #[child]
    pub content: DynChildren,
}

#[derive(WidgetTrace)]
pub struct AttachmentGroup {
    #[widget_trace]
    pub inner: Box<GroupSurface>,
    part: Part,
    data: data::Provider,
    _source_hosts: [data::Provider; 2],
    reading: data::Reading,
    direction: LayoutDirectionReading,
    scroll: Rc<Scroll>,
    wheel_end: FrameCallbackTrigger,
    selected_children: Vec<ElementId>,
    selector_revision: Option<(u64, u64, u64)>,
    measured: Geometry,
}

fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<AttachmentGroup>> {
    ctx.construct(|ctx| {
        let mut inner = GroupSurface::build(ctx)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let part = Part::new(ctx, inner.root.as_ref(), Kind::Group)?;
        let reading = data::Reading::new(
            ctx,
            Rc::downgrade(&inner.root.get_base().get_redraw_signal()),
        );
        let data = data::Provider::new(ctx, inner.root.as_ref())?;
        let source_hosts = [
            data::Provider::children_host(ctx, inner.frame.as_ref())?,
            data::Provider::children_host(ctx, inner.content.as_ref())?,
        ];
        let direction = use_layout_direction(ctx, inner.root.as_ref())?;
        let flow = direction.source();
        inner
            .content
            .layout_direction(&bindings.cell([flow.dependency()], {
                let flow = flow.clone();
                move || flow.get_val().unwrap_or_default()
            }));
        let scroll = Rc::new(Scroll::default());
        let offset = scroll.offset.clone();
        inner.frame.translate(&bindings.cell(
            [offset.dependency(), flow.dependency()],
            move || {
                let sign = if flow.get_val().unwrap_or_default().is_rtl() {
                    1.
                } else {
                    -1.
                };
                Affine::translate((sign * f64::from(offset.get_val()), 0.))
            },
        ));

        let weak = Rc::downgrade(&scroll);
        let wheel_end = ctx.frame_callback(inner.id(), move || {
            if let Some(scroll) = weak.upgrade() {
                scroll.snap_to(scroll.offset.get_val());
            }
            Ok(())
        })?;
        let end = wheel_end.clone();
        let model = scroll.clone();
        inner.root.on_wheel(ctx, move |e| {
            if e.event.modifiers.control_key() {
                return Ok(());
            }
            let (x, y) = e.remaining_delta();
            let shift_vertical = e.event.modifiers.shift_key() && x == 0.;
            let delta = if shift_vertical { y } else { x };
            let requested = model.relative_to(delta * WHEEL_PIXELS);
            if delta != 0. && requested.is_finite() {
                if model.preview(requested) {
                    end.request_after(WHEEL_SETTLE);
                    e.request_redraw();
                }
                // The source contains horizontal overscroll at both edges.
                if shift_vertical {
                    e.consume_delta(0., y);
                } else {
                    e.consume_delta(x, 0.);
                }
            }
            Ok(())
        });
        let end = wheel_end.clone();
        let model = scroll.clone();
        inner.root.on_scroll_by(ctx, move |e| {
            let (x, _) = e.remaining_delta();
            let requested = model.relative_to(x);
            if x != 0. && requested.is_finite() {
                end.cancel();
                model.snap_to(requested);
                e.consume_delta(x, 0.);
                e.request_redraw();
            }
            Ok(())
        });
        let end = wheel_end.clone();
        let model = scroll.clone();
        inner.root.on_keyboard_input(ctx, move |e, mods| {
            if e.event.state != ElementState::Pressed
                || mods.control_key()
                || mods.alt_key()
                || mods.super_key()
            {
                return Ok(());
            }
            let right = match e.event.logical_key {
                Key::Named(NamedKey::ArrowRight) => true,
                Key::Named(NamedKey::ArrowLeft) => false,
                _ => return Ok(()),
            };
            end.cancel();
            if model.key_step(right) {
                e.request_redraw();
            }
            Ok(())
        });
        let viewport = inner.id();
        let frame = inner.frame.id();
        let content = inner.content.id();
        let model = scroll.clone();
        let end = wheel_end.clone();
        // Focus transfers can complete in a frame without layout. Use the actual target
        // event and the committed scrollport, rather than waiting for another measurement.
        ctx.observe_descendant_focus(viewport, move |e| {
            let target = e.event.id;
            let span = focus_span(e.build_context()?.tree, target, content);
            let Some((x, width)) = span else {
                return Ok(());
            };
            let viewport_layout = e.taffy_layout(viewport)?;
            let left = viewport_layout.border.left;
            let right = viewport_layout.size.width - viewport_layout.border.right;
            let origin = e.taffy_layout(frame)?.location.x + e.taffy_layout(content)?.location.x;
            let physical = origin + x;
            let start = if model.is_rtl() {
                right - physical - width
            } else {
                physical - left
            };
            if model.reveal_focus(start, start + width, right - left) {
                end.cancel();
                e.request_redraw();
            }
            Ok(())
        })?;
        Ok(Box::new(AttachmentGroup {
            inner,
            part,
            data,
            _source_hosts: source_hosts,
            reading,
            direction,
            scroll,
            wheel_end,
            selected_children: Vec::new(),
            selector_revision: None,
            measured: Geometry::default(),
        }))
    })
}

fn before(
    v: &mut AttachmentGroup,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.part.prepare(ctx)?;
    v.direction.prepare(ctx)?;
    let layout_changed = v.inner.before_compute_layout(ctx, visible)?;
    let revision = (
        ctx.tree.structure_generation(),
        v.reading.revision(),
        v.reading.presence_revision(),
    );
    if v.selector_revision == Some(revision) {
        return Ok(layout_changed);
    }
    v.selected_children.clear();
    let content = ctx.tree.node(v.inner.content.id())?;
    for child in content.child_ids() {
        if v.reading.matches(ctx, child, "slot", "attachment")
            && v.reading.source_parent(ctx, child)? == Some(v.inner.root.id())
        {
            v.selected_children.push(child);
        }
    }
    v.selector_revision = Some(revision);
    Ok(layout_changed)
}

fn after(v: &mut AttachmentGroup, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let viewport_node = ctx.tree.node(v.inner.root.id())?;
    if !viewport_node.is_visible() {
        return Ok(false);
    }
    let viewport = viewport_node.layout();
    let frame = ctx.tree.layout(v.inner.frame.id())?;
    let content_node = ctx.tree.node(v.inner.content.id())?;
    let content = content_node.layout();
    let direction = content_node.style().direction;
    let rtl = direction.is_rtl();
    let origin = frame.location.x + content.location.x;
    let left = viewport.border.left;
    let right = viewport.size.width - viewport.border.right;
    let scrollport = (right - left).max(0.);
    // Taffy's horizontal overflow extent is measured from inline start in both directions.
    // Child layout positions are physical, so only the scrollport and start edge are mirrored.
    let (content_start, end_padding) = if rtl {
        (
            right - (origin + content.size.width - content.border.right),
            viewport.padding.left,
        )
    } else {
        (origin + content.border.left - left, viewport.padding.right)
    };
    let maximum = content_start + content.scrollable_overflow_rect.right + end_padding - scrollport;
    v.measured.direction = direction;
    v.measured.maximum = maximum.max(0.);
    v.measured.areas.clear();
    for &id in &v.selected_children {
        let item = ctx.tree.node(id)?;
        if !item.is_visible() {
            continue;
        }
        let layout = item.layout();
        let physical = origin + layout.location.x;
        let start = if rtl {
            right - physical - layout.size.width
        } else {
            physical - left
        };
        v.measured
            .areas
            .push(Area::new(id, start, layout.size.width, scrollport));
    }
    let old = v.scroll.offset.get_val();
    if v.scroll.update_geometry(&mut v.measured) {
        v.wheel_end.cancel();
    }
    let id = v.inner.root.id();
    let fallback = v.scroll.maximum() > 0. && !ctx.has_sequential_focus_descendant(id);
    let interaction = v.inner.root.interaction_handle();
    interaction.set_tab_stop(fallback);
    interaction.set_focus_target(fallback || ctx.focused_element() == Some(id));
    Ok(old != v.scroll.offset.get_val())
}

// Read committed content-space bounds. An independently projected surface is outside
// the owner's scrolling viewport even when its native event ancestry remains attached.
fn focus_span(tree: &LayoutTree, target: ElementId, content: ElementId) -> Option<(f32, f32)> {
    let target = tree.node(target).ok()?;
    let width = target.layout().size.width;
    let mut x = 0.;
    for ancestor in target.ancestors() {
        if ancestor.id() == content {
            return Some((x, width));
        }
        if !ancestor.is_visible() || tree.is_window_layout_root(ancestor.id()) {
            break;
        }
        x += ancestor.layout().location.x;
    }
    None
}

fn hit(
    v: &AttachmentGroup,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(out, p, clip)
}

native_alias!([] AttachmentGroup=>GroupSurface,build:build,before:before,hit:hit,after:after);

impl AttachmentGroup {
    pub fn configure(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.part.validate(ctx)?;
        self.data.bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "attachment-group")),
        )?;
        self.inner
            .root
            .display(Display::Block)
            .min_width(px(0.))
            .pad_top(px(4.))
            .pad_bottom(px(4.))
            .clip_children(true);
        self.inner.root.surface_mut().color(Color::TRANSPARENT);
        self.inner.frame.display(Display::Block).width(pct(100.));
        self.inner
            .content
            .display(flex())
            .min_width(px(0.))
            .width(pct(100.))
            .gap(px(12.))
            .align_items(align_stretch());
        self.inner.content.surface_mut().color(Color::TRANSPARENT);
        Ok(())
    }

    /// Distance from the inline start, in logical pixels, including in RTL layouts.
    pub fn scroll_offset(&self) -> f32 {
        self.scroll.offset.get_val()
    }

    pub fn max_scroll_offset(&self) -> f32 {
        self.scroll.maximum()
    }

    /// Go to the eligible position nearest to the requested displacement from the inline start.
    pub fn scroll_to(&self, offset: f32) -> anyhow::Result<()> {
        anyhow::ensure!(offset.is_finite(), "AttachmentGroup offset must be finite");
        self.wheel_end.cancel();
        self.scroll.snap_to(offset);
        Ok(())
    }
}
