//! Native trigger capture and shared option gestures use the same release policy.
use super::*;
use crate::select::gesture::{Release, near_trigger};
use gfx_ui::{
    input::MouseButton,
    interaction::{
        PointerButtonChange, PointerButtonEvent, PointerDevice, WindowPointer,
        component_event::MouseUp,
    },
};
use std::time::Instant;
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub fn register_pointer(&self, ctx: &mut BuildContext, id: ElementId) -> anyhow::Result<()> {
        if self
            .0
            .pointer_observer
            .borrow()
            .as_ref()
            .is_some_and(|(owner, h)| *owner == id && h.is_alive())
        {
            return Ok(());
        }
        self.cancel_pointer();
        let c = self.context();
        let observer = ctx.pointer_observer(id, move |p| {
            if let Ok(m) = c.model() {
                m.pointer_move(p)?;
            }
            Ok(())
        })?;
        self.0.pointer_observer.replace(Some((id, observer)));
        Ok(())
    }
    pub(super) fn register_item_buttons(&self, ctx: &mut BuildContext) -> anyhow::Result<()> {
        let context = self.context();
        let observer = ctx.pointer_button_observer(self.0.owner, move |event| {
            if let Ok(model) = context.model() {
                model.item_button(event)?;
            }
            Ok(())
        })?;
        self.0.item_buttons.replace(Some(observer));
        Ok(())
    }

    pub(super) fn observe_item_buttons(&self, enabled: bool) {
        if let Some(observer) = self.0.item_buttons.borrow().as_ref() {
            observer.set_enabled(enabled);
        }
    }

    fn item_button(&self, event: PointerButtonEvent<'_>) -> anyhow::Result<()> {
        let pointer = event.pointer;
        if event.device() == Some(PointerDevice::Touch) {
            return Ok(());
        }
        match event.change {
            PointerButtonChange::Pressed {
                button: MouseButton::Left,
                first: true,
            } => {
                if let Some(item) = self.hit_item(pointer) {
                    self.begin_item_pointer(&item, pointer.position.1)?;
                }
            }
            PointerButtonChange::Released {
                button: MouseButton::Left,
                ..
            } => {
                let item = self
                    .0
                    .item_press
                    .take()
                    .and_then(|item| item.upgrade())
                    .map(Node);
                if let Some(item) = item.filter(Node::alive) {
                    self.release_at(
                        pointer,
                        item.id(),
                        false,
                        ActivationSource::Pointer {
                            x: pointer.position.0,
                            y: pointer.position.1,
                            button: MouseButton::Left,
                            modifiers: pointer.modifiers,
                        },
                    )?;
                }
            }
            PointerButtonChange::Cancelled {
                button: None | Some(MouseButton::Left),
            } => {
                self.cancel_pointer();
            }
            _ => {}
        }
        Ok(())
    }

    fn begin_item_pointer(&self, item: &Node<T>, y: f32) -> anyhow::Result<()> {
        if self.begin_pointer(item.id(), false, y)? {
            self.0.item_press.replace(Some(Rc::downgrade(&item.0)));
        }
        Ok(())
    }

    fn is_item_press(&self, item: &Node<T>) -> bool {
        self.0
            .item_press
            .borrow()
            .as_ref()
            .is_some_and(|pressed| pressed.ptr_eq(&Rc::downgrade(&item.0)))
    }

    pub(super) fn cancel_item_pointer(&self, item: &Node<T>) {
        if self.is_item_press(item) {
            self.cancel_pointer();
        }
    }

    pub(super) fn observe_pointer(&self, enabled: bool) {
        if let Some((_, h)) = self.0.pointer_observer.borrow().as_ref() {
            h.set_enabled(enabled);
        }
    }
    pub fn cancel_pointer(&self) {
        self.0.item_press.take();
        self.0.gesture.borrow_mut().cancel();
        self.observe_pointer(false);
    }
    pub fn begin_pointer(&self, owner: ElementId, opening: bool, y: f32) -> anyhow::Result<bool> {
        let state = self.state()?;
        if !state.available() || !state.open.get_val() {
            return Ok(false);
        }
        self.0.item_press.take();
        self.sync_open(true);
        self.0.gesture.borrow_mut().begin(owner, opening, y);
        self.observe_pointer(true);
        Ok(true)
    }
    fn hit_item(&self, p: WindowPointer<'_>) -> Option<Node<T>> {
        let popup = self.0.popup.get()?;
        if !p.is_within(popup) {
            return None;
        }
        let nodes = self.0.nodes.borrow();
        let direct = p
            .target
            .and_then(|id| nodes.get(&id))
            .and_then(Weak::upgrade)
            .map(Node);
        direct
            .or_else(|| {
                nodes
                    .values()
                    .filter_map(Weak::upgrade)
                    .map(Node)
                    .find(|n| p.is_within(n.id()))
            })
            .filter(|n| n.alive() && !n.disabled())
    }
    fn pointer_move(&self, p: WindowPointer<'_>) -> anyhow::Result<()> {
        if p.device() == PointerDevice::Touch {
            return Ok(());
        }
        if !self.state()?.available() {
            self.cancel_pointer();
            return Ok(());
        }
        let mut gesture = self.0.gesture.borrow_mut();
        if gesture.needs_movement() {
            gesture.moving(
                p.position.1,
                p.buttons == [MouseButton::Left] && self.hit_item(p).is_some(),
            );
        }
        Ok(())
    }
    pub fn release_pointer(&self, p: WindowPointer<'_>, event: MouseUp) -> anyhow::Result<()> {
        if event.button != MouseButton::Left {
            return Ok(());
        }
        self.release_at(
            p,
            event.id,
            event.cancelled,
            ActivationSource::Pointer {
                x: event.x,
                y: event.y,
                button: event.button,
                modifiers: event.modifiers,
            },
        )
    }

    fn release_at(
        &self,
        p: WindowPointer<'_>,
        owner: ElementId,
        cancelled: bool,
        source: ActivationSource,
    ) -> anyhow::Result<()> {
        self.observe_pointer(false);
        let state = self.state()?;
        if !state.available() {
            self.cancel_pointer();
            return Ok(());
        }
        let node = self.hit_item(p);
        let item = node
            .as_ref()
            .map(|n| (n.id(), n.value().is_some_and(|v| state.selected(&v))));
        let inside = self.trigger_id().is_some_and(|id| p.is_within(id))
            || self.0.popup.get().is_some_and(|id| p.is_within(id));
        let action = self.0.gesture.borrow_mut().release(
            owner,
            item,
            !inside && !near_trigger(self.anchor(), p.position),
            cancelled,
            Instant::now(),
        );
        let source = Some(source);
        match action {
            Release::Choose(id) => {
                if let Some(n) = node.filter(|n| n.id() == id) {
                    self.choose(&n, SelectChangeReason::ItemPress, source)?;
                }
            }
            Release::CancelOpen => {
                self.request_open(false, SelectChangeReason::CancelOpen, source)?;
            }
            Release::None => {}
        }
        Ok(())
    }
    pub fn take_item_click(&self, item: &Node<T>) -> bool {
        // Normal dispatched and delegated clicks run before the window release observer.
        // Only a click routed to the same live row may consume this press.
        if item.alive() && self.is_item_press(item) {
            self.cancel_pointer();
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests;
