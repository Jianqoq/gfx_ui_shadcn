//! Retained source useClientPoint reference; real trigger geometry stays separate for hover policy.
use super::{TooltipCursorAxis as Axis, TooltipProps};
use crate::{
    anchored::AnchorRect,
    bindings::Bindings,
    dialog::{DialogChangeReason, DialogContext},
};
use gfx_ui::{build::BuildContext, ids::ElementId, interaction::PointerObserver, var::StateCell};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
type Point = (f32, f32);

#[derive(Clone)]
pub(super) struct CursorTracking(Rc<Inner>);
struct Inner {
    axis: StateCell<Axis>,
    effective: StateCell<Axis>,
    point: StateCell<Option<Point>>,
    disabled: StateCell<bool>,
    observer: RefCell<Option<PointerObserver>>,
    seen_open: Cell<bool>,
    seen_trigger: Cell<Option<ElementId>>,
    seen_popup: Cell<Option<ElementId>>,
    keyboard: Cell<bool>,
    locked: Cell<bool>,
    suspended: Cell<bool>,
}
impl CursorTracking {
    pub(super) fn new<P: Clone + 'static>(
        ctx: &mut BuildContext,
        owner: ElementId,
        context: DialogContext<P>,
    ) -> anyhow::Result<Self> {
        let value = Self(Rc::new(Inner {
            axis: StateCell::new(Axis::None),
            effective: StateCell::new(Axis::None),
            point: StateCell::new(None),
            disabled: StateCell::new(false),
            observer: RefCell::default(),
            seen_open: Cell::new(false),
            seen_trigger: Cell::new(None),
            seen_popup: Cell::new(None),
            keyboard: Cell::new(false),
            locked: Cell::new(false),
            suspended: Cell::new(false),
        }));
        let weak = Rc::downgrade(&value.0);
        let observer = ctx.pointer_observer(owner, move |pointer| {
            let Some(inner) = weak.upgrade() else {
                return Ok(());
            };
            let tracking = Self(inner);
            if context.state().is_err() {
                return Ok(());
            }
            tracking.prepare(&context);
            if tracking.0.effective.get_val() == Axis::None {
                return Ok(());
            }
            if context.popup_id().is_some_and(|id| pointer.is_within(id)) {
                tracking.0.suspended.set(true);
                return Ok(());
            }
            let over_reference = context.pointer_within_trigger(pointer);
            if tracking.0.suspended.get() && !over_reference {
                return Ok(());
            }
            if over_reference {
                tracking.0.suspended.set(false);
            }
            if over_reference || context.popup_id().is_some() || context.is_open() {
                let point = pointer.position;
                if point.0.is_finite() && point.1.is_finite() {
                    tracking.0.point.set_if_changed(Some(point));
                }
            }
            Ok(())
        })?;
        value.0.observer.replace(Some(observer));
        Ok(value)
    }
    pub(super) fn axis(&self) -> StateCell<Axis> {
        self.0.axis.clone()
    }
    pub(super) fn bind<P: Clone + 'static>(
        &self,
        bindings: &Bindings,
        context: &DialogContext<P>,
        props: TooltipProps<'_>,
        disabled: &StateCell<bool>,
    ) {
        let value = self.clone();
        let context = context.clone();
        let source = props
            .track_cursor_axis_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.track_cursor_axis));
        bindings.watch(&source, move |axis| {
            value.0.axis.set_if_changed(axis);
            value.prepare(&context);
        });
        let value = self.clone();
        bindings.watch(disabled, move |disabled| {
            value.0.disabled.set_if_changed(disabled);
            value.update();
        });
    }
    pub(super) fn prepare<P: Clone + 'static>(&self, context: &DialogContext<P>) {
        let open = context.is_open();
        let trigger = context.state().ok().and_then(|s| s.trigger.get_val());
        let popup = context.popup_id();
        if self.0.seen_popup.replace(popup).is_some() && popup.is_none() {
            self.0.locked.set(false);
            self.0.suspended.set(false);
            self.0.point.set_if_changed(None);
        }
        let was_open = self.0.seen_open.replace(open);
        let old_trigger = self.0.seen_trigger.replace(trigger);
        if open && (!was_open || old_trigger != trigger) {
            self.0
                .keyboard
                .set(context.change_reason() == DialogChangeReason::TriggerFocus);
            if self.0.keyboard.get() {
                self.0.point.set_if_changed(None);
            }
        }
        // Source initialRef locks a reference disabled while open until the physical popup unmounts.
        if open && self.0.axis.get_val() == Axis::None {
            self.0.locked.set(true);
        }
        if !open && popup.is_none() {
            self.0.locked.set(false);
            self.0.keyboard.set(false);
        }
        self.update();
    }
    fn update(&self) {
        let disabled = self.0.disabled.get_val();
        let effective = if disabled || self.0.keyboard.get() || self.0.locked.get() {
            Axis::None
        } else {
            self.0.axis.get_val()
        };
        self.0.effective.set_if_changed(effective);
        if let Some(observer) = self.0.observer.borrow().as_ref() {
            observer.set_enabled(!disabled && self.0.axis.get_val() != Axis::None);
        }
    }
    pub(super) fn project(
        &self,
        bindings: &Bindings,
        anchor: &StateCell<Option<AnchorRect>>,
    ) -> StateCell<Option<AnchorRect>> {
        let (anchor, axis, point) = (
            anchor.clone(),
            self.0.effective.clone(),
            self.0.point.clone(),
        );
        bindings
            .cell(
                [anchor.dependency(), axis.dependency(), point.dependency()],
                move || {
                    anchor
                        .get_val()
                        .map(|anchor| project(anchor, point.get_val(), axis.get_val()))
                },
            )
            .as_state()
            .clone()
    }
}
fn project(mut anchor: AnchorRect, point: Option<Point>, axis: Axis) -> AnchorRect {
    let Some((x, y)) = point else {
        return anchor;
    };
    if matches!(axis, Axis::X | Axis::Both) {
        anchor.x = x.into();
        anchor.width = 0.;
    }
    if matches!(axis, Axis::Y | Axis::Both) {
        anchor.y = y.into();
        anchor.height = 0.;
    }
    anchor
}

#[cfg(test)]
mod tests;
