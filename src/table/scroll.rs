//! Horizontal table overflow consumes only its actual movement and keeps vertical continuation.
use super::parts::Surface;
use gfx_ui::{
    build::{BuildContext, Widget},
    lib::peniko::kurbo::Affine,
    var::StateCell,
};
#[derive(Clone, Default)]
pub(super) struct Scroll {
    offset: StateCell<f32>,
    range: StateCell<f32>,
    translation: StateCell<Affine>,
}
impl Scroll {
    pub fn install(
        ctx: &mut BuildContext,
        surface: &mut impl Surface,
    ) -> gfx_ui::errors::Result<Self> {
        let scroll = Self::default();
        let (root, content) = surface.parts_mut();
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
        content.surface_mut().translate(&scroll.translation);
        Ok(scroll)
    }
    pub fn metrics(&self, viewport: f32, content: f32) {
        let range = (content - viewport).max(0.0);
        self.range.set_if_changed(range);
        self.offset.set_if_changed(self.offset.get_val().min(range));
        self.translation
            .set_if_changed(Affine::translate((-f64::from(self.offset.get_val()), 0.0)));
    }
    fn move_by(&self, delta: f32) -> anyhow::Result<f32> {
        anyhow::ensure!(delta.is_finite(), "Table scroll delta must be finite");
        let old = self.offset.get_val();
        let next =
            (f64::from(old) + f64::from(delta)).clamp(0.0, f64::from(self.range.get_val())) as f32;
        self.offset.set_if_changed(next);
        self.translation
            .set_if_changed(Affine::translate((-f64::from(next), 0.0)));
        Ok(next - old)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overflow_clamps_consumption_and_restores_zero_when_content_fits() {
        let s = Scroll::default();
        s.metrics(100.0, 250.0);
        assert_eq!(s.move_by(80.0).unwrap(), 80.0);
        assert_eq!(s.move_by(100.0).unwrap(), 70.0);
        assert_eq!(s.move_by(1.0).unwrap(), 0.0);
        assert!(s.move_by(f32::NAN).is_err());
        assert_eq!(s.offset.get_val(), 150.0);
        s.metrics(300.0, 250.0);
        assert_eq!(s.offset.get_val(), 0.0);
    }
}
