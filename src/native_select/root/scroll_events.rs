//! Wheel and deterministic scroll input share one retained list offset.
use super::*;
impl<W: Widget + StyleExt + WidgetTraceNode + 'static> NativeSelect<W> {
    pub(super) fn install_scroll_events(&mut self, ctx: &mut BuildContext) {
        for (target, inline_only) in [
            (self.inner.root.as_mut(), true),
            (self.inner.list.root.as_mut(), false),
        ] {
            let weak = self.model.context();
            target.on_scroll_by(ctx, move |event| {
                let model = weak.model()?;
                let moved =
                    model.user_scroll(-f64::from(event.remaining_delta().1), inline_only)?;
                event.consume_delta(0., -moved as f32);
                Ok(())
            });
            let weak = self.model.context();
            target.on_wheel(ctx, move |event| {
                let model = weak.model()?;
                let moved = model.user_scroll(
                    -f64::from(event.remaining_delta().1) * super::super::scroll::LINE_STEP,
                    inline_only,
                )?;
                event.consume_delta(0., -moved as f32 / super::super::scroll::LINE_STEP as f32);
                Ok(())
            });
        }
    }
}
