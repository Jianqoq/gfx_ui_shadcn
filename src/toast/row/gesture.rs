use super::ToastSwipe;
use crate::toast::store::{Record, Store};
use gfx_ui::{
    build::{BuildContext, Widget},
    input::MouseButton,
    interaction::PointerButtonChange,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct SwipeOffset {
    pub delta: (f32, f32),
    pub dragging: bool,
}
#[derive(Clone, Copy)]
struct Drag {
    origin: (f32, f32),
    direction: Option<ToastSwipe>,
}
impl Drag {
    fn update(&mut self, position: (f32, f32), directions: &[ToastSwipe]) -> (f32, f32) {
        let (x, y) = (position.0 - self.origin.0, position.1 - self.origin.1);
        if self.direction.is_none() && x.hypot(y) >= 1.0 {
            let horizontal = if x < 0.0 {
                ToastSwipe::Left
            } else {
                ToastSwipe::Right
            };
            let vertical = if y < 0.0 {
                ToastSwipe::Up
            } else {
                ToastSwipe::Down
            };
            let axes = if x.abs() > y.abs() {
                [horizontal, vertical]
            } else {
                [vertical, horizontal]
            };
            self.direction = axes
                .into_iter()
                .find(|candidate| directions.contains(candidate));
        }
        match self.direction {
            Some(ToastSwipe::Left) => (x.min(0.0), 0.0),
            Some(ToastSwipe::Right) => (x.max(0.0), 0.0),
            Some(ToastSwipe::Up) => (0.0, y.min(0.0)),
            Some(ToastSwipe::Down) => (0.0, y.max(0.0)),
            None => (0.0, 0.0),
        }
    }
}
pub(super) fn install(
    ctx: &mut BuildContext,
    root: &impl Widget,
    store: &Rc<Store>,
    record: &Rc<Record>,
    directions: &[ToastSwipe],
    offset: &StateCell<SwipeOffset>,
) -> anyhow::Result<()> {
    if directions.is_empty() {
        return Ok(());
    }
    let owner = root.id();
    let drag = Rc::new(Cell::new(None::<Drag>));
    let active = drag.clone();
    let value = offset.clone();
    let directions = Rc::<[ToastSwipe]>::from(directions);
    let allowed = directions.clone();
    let mover = ctx.pointer_observer(owner, move |pointer| {
        if let Some(mut drag) = active.get() {
            let delta = drag.update(pointer.position, &allowed);
            if drag.direction.is_some() {
                pointer.suppress_primary_click();
            }
            active.set(Some(drag));
            value.set_if_changed(SwipeOffset {
                delta,
                dragging: true,
            });
        }
        Ok(())
    })?;
    let target = Rc::downgrade(record);
    let model = Rc::downgrade(store);
    let value = offset.clone();
    let buttons = ctx.pointer_button_observer(owner, move |event| {
        match event.change {
            PointerButtonChange::Pressed {
                button: MouseButton::Left,
                first: true,
            } if event.pointer.is_within(owner)
                && target.upgrade().is_some_and(|row| {
                    row.interactive()
                        && !row
                            .swipe_ignored
                            .borrow()
                            .iter()
                            .any(|id| event.pointer.is_within(*id))
                }) =>
            {
                drag.set(Some(Drag {
                    origin: event.pointer.position,
                    direction: None,
                }));
                value.set_if_changed(SwipeOffset {
                    delta: (0.0, 0.0),
                    dragging: true,
                });
                mover.set_enabled(true);
            }
            PointerButtonChange::Released { last: true, .. }
            | PointerButtonChange::Cancelled { .. } => {
                if let Some(mut drag) = drag.take() {
                    mover.set_enabled(false);
                    let delta = drag.update(event.pointer.position, &directions);
                    if matches!(event.change, PointerButtonChange::Released { .. })
                        && delta.0.abs().max(delta.1.abs()) > 40.0
                        && let (Some(model), Some(target), Some(direction)) =
                            (model.upgrade(), target.upgrade(), drag.direction)
                    {
                        value.set_if_changed(SwipeOffset {
                            delta,
                            dragging: true,
                        });
                        model.close(&target, Some(direction));
                        value.set_if_changed(SwipeOffset {
                            delta,
                            dragging: false,
                        });
                    } else {
                        value.set_if_changed(SwipeOffset::default());
                    }
                }
            }
            _ => {}
        }
        Ok(())
    })?;
    buttons.set_enabled(true);
    Ok(())
}
