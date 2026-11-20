//! Mouse-wheel settling on the native Motion runtime.
use super::Scroll;
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    motion::{Ease, tween},
};
use std::rc::Rc;

impl Scroll {
    pub(in crate::attachment::group) fn apply_wheel(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        owner: ElementId,
        requested: f32,
    ) -> anyhow::Result<bool> {
        let mut state = self.state.borrow_mut();
        let start = requested.clamp(0., state.geometry.maximum);
        if start == self.offset.get_val() {
            return Ok(false);
        }
        let (destination, target) = state.geometry.choose(start, None);

        // Apply the wheel delta immediately. The corrective snap is a separate movement
        // from that visible offset, and later wheel events start from its latest sample.
        let duration = settle_duration(f64::from((destination - start).abs()));
        let animation = if let Some(duration) = duration {
            let owner_scroll = Rc::downgrade(self);
            let sample_scroll = owner_scroll.clone();
            let transition = tween(duration).easing(Ease::CubicBezier(0.42, 0., 0.58, 1.));
            let generator = transition.generator(f64::from(start), f64::from(destination), 0.)?;
            Some(ctx.motion(owner)?.register(
                generator,
                transition,
                move |sample, _| {
                    if let Some(scroll) = sample_scroll.upgrade() {
                        let offset = (sample.value as f32).clamp(0., scroll.maximum());
                        scroll.offset.set_if_changed(offset);
                    }
                    Ok(())
                },
                Some(Box::new(move || {
                    if let Some(scroll) = owner_scroll.upgrade() {
                        scroll.finish_wheel();
                    }
                })),
            )?)
        } else {
            None
        };

        self.interrupt_wheel();
        let visible = if animation.is_some() {
            start
        } else {
            destination
        };
        *self.wheel_motion.borrow_mut() = animation;
        state.target = target;
        drop(state);
        self.offset.set_if_changed(visible);
        Ok(true)
    }

    fn finish_wheel(&self) {
        self.interrupt_wheel();
        let offset = self.state.borrow_mut().resnap(self.offset.get_val());
        self.offset.set_if_changed(offset);
    }

    pub(super) fn interrupt_wheel(&self) {
        if let Some(animation) = self.wheel_motion.borrow_mut().take() {
            // Stop/cancel can publish a sample from the old playback. Retire it before
            // a replacement wheel, focus, keyboard or layout result owns the offset.
            animation.retire();
        }
    }
}

fn settle_duration(distance: f64) -> Option<f64> {
    // Chromium uses a bounded inverse-distance timing curve for wheel snap correction.
    // Corrections below a tenth of a pixel are applied without scheduling an animation.
    (distance > 0.1).then(|| 200. - 100. * ((distance - 120.) / 360.).clamp(0., 1.))
}

#[cfg(test)]
mod tests;
