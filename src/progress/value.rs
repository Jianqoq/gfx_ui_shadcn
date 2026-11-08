//! User renderers are effects, not pure Derived computations; publish only the latest delivery.
use super::{ProgressDisplay, ProgressValueFormatter};
use crate::bindings::Bindings;
use gfx_ui::var::State;
use std::{cell::Cell, rc::Rc};

pub(super) fn bind(
    bindings: &Bindings,
    source: &State<Rc<ProgressDisplay>>,
    formatter: Option<ProgressValueFormatter>,
    connected: Rc<Cell<bool>>,
) -> State<String> {
    let output = State::new(String::new());
    let text = output.clone();
    let input = source.clone();
    let active = Rc::new(Cell::new(true));
    let live = active.clone();
    let revision = Rc::new(Cell::new(0u64));
    let deliver = Rc::new(move || {
        // Configuration can run in an unpublished dynamic factory with no parent yet.
        // Invoke caller code only after native ancestry resolves the real Progress root.
        if !active.get() || !connected.get() {
            return;
        }
        let ticket = revision.get().wrapping_add(1);
        revision.set(ticket);
        // Release the State borrow before invoking caller code. The renderer can synchronously
        // publish a new input; its nested delivery must win over this older invocation.
        let display = input.get_ref().clone();
        let value = formatter
            .as_ref()
            .map_or_else(|| display.formatted_value.clone(), |f| f(&display));
        if active.get() && revision.get() == ticket {
            text.set_if_changed(value);
        }
    });
    let next = deliver.clone();
    let watch = source.watch(move || next());
    // Own cancellation before eager delivery, which can synchronously retire this owner.
    bindings.on_retire(move || {
        live.set(false);
        drop(watch);
    });
    deliver();
    output
}
