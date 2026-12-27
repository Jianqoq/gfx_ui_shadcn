//! Real native measurements. Natural transcript geometry excludes generated tail space;
//! physical overflow is read only after that space has participated in ordinary layout.
use super::visibility::{ClipProjection, Observed};
use super::*;
use crate::message_scroller::{
    Change,
    geometry::{BlockPadding, Layout, Row},
};
use gfx_ui::lib::{
    peniko::kurbo::{Rect as Bounds, Vec2},
    taffy::style::CompactLength,
};

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct InlineRange {
    direction: Direction,
    origin: f32,
}
impl InlineRange {
    fn new(direction: Direction, maximum: f32) -> Self {
        let origin = if direction.is_rtl() { maximum } else { 0. };
        Self { direction, origin }
    }

    pub(super) fn position(self, physical: f32) -> f32 {
        physical - self.origin
    }

    fn restore(self, previous: Self, physical: f32) -> f32 {
        // CSS scrollLeft stays measured from inline start across a resize. A direction change
        // sends the previous signed value outside the new range, so it clamps to the new start.
        let position = if self.direction == previous.direction {
            previous.position(physical)
        } else {
            0.
        };
        self.origin + position
    }
}

fn contains(ctx: &BuildContext, parent: ElementId, child: ElementId) -> anyhow::Result<bool> {
    Ok(ctx
        .tree
        .node(child)?
        .ancestors()
        .any(|node| node.id() == parent))
}
fn row<C: Widget + StyleExt + 'static>(
    v: &MessageScrollerViewport<C>,
    ctx: &BuildContext,
    id: ElementId,
    source: Option<&GeometryHandle>,
    viewport_inverse: Affine,
    block_offset: f64,
) -> anyhow::Result<(Row<ElementId>, Option<Bounds>)> {
    let bounds = source
        .map(|source| source.snapshot(ctx.tree))
        .transpose()?
        .flatten()
        .map(|geometry| {
            (viewport_inverse * geometry.transform).transform_rect_bbox(geometry.border_box)
        });
    let (top, height) = if let Some(rect) = bounds {
        (rect.y0 + block_offset, rect.height())
    } else if !ctx.tree.node(id)?.is_visible() {
        // DOM display:none has an empty world rect, but remains a direct child.
        (
            (viewport_inverse * gfx_ui::lib::peniko::kurbo::Point::ZERO).y + block_offset,
            0.,
        )
    } else {
        // Unwrapped native children are ordinary Source elements too. Item wrappers opt in
        // to full transformed geometry; this fallback uses their existing computed layout.
        let mut top = 0.;
        for node in ctx.tree.node(id)?.ancestors() {
            if node.id() == v.id() {
                break;
            }
            top += f64::from(node.layout().location.y);
        }
        (top, f64::from(ctx.tree.layout(id)?.size.height))
    };
    Ok((
        Row {
            key: id,
            message_id: v.reading.value(ctx, id, "message-id"),
            scroll_anchor: v.reading.matches(ctx, id, "scroll-anchor", "true"),
            top,
            height,
        },
        bounds,
    ))
}
fn same_children(a: &Layout<ElementId>, b: &Layout<ElementId>) -> bool {
    a.rows.len() == b.rows.len() && a.rows.iter().zip(&b.rows).all(|(a, b)| a.key == b.key)
}
fn same_natural_geometry(a: &Layout<ElementId>, b: &Layout<ElementId>) -> bool {
    a.viewport_height == b.viewport_height
        && a.padding == b.padding
        && a.row_gap == b.row_gap
        && a.rows
            .iter()
            .zip(&b.rows)
            .all(|(a, b)| a.top == b.top && a.height == b.height)
}
pub(super) fn update<C: Widget + StyleExt + 'static>(
    v: &mut MessageScrollerViewport<C>,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<bool> {
    let provider = v.provider.as_ref().unwrap().clone();
    {
        let build = ctx.build_context();
        provider.validate(&build)?;
        if !provider.can_publish(&build)? {
            return Ok(false);
        }
        provider.commit_registrations(&build)?;
    }
    let Some(content) = provider.0.content.get().filter(|id| ctx.tree.has_node(*id)) else {
        provider.clear_viewport(v.id());
        return Ok(false);
    };
    if !contains(&ctx.build_context(), v.id(), content)? {
        return Ok(false);
    }
    let Some(viewport) = v.geometry.snapshot(ctx.tree)? else {
        return Ok(false);
    };
    let node = ctx.tree.node(v.id())?;
    let direction = node.style().direction;
    let root = *node.layout();
    if !v.gutter.resolve(v.inner.root.as_mut(), root, ctx) {
        return Ok(false);
    }
    let Some(inverse) = v.inner.root.get_base().inverse_world_transform() else {
        return Ok(false);
    };
    let outer = viewport.padding_box;
    let gutter = f64::from(root.scrollbar_size.width).min(outer.width());
    let width = outer.width() - gutter;
    let height = (outer.height() - f64::from(root.scrollbar_size.height)).max(0.);
    let left = outer.x0 + if direction.is_rtl() { gutter } else { 0. };
    let rect = Bounds::new(left, outer.y0, left + width, outer.y0 + height);
    v.inner.body.clip.set(Some(ClientClip {
        rect,
        transform: viewport.transform,
        inverse,
    }));
    let vertical = v.inner.rail.controller();
    let horizontal = v.inner.horizontal_rail.controller();
    let before = (horizontal.logical_offset(), vertical.logical_offset());
    let rendered = Vec2::new(
        f64::from(v.inline_range.get_val().position(before.0)),
        f64::from(v.position.get_val()),
    );
    let old_position = provider
        .0
        .model
        .borrow()
        .layout()
        .map(|layout| layout.scroll_top);
    let scroll_height = (f64::from(root.scrollable_overflow_rect.bottom() - root.border.top))
        .ceil()
        .max(height);
    let content_layout = *ctx.tree.layout(content)?;
    let padding = BlockPadding {
        start: content_layout.padding.top.into(),
        end: content_layout.padding.bottom.into(),
    };
    let gap = ctx.tree.node(content)?.style().gap.height.into_raw();
    let row_gap = if gap.tag() == CompactLength::LENGTH_TAG {
        f64::from(gap.value())
    } else if gap.tag() == CompactLength::PERCENT_TAG {
        f64::from(gap.value()) * f64::from(content_layout.size.height)
    } else {
        return Err(anyhow::anyhow!("opaque calc gap needs its native owner resolver").into());
    };
    let (rows, targets, observed) = {
        let build = ctx.build_context();
        let geometries = provider.0.geometries.borrow();
        let content_node = build.tree.node(content)?;
        let children = content_node.child_ids();
        let capacity = children.size_hint().0;
        let mut rows = Vec::with_capacity(capacity);
        let projection = v
            .visibility_geometry
            .as_ref()
            .filter(|_| provider.0.visibility_readers.get() > 0)
            .map(|frame| ClipProjection {
                frame,
                viewport: v.id(),
                to_window: viewport.transform,
                to_viewport: inverse,
            });
        let mut observed = projection.as_ref().map(|_| Observed::new(capacity));
        let direct_clips: Vec<_> = projection.as_ref().map_or_else(Vec::new, |projection| {
            projection.clips(content_node.ancestors()).collect()
        });
        for id in children {
            if Some(id) != provider.0.spacer.get() && v.reading.is_mounted(&build, id) {
                let (item, bounds) = row(v, &build, id, geometries.get(&id), inverse, rendered.y)?;
                rows.push(item);
                if let (Some(observed), Some(projection)) = (&mut observed, &projection) {
                    let clipped = projection.bounds(id, bounds, direct_clips.iter().copied());
                    observed.record(id, bounds, clipped, rendered);
                }
            }
        }
        // Commands already resolve direct rows through Layout. Only nested registered
        // targets need a second table, so ordinary transcript rows are measured once.
        let mut targets = std::collections::HashMap::new();
        for (&id, source) in geometries.iter() {
            let Ok(node) = build.tree.node(id) else {
                continue;
            };
            if id != content
                && !node.parent().is_some_and(|parent| parent.id() == content)
                && node.ancestors().any(|ancestor| ancestor.id() == content)
                && v.reading.is_mounted(&build, id)
            {
                let (item, bounds) = row(v, &build, id, Some(source), inverse, rendered.y)?;
                targets.insert(id, item);
                if let (Some(observed), Some(projection)) = (&mut observed, &projection) {
                    let clips = projection.clips(node.ancestors().skip(1));
                    let clipped = projection.bounds(id, bounds, clips);
                    observed.record(id, bounds, clipped, rendered);
                }
            }
        }
        (rows, targets, observed)
    };
    *provider.0.targets.borrow_mut() = targets;
    let scroll_width = width + f64::from(root.scroll_width());
    let client = (width as f32, height as f32);
    let scroll = (scroll_width as f32, scroll_height as f32);
    let metrics_changed = (horizontal.viewport_extent(), vertical.viewport_extent()) != client
        || (horizontal.content_extent(), vertical.content_extent()) != scroll;
    // Both rails exclude the opposite gutter. Their physical drag and offset coordinates stay
    // on the same axes when the content starts from the opposite inline edge.
    let vertical_width = if direction.is_rtl() {
        gutter
    } else {
        outer.width()
    };
    let vertical_placed = v
        .inner
        .rail
        .set_rail_origin((outer.x0 as f32, outer.y0 as f32))?;
    let horizontal_placed = v
        .inner
        .horizontal_rail
        .set_rail_origin((left as f32, outer.y0 as f32))?;
    v.inner
        .rail
        .set_metrics(client, scroll, Some((vertical_width as f32, client.1)))?;
    v.inner
        .horizontal_rail
        .set_metrics(client, scroll, Some((client.0, outer.height() as f32)))?;
    let previous = v.inline_range.get_val();
    let inline = InlineRange::new(direction, horizontal.max_offset());
    if inline != previous {
        horizontal.set_offset(inline.restore(previous, before.0))?;
        v.inline_range.set(inline);
    }
    let layout = Layout {
        viewport_height: height,
        scroll_height,
        scroll_top: f64::from(v.inner.rail.controller().logical_offset()),
        padding,
        spacer_mounted: provider
            .0
            .spacer
            .get()
            .is_some_and(|id| ctx.tree.has_node(id)),
        row_gap,
        rows,
    };
    layout.validate()?;
    let kind = {
        let model = provider.0.model.borrow();
        match model.layout() {
            None => Some(Change::Content),
            Some(previous)
                if v.last_content != Some(content) || !same_children(previous, &layout) =>
            {
                Some(Change::Content)
            }
            Some(previous)
                if v.last_width != Some(width) || !same_natural_geometry(previous, &layout) =>
            {
                Some(Change::Resize)
            }
            _ => None,
        }
    };
    if provider.0.active_viewport.replace(Some(v.id())) != Some(v.id()) {
        provider.0.observer.take();
    }
    let request = {
        let targets = provider.0.targets.borrow();
        let mut model = provider.0.model.borrow_mut();
        let generated = if let Some(kind) = kind {
            model.reconcile(layout, kind, v.preserve_prepend, |key| {
                targets.get(key).cloned()
            })?
        } else {
            model.observe_layout(layout)?;
            None
        };
        model
            .flush_pending(|key| targets.get(key).cloned())?
            .or(generated)
    };
    v.last_content = Some(content);
    v.last_width = Some(width);
    let request = request
        .or_else(|| v.held_request.take())
        .or_else(|| provider.0.requested.take());
    let tail = provider.0.model.borrow().tail_height() as f32;
    let changed = provider.0.tail.get_val() != (tail, row_gap as f32);
    provider.0.tail.set_if_changed((tail, row_gap as f32));
    if changed {
        v.held_request = request;
        ctx.request_redraw();
        return Ok(false);
    }
    let has_request = request.is_some();
    if let Some(request) = request {
        v.apply_request(request, &provider)?;
    }
    let current = v.inner.rail.controller().logical_offset();
    if has_request || old_position != Some(f64::from(current)) {
        provider.0.model.borrow_mut().sync_scroll(
            f64::from(current),
            scroll_height,
            provider.0.autoscrolling.get_val(),
        )?;
    }
    let visibility = observed
        .filter(|_| provider.0.visibility_readers.get() > 0)
        .map(|observed| {
            let model = provider.0.model.borrow();
            let horizontal = inline.position(horizontal.logical_offset());
            observed.project(
                &model,
                provider.0.observer.borrow_mut().get_or_insert_default(),
                rect,
                f64::from(horizontal),
            )
        });
    provider.publish_viewport(visibility);
    Ok(metrics_changed
        || vertical_placed
        || horizontal_placed
        || inline != previous
        || before != (horizontal.logical_offset(), current)
        || v.position.get_val() != before.1)
}
