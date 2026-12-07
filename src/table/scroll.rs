//! Horizontal table overflow consumes only its actual movement and keeps vertical continuation.
use super::parts::Surface;
use crate::layout_direction::LayoutDirection;
use gfx_ui::{
    build::{BuildContext, Widget},
    layout::StyleExt,
    lib::peniko::kurbo::Affine,
    prelude::flex_column,
    var::StateCell,
};
#[derive(Clone, Default)]
pub(super) struct Scroll {
    offset: StateCell<f32>,
    limits: StateCell<(f32, f32)>,
    translation: StateCell<Affine>,
}
impl Scroll {
    pub fn install(
        ctx: &mut BuildContext,
        surface: &mut impl Surface,
    ) -> gfx_ui::errors::Result<Self> {
        let scroll = Self::default();
        let root = surface.parts_mut().0;
        let state = scroll.clone();
        root.on_scroll_by(ctx, move |e| {
            let delta = e.remaining_delta().0;
            let moved = state.move_by(-delta)?;
            e.consume_delta(-moved, 0.0);
            Ok(())
        });
        let state = scroll.clone();
        root.on_wheel(ctx, move |e| {
            let delta = e.remaining_delta().0;
            let moved = state.move_by(-delta * 40.0)?;
            e.consume_delta(-moved / 40.0, 0.0);
            Ok(())
        });
        root.clip_children(true);
        // The backdrop, column paint and the cell subtree share one scroll transform.
        // Make the cells a sibling of the column layer so their backgrounds always paint above it.
        let plane = surface.scroll_plane_mut();
        plane
            .width(gfx_ui::lib::taffy::Dimension::max_content())
            .flex_direction(flex_column());
        plane.surface_mut().translate(&scroll.translation);
        Ok(scroll)
    }
    pub fn metrics(&self, viewport: f32, content: f32, direction: LayoutDirection) {
        let range = (content - viewport).max(0.0);
        let (min, max) = match direction {
            LayoutDirection::Ltr => (0.0, range),
            LayoutDirection::Rtl => (-range, 0.0),
        };
        self.limits.set_if_changed((min, max));
        self.publish(self.offset.get_val().clamp(min, max));
    }
    fn move_by(&self, delta: f32) -> anyhow::Result<f32> {
        anyhow::ensure!(delta.is_finite(), "Table scroll delta must be finite");
        let old = self.offset.get_val();
        let (min, max) = self.limits.get_val();
        let next = (f64::from(old) + f64::from(delta)).clamp(f64::from(min), f64::from(max)) as f32;
        self.publish(next);
        Ok(next - old)
    }

    fn publish(&self, next: f32) {
        self.offset.set_if_changed(next);
        self.translation
            .set_if_changed(Affine::translate((-f64::from(next), 0.0)));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overflow_clamps_consumption_and_restores_zero_when_content_fits() {
        let s = Scroll::default();
        s.metrics(100.0, 250.0, LayoutDirection::Ltr);
        assert_eq!(s.move_by(80.0).unwrap(), 80.0);
        assert_eq!(s.move_by(100.0).unwrap(), 70.0);
        assert_eq!(s.move_by(1.0).unwrap(), 0.0);
        assert!(s.move_by(f32::NAN).is_err());
        assert_eq!(s.offset.get_val(), 150.0);
        s.metrics(300.0, 250.0, LayoutDirection::Ltr);
        assert_eq!(s.offset.get_val(), 0.0);
    }

    #[test]
    fn rtl_scroll_keeps_physical_consumption_and_reclamps_on_direction_change() {
        let scroll = Scroll::default();
        scroll.metrics(100.0, 250.0, LayoutDirection::Rtl);
        assert_eq!(scroll.move_by(80.0).unwrap(), 0.0);
        assert_eq!(scroll.move_by(-80.0).unwrap(), -80.0);
        assert_eq!(scroll.translation.get_val(), Affine::translate((80.0, 0.0)));
        assert_eq!(scroll.move_by(-100.0).unwrap(), -70.0);
        assert_eq!(scroll.move_by(-1.0).unwrap(), 0.0);
        assert!(scroll.move_by(f32::INFINITY).is_err());
        scroll.metrics(200.0, 250.0, LayoutDirection::Rtl);
        assert_eq!(scroll.offset.get_val(), -50.0);
        scroll.metrics(200.0, 250.0, LayoutDirection::Ltr);
        assert_eq!(scroll.translation.get_val(), Affine::IDENTITY);
        assert_eq!(scroll.move_by(10.0).unwrap(), 10.0);
    }
}
