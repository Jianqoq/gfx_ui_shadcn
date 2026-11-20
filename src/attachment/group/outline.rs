use crate::{
    bindings::Bindings,
    focus_outline::{RectangleOutline, RectangleOutlineStyle},
    theme::{Theme, Tokens, alpha},
};
use gfx_ui::{
    Color,
    build::{BuildContext, Recording, RecordingResultExt, RenderCtx, Widget},
    ids::ElementId,
    lib::peniko::kurbo::Affine,
    props::BorderRadius,
    var::VarCellArg,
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
    offset_bindings: Bindings,
    offset: Rc<Cell<f32>>,
    pub(super) minimum_border: f32,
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
        let offset_bindings = Bindings::default();
        offset_bindings.attach(ctx, viewport.id())?;
        Ok(Self {
            focused,
            ring: Rc::new(Cell::new(alpha(Tokens::default().ring, 0.5))),
            redraw: Rc::downgrade(&viewport.get_base().get_redraw_signal()),
            theme,
            offset_bindings,
            offset: Rc::new(Cell::new(0.)),
            minimum_border: 0.,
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

    pub fn set_offset(&self, offset: VarCellArg<'_, f32>) {
        self.offset_bindings.clear();
        let value = self.offset.clone();
        let redraw = self.redraw.clone();
        let apply = move |offset| {
            if value.replace(offset) != offset
                && let Some(redraw) = redraw.upgrade()
            {
                redraw.set(true);
            }
        };
        match offset {
            VarCellArg::Value(offset) => apply(offset),
            VarCellArg::State(source) => self.offset_bindings.watch(source, apply),
        }
    }

    pub fn is_focused(&self) -> bool {
        self.focused.get()
    }

    pub fn render(
        &mut self,
        ctx: &mut RenderCtx,
        owner: ElementId,
        size: (f32, f32),
        transform: Affine,
        radius: BorderRadius,
    ) -> Recording {
        if self.focused.get() {
            let offset = self.offset.get();
            if !offset.is_finite() {
                return Err(anyhow::anyhow!(
                    "Attachment Group outline offset must be finite"
                ))
                .recording();
            }
            let style = RectangleOutlineStyle {
                radius,
                minimum_border: self.minimum_border,
                offset,
            };
            self.paint
                .render(ctx, owner, size, transform, self.ring.get(), style)
        } else {
            Recording::Continue(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{elements::Rect as Surface, testing::with_build_context, var::StateCell};

    #[test]
    fn authored_offset_updates_are_paint_only_and_retire_with_the_viewport() {
        with_build_context(|ctx| {
            let mut viewport = Surface::build(ctx).unwrap();
            let outline = GroupOutline::new(ctx, viewport.as_mut()).unwrap();
            let offset = StateCell::new(-1.);
            outline.set_offset((&offset).into());
            assert_eq!(outline.offset.get(), -1.);
            let redraw = viewport.get_base().get_redraw_signal();
            redraw.set(false);
            offset.set(-4.);
            assert_eq!(outline.offset.get(), -4.);
            assert!(redraw.get());

            outline.set_offset(3_f32.into());
            redraw.set(false);
            offset.set(-9.);
            assert_eq!(outline.offset.get(), 3.);
            assert!(!redraw.get());

            outline.set_offset((&offset).into());
            viewport.drop_widget(ctx).unwrap();
            redraw.set(false);
            offset.set(8.);
            assert_eq!(outline.offset.get(), -9.);
            assert!(!redraw.get());
        });
    }
}
