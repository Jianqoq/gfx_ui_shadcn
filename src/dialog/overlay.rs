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
pub struct DialogOverlay {
    #[child]
    #[opacity]
    pub root: Rect,
}
impl DialogOverlay {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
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
