# Accordion native port

Source: pinned shadcn/ui Base commit `24a16429815cc4d691f38b49d0f4ffc11a9daef4`,
`upstream/base/accordion.tsx`, with installed Base UI `1.6.0`.

## Current implementation

- Implemented: `Accordion` native root and `AccordionItem` retained decorated body, stable generated
  values, weak window-scoped contexts, default/controlled values and shared cancelable/error-returning
  Item -> Root proposals. Item accepts arbitrary typed or dynamic native content.
- Pending: Item index/state-attribute adapters, `AccordionTrigger`, `AccordionContent`, their styles,
  actual keyboard/accessibility acceptance, animated mounting/measurement, and native/browser captures.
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

An omitted Item value uses a stable generated ID, not its CompositeList index. Reconfiguring or
reordering the native Item retains that fallback; explicit duplicate values share open state.
The native border resolves the actual last sibling before layout, including non-Item siblings.
Its topology cache reads live child IDs without allocating or walking Item bodies. Item itself
installs no focus or activation target and does not hard-disable its arbitrary descendants.

Item onOpenChange and Root onValueChange share one transaction. An Item cancellation/error,
retirement or Root configuration replacement prevents the older Root callback/commit. The Root
captures the value revision before either callback so an explicit application write from Item is
preserved. Input disability is checked before callbacks and again before commit; explicit
application requests remain independent of input disability. Actual Item removal releases its
callback resources and retires weak contexts. These enforce native ownership and proposal rules;
they are not layout workarounds.

Source Item index is separately exposed as state; that native adapter remains pending. Panel is a labelled region; aria-controls is emitted by the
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
