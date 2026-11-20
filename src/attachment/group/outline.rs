use crate::{
    bindings::Bindings,
    focus_outline::RectangleOutline,
    theme::{Theme, Tokens, alpha},
};
use gfx_ui::{
    Color,
    build::{BuildContext, Recording, RenderCtx, Widget},
    ids::ElementId,
    lib::peniko::kurbo::Affine,
};
use std::{
    cell::Cell,
    rc::{Rc, Weak},
};

pub(super) struct GroupOutline {
    focused: Rc<Cell<bool>>,
    ring: Rc<Cell<Color>>,
    redraw: Weak<Cell<bool>>,
    theme: Bindings,
    paint: RectangleOutline,
}
impl GroupOutline {
    pub fn new(ctx: &mut BuildContext, viewport: &mut impl Widget) -> gfx_ui::errors::Result<Self> {
        let focused = Rc::new(Cell::new(false));
        let state = focused.clone();
        viewport.on_focused(ctx, move |e| {
            let visible = e.event.focus_visible;
            if state.replace(visible) != visible {
                e.request_redraw();
            }
            Ok(())
        });
        let state = focused.clone();
        viewport.on_blurred(ctx, move |e| {
            if state.replace(false) {
                e.request_redraw();
            }
            Ok(())
        });
        let theme = Bindings::default();
        theme.attach(ctx, viewport.id())?;
        Ok(Self {
            focused,
            ring: Rc::new(Cell::new(alpha(Tokens::default().ring, 0.5))),
            redraw: Rc::downgrade(&viewport.get_base().get_redraw_signal()),
            theme,
            paint: RectangleOutline::default(),
        })
    }

    pub fn set_theme(&self, theme: &Theme) {
        self.theme.clear();
        let ring = self.ring.clone();
        let redraw = self.redraw.clone();
        self.theme.watch(&theme.tokens, move |tokens| {
            let color = alpha(tokens.ring, 0.5);
            if ring.replace(color) != color
                && let Some(redraw) = redraw.upgrade()
            {
                redraw.set(true);
            }
        });
    }

    pub fn render(
        &mut self,
        ctx: &mut RenderCtx,
        owner: ElementId,
        size: (f32, f32),
        transform: Affine,
    ) -> Recording {
        if self.focused.get() {
            self.paint
                .render(ctx, owner, size, transform, self.ring.get())
        } else {
            Recording::Continue(())
        }
    }
}
