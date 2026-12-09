//! Reveal the committed focus target using real geometry from the scrollport's scene.
use crate::scroll_area::ScrollAreaContext;
use gfx_ui::{
    build::{BuildContext, SceneInfo},
    ids::ElementId,
    interaction::component_event::FocusOrigin,
    layout::LayoutTree,
    lib::{
        peniko::kurbo::{Affine, Rect},
        taffy::Overflow,
    },
    scene::scene_ctx::{PresentationFrame, SceneCtx},
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

pub(super) struct Reveal {
    pending: Rc<Cell<Option<ElementId>>>,
    enabled: StateCell<bool>,
    geometry: Option<(Rect, Rect)>,
}

impl Reveal {
    pub(super) fn install(
        ctx: &mut BuildContext,
        viewport: ElementId,
        enabled: &StateCell<bool>,
    ) -> anyhow::Result<Self> {
        let pending = Rc::new(Cell::new(None));
        let next = pending.clone();
        let active = enabled.clone();
        ctx.observe_descendant_focus(viewport, move |event| {
            if active.get_val() && event.event.origin != FocusOrigin::Pointer {
                next.set(Some(event.event.id));
                event.request_redraw();
            }
            Ok(())
        })?;
        Ok(Self {
            pending,
            enabled: enabled.clone(),
            geometry: None,
        })
    }

    pub(super) fn has_pending(&self) -> bool {
        self.pending.get().is_some()
    }

    pub(super) fn scene(
        &mut self,
        ctx: &mut SceneCtx,
        viewport: ElementId,
        layout: impl FnOnce(&mut SceneCtx<'_>) -> gfx_ui::errors::Result<SceneInfo>,
    ) -> gfx_ui::errors::Result<SceneInfo> {
        let Some(target) = self.pending.get() else {
            return layout(ctx);
        };
        if !self.enabled.get_val() || ctx.focused_element() != Some(target) {
            self.pending.set(None);
            self.geometry = None;
            return layout(ctx);
        }
        let view = ctx.tree.layout(viewport)?;
        let overflow = view.scrollable_overflow_rect;
        if overflow.right <= view.size.width && overflow.bottom <= view.size.height {
            self.pending.set(None);
            self.geometry = None;
            return layout(ctx);
        }
        // Collect only after a focus transfer. Inner scrollports settle their scene before
        // the outer viewport reads the target, including any clamped inner movement.
        let mut frame = PresentationFrame::default();
        let info = ctx.capture_presentation(viewport, &mut frame, layout)?;
        self.geometry = focus_bounds(&frame, ctx.tree, viewport, target);
        Ok(info)
    }

    pub(super) fn apply(&mut self, scroll: &ScrollAreaContext) -> anyhow::Result<bool> {
        if self.pending.get().is_none() {
            return Ok(false);
        }
        self.pending.set(None);
        let Some((viewport, target)) = self.geometry.take() else {
            return Ok(false);
        };
        let before = scroll.snapshot()?;
        let dx =
            hidden_center_delta((viewport.x0, viewport.x1), (target.x0, target.x1)).unwrap_or(0.);
        let dy = vertical_delta((viewport.y0, viewport.y1), (target.y0, target.y1));
        let x = before.inline_offset(focus_offset(before.scroll_left(), dx) as f32);
        let y = focus_offset(before.offset.1, dy).clamp(0., f64::from(before.maximum().1));
        scroll.scroll_to(x, y as f32)
    }
}

fn focus_bounds(
    frame: &PresentationFrame,
    tree: &LayoutTree,
    viewport: ElementId,
    target: ElementId,
) -> Option<(Rect, Rect)> {
    let target_geometry = frame.geometry(target)?;
    let mut bounds = target_geometry.border_box;
    let mut space = target_geometry.transform;
    let is_scrollable = |value| matches!(value, Overflow::Hidden | Overflow::Scroll);
    for node in tree.node(target).ok()?.ancestors().skip(1) {
        if node.id() == viewport {
            break;
        }
        let overflow = node.style().overflow;
        if !is_scrollable(overflow.x) && !is_scrollable(overflow.y) {
            continue;
        }
        let inner = frame.geometry(node.id())?;
        let local = project(bounds, space, inner.transform)?;
        let intersect = local.intersect(inner.padding_box);
        // The enclosing scrollport reveals the portion left inside the inner scrollport.
        // A fully clipped nonempty box can still be the subject of outer scrolling.
        bounds = if intersect.is_zero_area()
            && !local.is_zero_area()
            && !inner.padding_box.is_zero_area()
        {
            local
        } else {
            intersect
        };
        space = inner.transform;
    }
    let outer = frame.geometry(viewport)?;
    Some((outer.padding_box, project(bounds, space, outer.transform)?))
}

fn project(bounds: Rect, source: Affine, target: Affine) -> Option<Rect> {
    let bounds = (target.inverse() * source).transform_rect_bbox(bounds);
    bounds.is_finite().then_some(bounds)
}

fn focus_offset(position: f32, delta: f64) -> f64 {
    let position = f64::from(position);
    if delta == 0. {
        position
    } else {
        // Blink rounds the requested signed CSS position, including RTL half-pixel ties.
        (position + delta + 0.5).floor()
    }
}

// Chromium centers a wholly hidden focus target. Its focus appearance keeps the current
// horizontal offset for any positive overlap and uses the closest edge on Y.
fn hidden_center_delta(viewport: (f64, f64), target: (f64, f64)) -> Option<f64> {
    (viewport.1 > viewport.0 && (target.1 <= viewport.0 || target.0 >= viewport.1))
        .then(|| f64::midpoint(target.0, target.1) - f64::midpoint(viewport.0, viewport.1))
}

fn vertical_delta(viewport: (f64, f64), target: (f64, f64)) -> f64 {
    if let Some(delta) = hidden_center_delta(viewport, target) {
        return delta;
    }
    let top = target.0 - viewport.0;
    let bottom = target.1 - viewport.1;
    if viewport.0 >= viewport.1 || top * bottom <= 0. {
        0.
    } else if top.abs() <= bottom.abs() {
        top
    } else {
        bottom
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_reveal_distinguishes_hidden_partial_and_covering_targets() {
        let viewport = (0., 158.);
        assert_eq!(hidden_center_delta(viewport, (158., 182.)), Some(91.));
        assert_eq!(hidden_center_delta(viewport, (145., 169.)), None);
        assert_eq!(vertical_delta(viewport, (145., 169.)), 11.);
        assert_eq!(vertical_delta(viewport, (-14., 10.)), -14.);
        assert_eq!(vertical_delta(viewport, (155., 415.)), 155.);
        assert_eq!(vertical_delta(viewport, (-140., 120.)), -38.);
        assert_eq!(vertical_delta(viewport, (-40., 220.)), 0.);
        assert_eq!(vertical_delta(viewport, (30., 70.)), 0.);
        assert_eq!(vertical_delta((0., 0.), (50., 70.)), 0.);
        assert_eq!(focus_offset(0., 150.5), 151.);
        assert_eq!(focus_offset(0., -150.5), -150.);
        assert_eq!(focus_offset(20.25, 0.), 20.25);
    }
}
