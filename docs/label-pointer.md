# Label pointer targeting and native keyboard availability

The pinned Label uses group-data-[disabled=true]:pointer-events-none. This is
inherited pointer targeting, not native disability. Its enabled child buttons remain
in sequential keyboard traversal and accept keyboard/native activation. A child
with pointer-events:auto can restore pointer targeting, and a physical portal
escapes the original group's CSS inheritance. A disabled peer changes Label opacity
and cursor without disabling its nested control.

The old implementation called set_enabled on the label root. It consequently
removed child focus and semantic activation, and incorrectly suppressed actual
portals. The old regression asserted that wrong behavior. The corrected regression
failed before the fix. Label now publishes the shared PointerEvents policy through
its retained handle, leaving native control availability and explicit caller-owned
set_enabled choices intact. Reconfiguration releases old group observers; rejected
self-association preserves the current binding and custom control handlers.

## Shared native hit contract

Published Core `83d5b702f9f02bdb72b048ef85b47bf3739ff826` adds
PointerEvents::{Inherit, Auto, None}, Widget and InteractionHandle accessors, and
static/runtime inheritance. Actual portal surfaces reset physical inheritance;
logical pointer-inert ancestors still receive the event ancestry of an Auto child.
Visibility, actual native disability and real clips cannot be overridden with Auto.

Core also fixes directly hit disabled dynamic roots that still reached an enabled
child. That regression failed before the host availability gate was corrected.
The Core change passes nine focused tests and 1,438 Release tests across Core and
its macro crate, one existing ignore, formatting and strict all-target Clippy.
No Motion worktree, Taffy fork, animation API or text sampling change is involved.
Default Inherit adds no allocation/tree walk; a hit result carries one boolean.
Policy updates request redraw only on an actual change and do not dirty layout.

## Independent source and actual-window evidence

The official browser fixture composes unchanged pinned Label, Button, Input and
DialogPortal wrappers. Nova/Vega and light/dark yield four scenes and 36 states.
The properties vary group/peer/native disability and an explicit Auto/Inherit child
override. Trusted pointer input attempts all four buttons, including native disabled
controls. Actual Tab/Enter reaches and activates the pointer-inert ordinary child.
The capture records focus, effective native disability and activation counts; source
files, the reference dependency lock and browser frames are hash verified.

The shared native scene runs actual public components, not synthetic control models.
It compares every control's native disability/focus capability and retained identity.
The actual Windows driver repeats all 36 states, 144 pointer attempts and four
keyboard sequences. Eight sampled color values verify that ordinary Label descendants
fade while the actual portal's content remains independent. The existing per-channel
bound is 2, and comparison does not claim complete raster equality.

Focused-editor observations read committed focus/state without waiting for the
intentional repeating caret clock. Final paint waits for presented idle after the
button receives keyboard focus. There is no fixed sleep or disabled production clock.

See [screenshots/label-pointer.json](screenshots/label-pointer.json) for durable evidence.
Full raster equality, cursor inheritance, arbitrary custom content and all interaction
combinations remain separate fidelity gates. The component's status is not promoted,
and the full 64-component port/App migration remains incomplete.


The final checkpoint passes 782 workspace Release tests, three existing ignores,
formatting and strict all-target Release Clippy. The final normal Release build
repeats both the new four-scene Label matrix and all 12 existing FieldLabel scenes
(108 states, 216 pointer attempts and eight focus samples), with zero differences.
Both existing native Label scenarios also pass after correcting their old assertion
that a dark disabled-group label must be semantically disabled; that assertion was
observed failing before it was corrected. Their explicit/implicit association,
checkbox and focus operations remain verified. The durable regression records are
label-pointer-field-label-regression.json and label-pointer-baseline.json beside
the primary evidence file. Cargo.lock updates only the formal Core/macro Git revision.
