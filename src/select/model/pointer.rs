//! One owner-scoped move observer, enabled only for the current primary press.
use super::*;
use crate::select::gesture::{Release, near_trigger};
use gfx_ui::{
    input::MouseButton,
    interaction::{WindowPointer, component_event::MouseUp},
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
    fn observe_pointer(&self, enabled: bool) {
        if let Some((_, h)) = self.0.pointer_observer.borrow().as_ref() {
            h.set_enabled(enabled);
        }
    }
    pub fn cancel_pointer(&self) {
        self.0.gesture.borrow_mut().cancel();
        self.observe_pointer(false);
    }
    pub(super) fn sync_pointer_open(&self, open: bool) {
        self.0.gesture.borrow_mut().sync_open(open, Instant::now());
        if !open {
            self.observe_pointer(false);
        }
    }
    pub fn begin_pointer(&self, owner: ElementId, opening: bool, y: f32) -> anyhow::Result<()> {
        let state = self.state()?;
        if !state.available() || !state.open.get_val() {
            return Ok(());
        }
        self.sync_pointer_open(true);
        self.0.gesture.borrow_mut().begin(owner, opening, y);
        self.observe_pointer(true);
        Ok(())
    }
    fn hit_item(&self, p: WindowPointer<'_>) -> Option<Node<T>> {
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
        if !self.state()?.available() {
            self.cancel_pointer();
            return Ok(());
        }
        self.0
            .gesture
            .borrow_mut()
            .moving(p.position.1, self.hit_item(p).is_some());
        Ok(())
    }
    pub fn release_pointer(&self, p: WindowPointer<'_>, event: MouseUp) -> anyhow::Result<()> {
        if event.button != MouseButton::Left {
            return Ok(());
        }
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
            event.id,
            item,
            !inside && !near_trigger(self.anchor(), p.position),
            event.cancelled,
            Instant::now(),
        );
        let source = Some(ActivationSource::Pointer {
            x: event.x,
            y: event.y,
            button: event.button,
            modifiers: event.modifiers,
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
    pub fn take_item_click(&self, id: ElementId) -> bool {
        self.0.gesture.borrow_mut().take_click(id)
    }
    pub fn register_popup(&self, id: ElementId, bindings: &Bindings) {
        self.0.popup.set(Some(id));
        let c = self.context();
        bindings.on_retire(move || {
            if let Ok(m) = c.model()
                && m.0.popup.get() == Some(id)
            {
                m.0.popup.set(None);
                m.cancel_pointer();
            }
        });
    }
}
