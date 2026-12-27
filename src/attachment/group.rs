//! Retained horizontal scrolling: native content stays mounted while its view transform moves.
mod fade;
mod outline;
mod presentation;
mod snap;

use super::context::{Kind, Part};
use crate::{
    bindings::Bindings,
    data,
    focus_outline::fit_css_rect,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    native_alias::native_alias,
    scroll_fade::View as FadeView,
    theme::Theme,
};
use fade::GroupFade;
use gfx_ui::{
    Color,
    build::{BuildContext, Recording, RecordingResultExt, RenderCtx, SceneInfo, Widget},
    elements::{ChildPaintPhase, DynChildren, Empty},
    ids::ElementId,
    interaction::component_event::HorizontalScrollDirection,
    layout::StyleExt,
    lib::{
        peniko::kurbo::{Affine, Rect},
        taffy::Display,
    },
    macros::{WidgetTrace, component},
    prelude::*,
    props::BorderRadius,
    scene::scene_ctx::{PresentationFrame, SceneCtx},
    var::{State, VarCellArg},
};
use outline::GroupOutline;
use presentation::{InlineSpace, overflow_end};
use snap::{Area, Geometry, Scroll};
use std::{cell::RefCell, rc::Rc};

const WHEEL_PIXELS: f32 = 40.;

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
    fade: GroupFade,
    outline: GroupOutline,
    paint_bounds: Rect,
    selected_children: Vec<ElementId>,
    selector_revision: Option<(u64, u64, u64)>,
    measured: Geometry,
    presentation: Rc<RefCell<PresentationFrame>>,
    overflow_stack: Vec<ElementId>,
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

        let viewport = inner.id();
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
                if model.apply_wheel(&mut e.build_context()?, viewport, requested)? {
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
        let model = scroll.clone();
        inner.root.on_scroll_by(ctx, move |e| {
            let (x, _) = e.remaining_delta();
            let requested = model.relative_to(x);
            if x != 0. && requested.is_finite() {
                model.snap_to(requested);
                e.consume_delta(x, 0.);
                e.request_redraw();
            }
            Ok(())
        });
        let model = scroll.clone();
        ctx.on_horizontal_scroll_key(inner.id(), move |e| {
            if model.maximum() <= 0. {
                return Ok(false);
            }
            if model.key_step(e.event.direction == HorizontalScrollDirection::Right) {
                e.request_redraw();
            }
            Ok(true)
        })?;
        let frame = inner.frame.id();
        let content = inner.content.id();
        let presentation = Rc::new(RefCell::new(PresentationFrame::default()));
        let focus_presentation = presentation.clone();
        let model = scroll.clone();
        // Focus transfers can complete in a frame without layout. Use the actual target
        // event and the committed scrollport, rather than waiting for another measurement.
        ctx.observe_descendant_focus(viewport, move |e| {
            let target = e.event.id;
            if !e.is_layout_descendant(target, content) {
                return Ok(());
            }
            let Some(bounds) = focus_presentation
                .borrow()
                .border_bounds_in(target, content)
            else {
                return Ok(());
            };
            let viewport_layout = e.taffy_layout(viewport)?;
            let inline = InlineSpace {
                left: viewport_layout.border.left,
                right: viewport_layout.size.width - viewport_layout.border.right,
                origin: e.taffy_layout(frame)?.location.x + e.taffy_layout(content)?.location.x,
                rtl: model.is_rtl(),
            };
            if inline
                .span(bounds)
                .is_some_and(|(start, end)| model.reveal_focus(start, end, inline.width()))
            {
                e.request_redraw();
            }
            Ok(())
        })?;
        let outline = GroupOutline::new(ctx, inner.root.as_mut())?;
        Ok(Box::new(AttachmentGroup {
            inner,
            part,
            data,
            _source_hosts: source_hosts,
            reading,
            direction,
            scroll,
            fade: GroupFade::default(),
            outline,
            paint_bounds: Rect::ZERO,
            selected_children: Vec::new(),
            selector_revision: None,
            measured: Geometry::default(),
            presentation,
            overflow_stack: Vec::new(),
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
    // The Group recipe applies flex-none to the same direct source children that
    // provide snap areas. Preserve live authored flex values under the scoped rule.
    ctx.tree
        .set_owned_inflexible_children(v.inner.content.id(), v.selected_children.iter().copied())?;
    v.selector_revision = Some(revision);
    Ok(layout_changed)
}

fn after(v: &mut AttachmentGroup, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let viewport_node = ctx.tree.node(v.inner.root.id())?;
    if !viewport_node.is_visible() {
        return Ok(false);
    }
    let viewport = viewport_node.layout();
    let border = viewport.border;
    v.outline.minimum_border = border
        .left
        .min(border.right)
        .min(border.top)
        .min(border.bottom);
    let (parent_x, parent_y) = v.inner.root.get_base().get_parent_pos();
    let origin = (
        f64::from(parent_x) + f64::from(viewport.location.x),
        f64::from(parent_y) + f64::from(viewport.location.y),
    );
    // Chromium snaps the painted mask and outline to one box. Keeping the mask
    // unsnapped masked part of the bottom stroke and let paint leak above the top.
    v.paint_bounds = fit_css_rect(
        Rect::new(
            0.,
            0.,
            viewport.size.width.into(),
            viewport.size.height.into(),
        ),
        origin,
    );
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
    let inline = InlineSpace {
        origin,
        left,
        right,
        rtl,
    };
    let content_id = v.inner.content.id();
    let presented = v.presentation.borrow();
    let visual_end = overflow_end(
        &presented,
        ctx.tree,
        content_id,
        &inline,
        &mut v.overflow_stack,
    )?;
    let layout_end = content_start + content.scrollable_overflow_rect.right();
    v.measured.direction = direction;
    v.measured.maximum = (layout_end.max(visual_end) + end_padding - scrollport).max(0.);
    v.measured.areas.clear();
    for &id in &v.selected_children {
        // A display-none slot has a zero layout placeholder but no CSS snap area.
        if !ctx.tree.node(id)?.is_visible() {
            continue;
        }
        if let Some((start, end)) = presented
            .border_bounds_in(id, content_id)
            .and_then(|bounds| inline.span(bounds))
        {
            v.measured
                .areas
                .push(Area::new(id, start, end - start, scrollport));
        }
    }
    drop(presented);
    let old = v.scroll.offset.get_val();
    v.fade
        .update_range(v.scroll.maximum(), old, v.measured.maximum);
    v.scroll.update_geometry(&mut v.measured);
    let id = v.inner.root.id();
    let fallback = v.scroll.maximum() > 0. && !ctx.has_sequential_focus_descendant(id);
    let interaction = v.inner.root.interaction_handle();
    interaction.set_tab_stop(fallback);
    interaction.set_focus_target(fallback || ctx.focused_element() == Some(id));
    Ok(old != v.scroll.offset.get_val())
}

fn scene(v: &mut AttachmentGroup, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<SceneInfo> {
    ctx.capture_presentation(v.inner.id(), &mut v.presentation.borrow_mut(), |child| {
        v.inner.after_compute_layout(child)
    })
}

fn hit(
    v: &AttachmentGroup,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(out, p, clip)
}

fn render(v: &mut AttachmentGroup, ctx: &mut RenderCtx) -> Recording {
    let viewport = v.inner.root.get_base();
    let (start, end) = v.fade.physical_edges(
        v.scroll.offset.get_val(),
        v.scroll.maximum(),
        v.scroll.is_rtl(),
    );
    let radius = v
        .inner
        .root
        .surface()
        .resolved_border_radius()
        .recording()?;
    let focused = v.outline.is_focused();
    let view = FadeView {
        size: (
            v.paint_bounds.width() as f32,
            v.paint_bounds.height() as f32,
        ),
        transform: viewport.world_transform()
            * Affine::translate((v.paint_bounds.x0, v.paint_bounds.y0)),
        border_clip: (focused || radius != BorderRadius::default()).then_some(radius),
        vertical: false,
        start,
        end,
    };
    let id = v.inner.id();
    let (size, transform) = (view.size, view.transform);
    v.fade.mask.render(ctx, id, view, |ctx| {
        if !focused {
            return v.inner.render(ctx);
        }
        let GroupSurface {
            root,
            frame,
            content,
            ..
        } = v.inner.as_mut();
        root.render_interleaved_children(
            ctx,
            |ctx, phase| {
                if phase == ChildPaintPhase::BeforeDecoration {
                    ctx.render_widget(frame.as_mut())?;
                }
                content.render_child_paint_phase(ctx, phase)
            },
            |ctx, _| v.outline.render(ctx, id, size, transform, radius),
        )
    })
}

native_alias!([] AttachmentGroup=>GroupSurface,build:build,before:before,hit:hit,scene:scene,after:after,render:render);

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

    /// Apply a live theme to the group's own keyboard focus outline.
    pub fn configure_with_theme(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.configure(ctx)?;
        self.outline.set_theme(theme);
        Ok(())
    }

    /// Move the keyboard-visible outline in logical pixels. Negative values inset it.
    pub fn focus_outline_offset<'a>(
        &mut self,
        offset: impl Into<VarCellArg<'a, f32>>,
    ) -> &mut Self {
        self.outline.set_offset(offset.into());
        self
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
        self.scroll.snap_to(offset);
        Ok(())
    }
}
