use super::super::{
    CloseReason, SonnerKind, SwipeDirection,
    model::{Model, Record},
};
use gfx_ui::{
    build::BuildContext, ids::ElementId, input::MouseButton, interaction::PointerButtonChange,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc, time::Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct DragValue {
    pub offset: (f32, f32),
    pub active: bool,
}
#[derive(Clone, Copy)]
struct Gesture {
    origin: (f32, f32),
    began: Instant,
    horizontal: Option<bool>,
}
impl Gesture {
    fn sample(
        &mut self,
        position: (f32, f32),
        allows: impl Fn(SwipeDirection) -> bool,
    ) -> ((f32, f32), Option<SwipeDirection>) {
        use SwipeDirection::*;
        let x = position.0 - self.origin.0;
        let y = position.1 - self.origin.1;
        if self.horizontal.is_none() && (x.abs() > 1.0 || y.abs() > 1.0) {
            self.horizontal = Some(x.abs() > y.abs());
        }
        let Some(horizontal) = self.horizontal else {
            return ((0.0, 0.0), None);
        };
        let (delta, positive, negative) = if horizontal {
            (x, Right, Left)
        } else {
            (y, Down, Up)
        };
        if delta == 0.0 || (!allows(positive) && !allows(negative)) {
            return ((0.0, 0.0), None);
        }
        let direction = if delta > 0.0 { positive } else { negative };
        let amount = if allows(direction) {
            delta
        } else {
            delta / (1.5 + delta.abs() / 20.0)
        };
        (
            if horizontal {
                (amount, 0.0)
            } else {
                (0.0, amount)
            },
            Some(direction),
        )
    }

    fn passed_threshold(self, offset: (f32, f32), now: Instant) -> bool {
        let distance = offset.0.abs().max(offset.1.abs());
        distance >= 45.0
            || distance > 0.0
                && distance / (now.saturating_duration_since(self.began).as_secs_f32() * 1000.0)
                    > 0.11
    }
}

fn sample(
    gesture: &mut Gesture,
    position: (f32, f32),
    model: &Model,
    row: &Record,
) -> ((f32, f32), Option<SwipeDirection>) {
    let default = row.stack.get_val().position.directions();
    let props = model.props.get_ref();
    gesture.sample(position, |direction| {
        props.swipe_directions.as_ref().map_or_else(
            || default.contains(&Some(direction)),
            |directions| directions.contains(&direction),
        )
    })
}

pub(super) fn install(
    ctx: &mut BuildContext,
    owner: ElementId,
    ignored: [ElementId; 3],
    model: &Rc<Model>,
    row: &Rc<Record>,
    value: &StateCell<DragValue>,
) -> anyhow::Result<()> {
    let gesture = Rc::new(Cell::new(None::<Gesture>));
    let drag = gesture.clone();
    let data = Rc::downgrade(model);
    let notice = Rc::downgrade(row);
    let position = value.clone();
    let mover = ctx.pointer_observer(owner, move |pointer| {
        if let (Some(mut active), Some(model), Some(row)) =
            (drag.get(), data.upgrade(), notice.upgrade())
        {
            let (offset, direction) = sample(&mut active, pointer.position, &model, &row);
            if direction.is_some() {
                pointer.suppress_primary_click();
            }
            drag.set(Some(active));
            position.set_if_changed(DragValue {
                offset,
                active: true,
            });
        }
        Ok(())
    })?;
    let model = Rc::downgrade(model);
    let row = Rc::downgrade(row);
    let value = value.clone();
    let buttons = ctx.pointer_button_observer(owner, move |event| {
        match event.change {
            PointerButtonChange::Pressed {
                button: MouseButton::Left,
                first: true,
            } if event.pointer.is_within(owner)
                && !ignored.iter().any(|id| event.pointer.is_within(*id))
                && row.upgrade().is_some_and(|row| {
                    let notice = row.notice.get_ref();
                    row.accepts_input()
                        && notice.kind != SonnerKind::Loading
                        && notice.options.dismissible != Some(false)
                }) =>
            {
                gesture.set(Some(Gesture {
                    origin: event.pointer.position,
                    began: Instant::now(),
                    horizontal: None,
                }));
                value.set_if_changed(DragValue {
                    offset: (0.0, 0.0),
                    active: true,
                });
                mover.set_enabled(true);
            }
            PointerButtonChange::Released { last: true, .. }
            | PointerButtonChange::Cancelled { .. } => {
                let Some(mut active) = gesture.take() else {
                    return Ok(());
                };
                mover.set_enabled(false);
                if matches!(event.change, PointerButtonChange::Released { .. })
                    && let (Some(model), Some(row)) = (model.upgrade(), row.upgrade())
                {
                    let (offset, direction) =
                        sample(&mut active, event.pointer.position, &model, &row);
                    if let Some(direction) = direction
                        && active.passed_threshold(offset, Instant::now())
                    {
                        value.set_if_changed(DragValue {
                            offset,
                            active: true,
                        });
                        model.manager().finish(
                            &row.notice.get_ref().clone(),
                            CloseReason::Dismissed,
                            Some((direction, offset)),
                        );
                    }
                }
                value.set_if_changed(DragValue::default());
            }
            _ => {}
        }
        Ok(())
    })?;
    buttons.set_enabled(true);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_the_first_axis_and_dampens_opposite_direction() {
        let now = Instant::now();
        let mut swipe = Gesture {
            origin: (0.0, 0.0),
            began: now,
            horizontal: None,
        };
        let allows = |direction| matches!(direction, SwipeDirection::Right | SwipeDirection::Down);
        assert_eq!(swipe.sample((0.5, 0.5), allows), ((0.0, 0.0), None));
        let (damped, direction) = swipe.sample((-60.0, 9.0), allows);
        assert_eq!(direction, Some(SwipeDirection::Left));
        assert!((damped.0 + 13.333333).abs() < 0.001);
        let (offset, direction) = swipe.sample((46.0, 120.0), allows);
        assert_eq!(
            (offset, direction),
            ((46.0, 0.0), Some(SwipeDirection::Right))
        );
        assert!(swipe.passed_threshold(offset, now + std::time::Duration::from_secs(1)));
        assert!(swipe.passed_threshold((20.0, 0.0), now + std::time::Duration::from_millis(40)));
        assert!(!swipe.passed_threshold((20.0, 0.0), now + std::time::Duration::from_millis(400)));
    }
}
