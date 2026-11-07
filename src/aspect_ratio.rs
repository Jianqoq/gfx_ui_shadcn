//! The pinned relative block container preserves ordinary CSS intrinsic/content sizing.
use crate::data::{Attributes, Provider};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy::{Display, Position},
    macros::component,
    var::State,
};
#[component(hierarchy:root,initialize:initialize)]
pub struct AspectRatio<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    _slot: Option<Provider>,
}
impl<W: Widget + StyleExt + 'static> AspectRatio<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let slot = Provider::new(ctx, self.root.as_ref())?;
        slot.bind(
            ctx,
            &State::new(Attributes::default().with("slot", "aspect-ratio")),
        )?;
        self._slot = Some(slot);
        self.root
            .display(Display::Block)
            .position(Position::Relative);
        Ok(())
    }
    /// Set the preferred width/height ratio, preserving the actual root and caller-owned content.
    /// CSS treats zero/invalid ratios as automatic sizing instead of retaining an older ratio.
    pub fn configure(&mut self, ratio: f32) {
        self.root
            .aspect_ratio((ratio.is_finite() && ratio > 0.0).then_some(ratio));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataAttributes, Reading};
    use gfx_ui::{elements::Rect, testing::with_build_context};
    use std::rc::Rc;

    #[test]
    fn aspect_ratio_publishes_its_source_slot_on_the_caller_root() {
        with_build_context(|ctx| {
            let mut aspect = DataAttributes::<AspectRatio<Rect>>::build(ctx).unwrap();
            let root = aspect.root.root.id();
            let redraw = aspect.get_base().get_redraw_signal();
            let data = Reading::new(ctx, Rc::downgrade(&redraw));
            assert_eq!(root, aspect.id());
            assert_eq!(
                data.value(ctx, root, "slot").as_deref(),
                Some("aspect-ratio")
            );

            let authored = State::new(Attributes::default().with("slot", "video-preview"));
            aspect.configure(ctx, &authored).unwrap();
            for ratio in [16.0 / 9.0, 1.0, 0.0] {
                aspect.root.configure(ratio);
                assert_eq!(aspect.id(), root);
                assert_eq!(
                    data.value(ctx, root, "slot").as_deref(),
                    Some("video-preview")
                );
            }
            authored.set(Attributes::default().without("slot"));
            assert_eq!(data.value(ctx, root, "slot"), None);
            authored.set(Attributes::default());
            assert_eq!(
                data.value(ctx, root, "slot").as_deref(),
                Some("aspect-ratio")
            );

            aspect.drop_widget(ctx).unwrap();
            assert_eq!(data.value(ctx, root, "slot"), None);
        });
    }
}
