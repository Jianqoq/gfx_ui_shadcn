use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::Rect,
    input::MouseButton,
    layout::StyleExt,
    macros::component,
    prelude::*,
    var::StateCell,
};

#[component(hierarchy:root,initialize:initialize)]
pub struct PopupOverlay<const ALERT: bool> {
    #[child]
    #[opacity]
    pub root: Rect,
    #[default(None)]
    slot: Option<crate::data::Provider>,
}
pub type DialogOverlay = PopupOverlay<false>;
impl<const ALERT: bool> PopupOverlay<ALERT> {
    pub(crate) fn set_slot(&self, ctx: &BuildContext, slot: &str) -> anyhow::Result<()> {
        self.slot.as_ref().unwrap().bind_slot(ctx, slot)
    }
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let slot = if ALERT {
            "alert-dialog-overlay"
        } else {
            "dialog-overlay"
        };
        self.slot = Some(crate::data::Provider::slot(ctx, self.root.as_ref(), slot)?);
        self.root.exclude_from_semantics();
        // A transparent phase still owns its pointer surface until the exit lifecycle unmounts
        // it. Never allow a background button to receive the eventual matching release.
        self.root.on_mouse_down(ctx, MouseButton::Left, |_| Ok(()));
        Ok(())
    }
    pub fn configure(
        &mut self,
        _: &mut BuildContext,
        opacity: &StateCell<f32>,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(pct(100.0))
            .height(pct(100.0))
            .color(Color::rgba(0, 0, 0, 0.1))
            .backdrop_blur(4.0)
            .opacity(opacity);
        Ok(())
    }
}
