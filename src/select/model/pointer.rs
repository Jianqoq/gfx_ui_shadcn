//! Resolve Select mouse gestures from physical window transitions across Trigger and Popup.
use super::*;
use crate::select::gesture::{Release, ReleasedItem, near_trigger};
use gfx_ui::{
    input::MouseButton,
    interaction::{PointerButtonChange, PointerButtonEvent, PointerDevice, WindowPointer},
};
use std::time::Instant;

pub(super) struct MousePress<T: Clone + PartialEq + 'static> {
    origin: Option<Weak<super::node::Entry<T>>>,
    down: Option<Weak<super::node::Entry<T>>>,
    middle_autoscroll: bool,
}

impl<T: Clone + PartialEq + 'static> MousePress<T> {
    fn new(origin: Option<&Node<T>>) -> Self {
        Self {
            origin: origin.map(|node| Rc::downgrade(&node.0)),
            down: None,
            middle_autoscroll: false,
        }
    }

    fn matches(node: &Node<T>, candidate: &Option<Weak<super::node::Entry<T>>>) -> bool {
        node.alive()
            && candidate
                .as_ref()
                .is_some_and(|entry| entry.as_ptr() == Rc::as_ptr(&node.0))
    }

    fn down(&mut self, button: MouseButton, item: Option<&Node<T>>) {
        // The browser's middle-button autoscroll consumes the next mouse down.
        let consumed = std::mem::take(&mut self.middle_autoscroll);
        self.middle_autoscroll = !consumed && button == MouseButton::Middle;
        self.down = item
            .filter(|_| !consumed && !self.middle_autoscroll)
            .map(|node| Rc::downgrade(&node.0));
    }

    fn release(
        &mut self,
        item: Option<&Node<T>>,
        button: MouseButton,
        selected: bool,
    ) -> Option<ReleasedItem> {
        // The native renderer captures each button separately. Chromium computes a click
        // from the most recent mouse down, and *each* mouse up retires that candidate.
        let down = self.down.take();
        let node = item?;
        let origin = Self::matches(node, &self.origin);
        let primary_click = origin && button == MouseButton::Left && Self::matches(node, &down);
        if primary_click {
            self.origin = None;
        }
        Some(ReleasedItem {
            id: node.id(),
            selected,
            origin,
            primary_click,
        })
    }
}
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
        if event.device() == Some(PointerDevice::Touch) {
            return Ok(());
        }
        let pointer = event.pointer;
        match event.change {
            PointerButtonChange::Pressed { button, first } => {
                let item = self.hit_item(pointer);
                if first && item.is_some() {
                    self.begin_pointer(false, item.as_ref(), pointer.position.1)?;
                }
                if let Some(press) = self.0.mouse_press.borrow_mut().as_mut() {
                    press.down(button, item.as_ref());
                }
            }
            PointerButtonChange::Released { button, last } => {
                self.release_at(pointer, button, last)?;
            }
            PointerButtonChange::Cancelled { .. } => self.cancel_pointer(),
        }
        Ok(())
    }

    pub(super) fn cancel_item_pointer(&self, item: &Node<T>) {
        let owns_press = self.0.mouse_press.borrow().as_ref().is_some_and(|press| {
            press
                .origin
                .as_ref()
                .is_some_and(|entry| entry.as_ptr() == Rc::as_ptr(&item.0))
        });
        if owns_press {
            self.cancel_pointer();
        }
    }

    pub(super) fn observe_pointer(&self, enabled: bool) {
        if let Some((_, h)) = self.0.pointer_observer.borrow().as_ref() {
            h.set_enabled(enabled);
        }
    }

    pub fn cancel_pointer(&self) {
        self.0.mouse_press.take();
        self.0.gesture.borrow_mut().cancel();
        self.observe_pointer(false);
    }

    pub fn begin_pointer(
        &self,
        opening: bool,
        origin: Option<&Node<T>>,
        y: f32,
    ) -> anyhow::Result<()> {
        let state = self.state()?;
        if state.available() && state.open.get_val() {
            self.sync_open(true);
            self.0.mouse_press.replace(Some(MousePress::new(origin)));
            self.0.gesture.borrow_mut().begin(opening, y);
            self.observe_pointer(true);
        }
        Ok(())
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

    fn release_at(
        &self,
        p: WindowPointer<'_>,
        button: MouseButton,
        last: bool,
    ) -> anyhow::Result<()> {
        if self.0.mouse_press.borrow().is_none() {
            return Ok(());
        }
        let state = self.state()?;
        if !state.available() {
            self.cancel_pointer();
            return Ok(());
        }
        let node = self.hit_item(p);
        let selected = node
            .as_ref()
            .and_then(Node::value)
            .is_some_and(|v| state.selected(&v));
        let item = self
            .0
            .mouse_press
            .borrow_mut()
            .as_mut()
            .and_then(|press| press.release(node.as_ref(), button, selected));
        if last {
            self.0.mouse_press.take();
            self.observe_pointer(false);
        }
        let inside = self.trigger_id().is_some_and(|id| p.is_within(id))
            || self.0.popup.get().is_some_and(|id| p.is_within(id));
        let action = self.0.gesture.borrow_mut().release(
            item,
            !inside && !near_trigger(self.anchor(), p.position),
            last,
            Instant::now(),
        );
        let source = Some(ActivationSource::Pointer {
            x: p.position.0,
            y: p.position.1,
            button,
            modifiers: p.modifiers,
        });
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
}

#[cfg(test)]
mod tests;
