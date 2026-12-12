//! Resolve Select mouse gestures from physical window transitions across Trigger and Popup.
use super::*;
use crate::{anchored::near_trigger, select::gesture::ReleasedItem};
use gfx_ui::{
    build::FrameCallbackTrigger,
    input::MouseButton,
    interaction::{
        PointerButtonChange, PointerButtonEvent, PointerButtonObserver, PointerDevice,
        PointerObserver, WindowPointer,
    },
};
use std::time::Instant;

pub(super) struct MousePress<T: Clone + PartialEq + 'static> {
    origin: Option<Weak<super::node::Entry<T>>>,
    down: Option<Weak<super::node::Entry<T>>>,
    left_down_on_origin: bool,
    middle_autoscroll: bool,
}

pub(super) struct TriggerPointer {
    pub(super) owner: ElementId,
    pub(super) movement: PointerObserver,
    pub(super) navigation: PointerObserver,
    pub(super) release: PointerButtonObserver,
    arm_release: FrameCallbackTrigger,
    release_armed: Rc<Cell<bool>>,
}

impl TriggerPointer {
    fn clear_release(&self) {
        self.arm_release.cancel();
        self.release_armed.set(false);
        self.release.set_enabled(false);
    }
}

impl<T: Clone + PartialEq + 'static> MousePress<T> {
    fn new(origin: Option<&Node<T>>) -> Self {
        Self {
            origin: origin.map(|node| Rc::downgrade(&node.0)),
            down: None,
            left_down_on_origin: false,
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
        if button == MouseButton::Left {
            self.left_down_on_origin = item.is_some_and(|node| Self::matches(node, &self.origin));
        }
        // The browser's middle-button autoscroll consumes the next mouse down.
        let consumed = std::mem::take(&mut self.middle_autoscroll);
        self.middle_autoscroll = !consumed && button == MouseButton::Middle;
        self.down = item
            .filter(|_| !consumed && !self.middle_autoscroll)
            .map(|node| Rc::downgrade(&node.0));
    }

    fn accepts_native_click(&self, node: &Node<T>) -> bool {
        self.left_down_on_origin
            && Self::matches(node, &self.origin)
            && Self::matches(node, &self.down)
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
        let native_route =
            button == MouseButton::Left && std::mem::take(&mut self.left_down_on_origin);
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
            // A matching captured left press already had a native click route. Even
            // when its child stopped propagation, the raw observer must not replay it.
            primary_click: primary_click && !native_route,
        })
    }
}
impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(in crate::select) fn accepts_native_item_click(&self, node: &Node<T>) -> bool {
        self.0
            .mouse_press
            .borrow()
            .as_ref()
            .is_some_and(|press| press.accepts_native_click(node))
    }

    pub fn register_pointer(&self, ctx: &mut BuildContext, id: ElementId) -> anyhow::Result<()> {
        if self
            .0
            .trigger_pointer
            .borrow()
            .as_ref()
            .is_some_and(|pointer| pointer.owner == id && pointer.movement.is_alive())
        {
            return Ok(());
        }
        self.observe_pointer_navigation(false);
        self.cancel_pointer();
        self.cancel_opening_release();
        let c = self.context();
        let movement = ctx.pointer_observer(id, move |p| {
            if let Ok(m) = c.model() {
                m.pointer_move(p)?;
            }
            Ok(())
        })?;
        let c = self.context();
        let navigation = ctx.pointer_observer(id, move |p| {
            if let Ok(m) = c.model()
                && m.0.popup.get().is_some_and(|popup| p.is_within(popup))
            {
                m.0.pointer_navigation.set(true);
                m.observe_pointer_navigation(false);
            }
            Ok(())
        })?;
        let c = self.context();
        let release = ctx.pointer_release_observer(id, move |event| {
            if let Ok(m) = c.model() {
                m.opening_release(id, event)?;
            }
            Ok(())
        })?;
        let release_armed = Rc::new(Cell::new(false));
        let armed = release_armed.clone();
        let arm_release = ctx.frame_callback(id, move || {
            armed.set(true);
            Ok(())
        })?;
        self.0.trigger_pointer.replace(Some(TriggerPointer {
            owner: id,
            movement,
            navigation,
            release,
            arm_release,
            release_armed,
        }));
        self.observe_pointer_navigation(self.0.view.open.get_val() && self.state()?.available());
        Ok(())
    }

    pub(in crate::select) fn schedule_opening_release(&self, id: ElementId) {
        if let Some(pointer) = self
            .0
            .trigger_pointer
            .borrow()
            .as_ref()
            .filter(|p| p.owner == id)
        {
            // Source registration is deferred. A same-turn release can precede it.
            pointer.release_armed.set(false);
            pointer.release.set_enabled(pointer.arm_release.request());
        }
    }

    pub(super) fn cancel_opening_release(&self) {
        if let Some(pointer) = self.0.trigger_pointer.borrow().as_ref() {
            pointer.clear_release();
        }
    }

    fn opening_release(&self, id: ElementId, event: PointerButtonEvent<'_>) -> anyhow::Result<()> {
        if event.device() == Some(PointerDevice::Touch) {
            return Ok(());
        }
        let button = {
            let pointer = self.0.trigger_pointer.borrow();
            let Some(pointer) = pointer.as_ref().filter(|p| p.owner == id) else {
                return Ok(());
            };
            match event.change {
                PointerButtonChange::Cancelled { .. } => {
                    pointer.clear_release();
                    return Ok(());
                }
                PointerButtonChange::Released { button, .. } if pointer.release_armed.get() => {
                    pointer.clear_release();
                    button
                }
                _ => return Ok(()),
            }
        };
        let p = event.pointer;
        if p.is_within(id)
            || self.0.popup.get().is_some_and(|popup| p.is_within(popup))
            || near_trigger(self.anchor(), p.position)
        {
            return Ok(());
        }
        // The originating press can have closed already through outside dismissal. The
        // one-shot listener still reports its own release before the enclosing click.
        self.request_open(
            false,
            SelectChangeReason::CancelOpen,
            Some(ActivationSource::Pointer {
                x: p.position.0,
                y: p.position.1,
                button,
                modifiers: p.modifiers,
            }),
        )?;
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
                    self.begin_pointer(item.as_ref(), pointer.position.1)?;
                }
                if let Some(press) = self.0.mouse_press.borrow_mut().as_mut() {
                    press.down(button, item.as_ref());
                }
            }
            PointerButtonChange::Released { button, last } => {
                self.release_at(event, button, last)?;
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
        if let Some(pointer) = self.0.trigger_pointer.borrow().as_ref() {
            pointer.movement.set_enabled(enabled);
        }
    }

    pub(super) fn observe_pointer_navigation(&self, enabled: bool) {
        if let Some(pointer) = self.0.trigger_pointer.borrow().as_ref() {
            // Only the first real movement inside the Popup can change keyboard navigation
            // to pointer navigation. This observer is independent of the held-button gesture.
            pointer
                .navigation
                .set_enabled(enabled && !self.0.pointer_navigation.get());
        }
    }

    pub fn cancel_pointer(&self) {
        self.0.mouse_press.take();
        self.0.gesture.borrow_mut().cancel();
        self.observe_pointer(false);
    }

    pub fn begin_pointer(&self, origin: Option<&Node<T>>, y: f32) -> anyhow::Result<()> {
        let state = self.state()?;
        if state.available() && state.open.get_val() {
            self.sync_open(true);
            self.0.mouse_press.replace(Some(MousePress::new(origin)));
            self.0.gesture.borrow_mut().begin(y);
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
        event: PointerButtonEvent<'_>,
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
        let node = self.hit_item(event.pointer);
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
        let picked = self
            .0
            .gesture
            .borrow_mut()
            .release(item, last, Instant::now());
        if let Some(id) = picked {
            // A synthetic click starts at the destination option, just like Item's
            // browser click(). Authored handlers can decline the default selection.
            event.request_release_click(id);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
