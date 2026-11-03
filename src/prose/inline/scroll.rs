//! Reveal the existing prepared paragraph through the actual clipping owner's coordinates.
use crate::prose::context::ProseViewport;
use gfx_ui::{
    elements::{Text, TextSelection},
    lib::{
        cosmic_text::FontSystem,
        peniko::kurbo::{Affine, Rect},
    },
    text::text_layout_runs,
    var::StateCell,
};
#[derive(Default)]
pub(super) struct InlineScroll {
    pub transform: StateCell<Affine>,
    offset: f64,
    focused: Option<usize>,
}
impl InlineScroll {
    pub fn update(
        &mut self,
        text: &Text,
        focused: Option<(usize, TextSelection)>,
        viewport: Option<ProseViewport>,
        fonts: &mut FontSystem,
    ) -> bool {
        let Some(viewport) = viewport else {
            return self.set(0., Affine::IDENTITY);
        };
        let focus_changed = focused.map(|v| v.0) != self.focused;
        if !focus_changed && self.offset == 0. {
            return false;
        }
        let Some(source) = text.range_geometry(TextSelection::default()) else {
            return false;
        };
        // The scroll is a pure local translation. Remove it from the prepared content affine
        // before measuring logical overflow; the actual viewport can have independent transforms.
        let unscrolled = source.transform * self.transform.get_val().inverse();
        let relative = viewport.geometry.transform.inverse() * unscrolled;
        let clip = viewport.geometry.padding_box;
        let buffer = text.get_buffer();
        let bottom = text_layout_runs(&buffer)
            .map(|run| {
                relative
                    .transform_rect_bbox(Rect::new(
                        0.,
                        run.line_top.into(),
                        run.line_w.into(),
                        (run.line_top + run.line_height).into(),
                    ))
                    .y1
            })
            .fold(clip.y0, f64::max)
            + viewport.padding_bottom;
        let max = (bottom - clip.y1).max(0.);
        let mut offset = self.offset.clamp(0., max);
        if focus_changed && let Some((_, range)) = focused {
            let target = text.inline_range_geometry(range, fonts).and_then(|g| {
                g.rects
                    .into_iter()
                    .map(|(x, y, w, h)| {
                        relative.transform_rect_bbox(Rect::new(
                            x.into(),
                            y.into(),
                            (x + w).into(),
                            (y + h).into(),
                        ))
                    })
                    .reduce(|a, b| a.union(b))
            });
            if let Some(target) = target {
                let top = clip.y0 + offset;
                let end = clip.y1 + offset;
                if target.y0 < top || target.y1 > end {
                    offset = if target.height() <= clip.height() {
                        (target.y0 + target.y1 - clip.y0 - clip.y1) * 0.5
                    } else if target.y0 > top {
                        target.y0 - clip.y0
                    } else if target.y1 < end {
                        target.y1 - clip.y1
                    } else {
                        offset
                    };
                    // Chrome's focus reveal resolves logical scroll offsets independently of DPR.
                    // The actual 48-scene oracle covers 1x, 1.25x and 2x device scales.
                    offset = offset.round().clamp(0., max);
                }
            }
        }
        self.focused = focused.map(|v| v.0);
        let [_, _, x, y, _, _] = relative.inverse().as_coeffs();
        self.set(offset, Affine::translate((-offset * x, -offset * y)))
    }
    fn set(&mut self, offset: f64, transform: Affine) -> bool {
        let before = self.transform.get_val().as_coeffs();
        let after = transform.as_coeffs();
        // Canceling an old affine can introduce floating-point noise at a clamped endpoint.
        // Ignore sub-micro-unit drift so a stationary paragraph does not schedule endless frames.
        if (self.offset - offset).abs() < 1e-6
            && (before[4] - after[4]).hypot(before[5] - after[5]) < 1e-6
        {
            return false;
        }
        self.offset = offset;
        self.transform.set(transform);
        true
    }
}
