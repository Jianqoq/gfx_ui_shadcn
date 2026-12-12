# Alert Dialog

All twelve pinned exports have native parts. Alert Dialog shares the native Dialog controller
and uses its existing Motion tracks.

## Current Windows desktop acceptance

All 43 Release DX12 windows pass, including 32 layout profiles, three policy cases and eight
rich-link profiles. The plain profiles match 192 structure boxes within 0.024414 logical px,
96 surface samples and 80 neutral ink checks. Chromium also passes 28 description wrapping
and width checks at the source breakpoints.

The rich profiles verify first focus on the link, Enter activation, Space behavior, Tab order,
Escape/Cancel focus restoration and a fresh linked body on reopening. Link boxes match within
0.008789 logical px. The 708 measured underline columns agree in integrated contrast
within one channel level. Native fits the stroke to a single pixel in Nova while Chromium
spreads it across two half-coverage rows, moving the stroke center by up to 0.5 px.
The locked Release suite passes 1,822 tests across 186 suites, with eight existing ignores.
Rust formatting, strict all-target Release Clippy and the 64-component, 387-export source audit pass.

[Current evidence](screenshots/alert-dialog-windows/evidence.json) ·
[Native link](screenshots/alert-dialog-windows/native-alert-dialogs-nova-light-default-plain-narrow-case-rich.png) ·
[Chromium link](screenshots/alert-dialog-windows/browser-alert-dialogs-nova-light-default-plain-narrow-case-rich.png)

## Composition and confirmation policies

Root exposes the shared weak, window-local context/state/event/focus APIs and a typed body factory.
Trigger, Portal and Overlay reuse the shared primitives and publish Alert Dialog's own slots.
The popup publishes `data-size` as `default` or `sm` and tracks changes to the size source.
Content, Header, Footer, Media, Title and Description are independently composable native parts.
Title registers an h2 label; Description registers the described-by relation. Root never creates a
close icon. Cancel defaults to an Outline Button rendered through the existing Close activation
boundary, and supports ordinary Button overrides.

`AlertDialogAction` wraps a styled Button on its existing native root. A plain type alias
could only expose the Button slot. The dedicated type publishes `alert-dialog-action`
and forwards Button configuration and grouping. Code that needs to own a concrete
`Box<Button>` can access the public `button` field. **Action does not implicitly close
the popup**. An application may close after its action succeeds. Cancel proposes
close with close-press. Default focus follows the first tabbable element, usually Cancel.
See [action attributes](dialog.md#action-attributes) for trigger and cancel slots.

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

Header layout follows the effective `data-slot="alert-dialog-media"` on any physical descendant.
Checking only the Rust Media type missed custom icons and kept a gap after a slot was removed.
A hidden descendant still counts. An absent subtree or an icon in another portal does not.
To opt a custom element into this layout, give its `DataAttributes` the value
`Attributes::default().with("slot", "alert-dialog-media")`. The caller retains control of
the element's own appearance. Use `without("slot")` to suppress the marker on a typed Media.

The header's column gap increases from 6px to 16px in Nova or 24px in Vega for a match
inside that header. In wide default content the title also checks the whole content for
a match, so even a sibling outside the header can move the title to column two without
changing the header gap. Small content keeps automatic title placement. A wide default
header with Media uses start alignment and Media spans two rows.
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

## Composed title and description

`AlertDialogTitle<W>` and `AlertDialogDescription<W>` accept an authored native root such as
`InlineText`. Keep `configure_in` for plain strings. For rich content, configure the part's
theme and accessible text with `configure_content_in`, then configure its public `root`.
The title and description remain the actual targets of the popup's labelled-by and described-by
relations. The caller can pass a live string state for the accessible text.

The old parts could only create a single Text node, so there was no place for independently
focusable links or styled native content. The same typography now lives on the part for both
forms. A composed Description adopts the source direct-link recipe with a 3 px underline
offset and foreground hover. InlineText projects those links from the shared paragraph
layout and passes activation to the host. Composed title and description identities survive
viewport and theme changes.

The native fixture first found Cancel focused in all eight rich cases while Chromium focused
the preceding link. The popup mount hook had chosen its initial target before a nested
InlineText mutation committed. The shared dialog controller now observes the physical mount
and enters the scope after queued body children settle. It chooses the first target once from
the committed order. Closing and remounting clear the pending entry state.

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

## Separate verification scope

Arbitrary HTML render tags and DOM attributes, touch, other platform accessibility bridges,
and broader nested payload or synchronized transition checks retain separate verification needs.
DirectWrite and Chromium text raster differences are tracked in [Text clarity](text-clarity.md).
