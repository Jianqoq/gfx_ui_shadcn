//! User renderers are effects, not pure Derived computations; publish only the latest delivery.
use super::{ProgressDisplay, ProgressValueFormatter};
use crate::{bindings::Bindings, source_whitespace::collapse_inline_literal};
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
        let formatted = formatter.as_ref().map(|render| render(&display));
        if active.get() && revision.get() == ticket {
            // Base renders a normal-whitespace span. Preserve the raw value for callers and aria.
            let literal = formatted.as_deref().unwrap_or(&display.formatted_value);
            text.set_if_changed(collapse_inline_literal(literal));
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
