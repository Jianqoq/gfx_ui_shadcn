# Accordion native port

Source: pinned shadcn/ui Base commit `24a16429815cc4d691f38b49d0f4ffc11a9daef4`,
`upstream/base/accordion.tsx`, with installed Base UI `1.6.0`.

## Current implementation

- Implemented: `Accordion` native root, retained arbitrary child content, weak window-scoped
  context, default/controlled values and cancelable/error-returning proposals.
- Pending: `AccordionItem`, `AccordionTrigger`, `AccordionContent`, their styles, actual keyboard
  and accessibility acceptance, animated mounting/measurement, and native/browser captures.
- The manifest stays `in_progress`; this is not a completed four-part component.

## Source requirements

The Root is one undecorated full-width vertical flex node, with direct caller children and no
extra layout wrapper. It adds no focus target or group
role. Its value array is accepted verbatim, even if an application passes multiple values while
`multiple` is false. A single-mode request compares `value[0]` to the requested value; it does not
use contains() or normalize the input. Multiple mode appends on open and removes all equal values
on close, preserving order. Item onOpenChange must run before Root onValueChange, sharing the
cancelable details. Controlled mode only proposes values and never publishes them automatically.

The native transaction releases model/source borrows before application callbacks. Cancellation,
errors, configuration replacement and actual retirement reject old proposals. An explicit value
publication, including a same-value round trip, takes precedence over an older proposal. Actual
unmount retires source subscriptions and callbacks even if application code retains the widget.
Contexts cannot be rebound to a different window. Old callback resources are released outside
model borrows, so a destructor may read or replace the context without panicking or reviving
subscriptions from the older configuration.

Base UI 1.6.0 no longer implements Accordion roving focus. All headings use ordinary Tab order;
deprecated orientation/loopFocus do not change keyboard navigation. Disabled triggers remain
focusable with aria-disabled, but cannot activate. The shadcn trigger's pointer-events:none and
opacity apply to its disabled state; preserve focused keyboard semantics instead of reusing a
hard-disabled button policy. Trigger default Header is provided by the Base primitive. Chevron
up/down are swapped on expansion; do not replace that behavior with a rotation animation.

An omitted Item value uses a stable generated ID, not its CompositeList index. Item index is
still separately exposed as state. Panel is a labelled region; aria-controls is emitted by the
trigger only while open. Closed panels unmount by default after their exit transition, with
keepMounted and hiddenUntilFound overrides. Initially open panels suppress their first open
animation; search reveal skips author motion once. These remaining lifecycle cases must be
implemented and tested before verification.

Nova uses 10px vertical trigger/panel-bottom padding; Vega uses 16px. Both use 14px medium trigger
text, a transparent one-pixel trigger border, 16px muted chevrons, a focus-visible ring and
non-last Item bottom borders. Actual style metrics must come from the pinned CSS and browser
capture, not a guessed default.

The native port continues to use official Taffy without vendor patches or component-local layout
compensation. Accepted upstream sizing differences are recorded separately.

## Checks

`tests/accordion.rs` exercises the actual public root and state/context APIs. Private model tests
cover retirement, window identity, disabled input and copied-observer/reentrant ownership edges.
Run `cargo test --release --features dx12`, `cargo fmt --check` and strict release Clippy.
