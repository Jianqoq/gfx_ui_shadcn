# Alert Dialog

All twelve pinned exports have native parts. AlertDialog remains **in_progress**; the open parity
items below are part of the full port, not exceptions to it. The implementation is native Rust
and shares Dialog's controller rather than introducing a browser or another animation engine.

## Composition and confirmation policies

Root exposes the shared weak, window-local context/state/event/focus APIs and a typed body factory.
Trigger, Portal and Overlay reuse the exact shared primitives, matching Base UI's shared exports.
Content, Header, Footer, Media, Title and Description are independently composable native parts.
Title registers an h2 label; Description registers the described-by relation. Root never creates a
close icon. Cancel defaults to an Outline Button rendered through the existing Close activation
boundary, and supports ordinary Button overrides.

Action is an ordinary styled Button, as in the pinned shadcn source. **Action does not implicitly
close the popup**. An application may close after its action succeeds. This differs from Cancel,
which proposes close with close-press. Default focus is first-tabbable, not a hardcoded Cancel
policy; the typical Cancel-then-Action authored order makes Cancel first.

Alert presentation forces modal focus/document policy and disables outside-pointer dismissal,
even if the raw shared state says NonModal or allows pointer dismissal. It does not mutate those
application-owned cells. Escape still proposes close. Managed/controlled ownership, cancellation,
focus return, physical unmount and fresh body lifetime follow the existing Dialog controller.
Core exposes a distinct AlertDialog accessibility role; it is not a live Alert role. The pinned
Base Popup does not author aria-modal; real focus/isolation/scroll policy is tested separately.

## Authored geometry and motion

Default/Sm size is live without remounting. Narrow/default and all small popups have max-width
320px. At 640px and above, default uses 384px Nova / 512px Vega. Nova uses 16px padding and gap.
Vega uses 24px padding and gap. The rounded-xl radius follows the source multiplier and the
popup keeps Dialog's foreground/10 hard ring.
One existing gfx_ui timeline drives the source 100ms ease fade/scale. Fractional motion disables
pixel fitting in its presentation scope; completion restores the normal crisp resting paint.
Changing progress does not change Taffy dimensions or rebuild the authored body.

Header grid/media rules follow actual native descendants through arbitrary wrappers. Hidden Media
still matches the structural selector. Each Content is a physical-portal boundary, including a
nested ordinary Dialog, so outer Alert groups cannot style an inner popup. Default wide content
with Media uses left/start placement and a two-row Media span. Other headers remain centered.
Media is 40px Nova / 64px Vega, with the source muted surface, rounding and bottom margin.
An unsized SVG directly inside it takes the source default of 24px Nova / 32px Vega. Explicit
SVG sizing remains authoritative, and nested SVGs keep their own sizing. SVGs using current color
follow the nearest authored text color. These declarations reuse the existing native SVG scope
and direct-child placement. Theme changes retain the original widgets and stable frames reuse
the resolved layout.
Title is 16px/24px Nova or 18px/28px Vega, weight 500. Description is 14px/20px muted text.
Its default wrapping follows the owning viewport, using balanced lines below 768px and pretty
wrapping from 768px, independently of the header's 640px breakpoint. An application-authored wrap
style still takes precedence, and resizing retains the same description element.

A soft-wrapped description occupies the available column, and a short description keeps its
intrinsic width. The old intrinsic measurement reported the longest shaped row, which let grid
layout narrow the paragraph and prepare it again at a different width. Description opts in to the
renderer layout policy that uses the available width when the prepared glyph rows contain a soft
wrap. This reuses the current layout measurement and leaves explicit width and unbounded sizing
with their existing behavior.

Small Footer is always two equal grid columns; its zero minimum is repeat(2,minmax(0,1fr)). A
failed-first regression caught the incorrect auto minimum letting a long action widen one column.
The fix corrects the translated track definition; it does not modify Taffy. Default Footer is
column-reverse below 640px and row/end above it. Nova supplies its muted/50 full-bleed footer,
border and 16px padding; Vega has no extra footer decoration.

## Actual evidence

The official harness installs the hash-pinned source and Base UI 1.6.0. Nova/Vega, Light/Dark,
Default/Sm, Media/Plain and wide/narrow give **32 actual native windows and 32 browser captures**.
Native input checks first-tabbable focus, Tab wrapping, no outside close, non-closing Action,
Escape/Cancel focus restoration, actual body removal and proposal order. Additional controlled,
veto and false-policy native cases exercise the shared transaction and forced-policy semantics.
Tests wait on the actual open-completion callback before capturing or clicking a moving target.

The recorded comparison covers **192 structure boxes** within 0.025 logical pixels, **96 surface
samples**, **80 neutral text/icon ink checks** and all 32 native event sequences. All **32 description
boxes** have identical positions and sizes. The **32 title boxes** differ by at most 0.016px with
the shared Inter optical sizing now active. The comparator checks all four text box coordinates.
The Chromium breakpoint fixture adds **28 checks** for intrinsic versus wrapped widths,
matching line breaks, and retained descriptions in both styles and contrast modes.
The 16 Media cases use default SVG size and inherited ink in the native fixture. Their icon boxes
match Chromium, and their icon pixels exactly match the prior explicitly sized native captures.
The retained native regression also checks custom sizes, nested SVGs and live theme changes.

Run cargo test --release --features dx12 -- --test-threads=1, the alert_dialogs native example,
node reference/capture-alert-dialogs.mjs and python tools/compare_alert_dialogs.py docs/screenshots.
Set SHADCN_CAPTURE=1; optional SHADCN_STYLE=nova/vega, SHADCN_MODE=light/dark,
SHADCN_SIZE=default/sm, SHADCN_MEDIA=1 and SHADCN_NARROW=1 select the matrix.
SHADCN_KIND=controlled/veto/false-policy selects the extra interaction cases.

Trigger popup kind, expanded state and the mounted popup relationship share the native
Dialog controller. The [trigger accessibility comparison](dialog.md#trigger-accessibility)
records the Chromium and DX12 checks for this component.

## Remaining parity

Richer inline content, links, render and standard attributes, broader nested focus and payload
relationships, and transition reversals still need complete native parity. Full registry
verification, App migration and legacy retirement remain unfinished. Text clarity's separate root-cause fix is documented in [Text clarity](text-clarity.md).
