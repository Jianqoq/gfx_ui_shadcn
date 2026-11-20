//! Visual state of a retained authored widget.
use gfx_ui::{
    build::{BuildContext, HandlerScope, Widget},
    var::StateCell,
};

#[derive(Default)]
pub(crate) struct HoverObservers {
    pub hovered: StateCell<bool>,
    enter: HandlerScope,
    leave: HandlerScope,
}

impl HoverObservers {
    pub fn prepare(&mut self, ctx: &mut BuildContext, root: &mut impl Widget) {
        let id = root.id();
        let enter = !self.enter.is_alive();
        let leave = !self.leave.is_alive();
        if enter || leave {
            // The control can replace its handler group while a pointer already hovers it.
            // Synchronize to committed hover before listening for the next transition.
            self.hovered
                .set_if_changed(ctx.scene.hovered_components().contains(&id));
        }
        if enter {
            let hover = self.hovered.clone();
            root.on_hovered(ctx, move |_| {
                hover.set_if_changed(true);
                Ok(())
            });
            self.enter = ctx.hovered_scope(id);
        }
        if leave {
            let hover = self.hovered.clone();
            root.on_hovered_out(ctx, move |_| {
                hover.set_if_changed(false);
                Ok(())
            });
            self.leave = ctx.hovered_out_scope(id);
        }
    }
}

#[derive(Default)]
pub(crate) struct VisualObservers {
    pub hover: HoverObservers,
    pub focused: StateCell<bool>,
    focus: HandlerScope,
    blur: HandlerScope,
}

impl VisualObservers {
    pub fn prepare(
        &mut self,
        ctx: &mut BuildContext,
        root: &mut impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        self.hover.prepare(ctx, root);
        let id = root.id();
        if !self.focus.is_alive() {
            let focused = self.focused.clone();
            self.focus = ctx.observe_focused(id, move |event| {
                focused.set_if_changed(event.event.focus_visible);
                Ok(())
            })?;
        }
        if !self.blur.is_alive() {
            let focused = self.focused.clone();
            self.blur = ctx.observe_blurred(id, move |_| {
                focused.set_if_changed(false);
                Ok(())
            })?;
        }
        Ok(())
    }
}
