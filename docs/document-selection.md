# Native document selection

Install one `TextSelectionDocument` on the actual native application root:

```rust
use gfx_ui_shadcn::gfx_ui::elements::TextSelectionDocument;

// During native setup, with ctx and the application's root in scope:
let document = TextSelectionDocument::new(ctx, root.as_ref())?;
let selection = document.selection();
```

Ordinary native Text descendants join automatically after their normal preparation.
Membership follows authored tree order, including retained dynamic children; it is
not the order in which widgets were allocated. No per-label registration, copied
text buffer, replacement glyph layout, focus surface or component pointer adapter
is required. The root owns the document lifetime even if the application drops its
handle. Removing that root retires pointer observers, commands and highlights,
including when external handles survive. Reinstalling on the same root is
idempotent; a different live root in the same window is rejected.

The [runnable example](../examples/badge_selection_commands.rs) uses real Badge,
Button, TextLink and Input components. It exercises forward/reverse primary drags,
Shift-click extension, actual keyboard focus, Copy and Select all in Nova/Vega
light/dark. The source installer also compiles and runs the same document API in
an independent consumer, over its copied Button sources.

## Host identity and authored policy

Rendered host identity is separate from authored selection style. An ARIA role
does not make a span into a native button or linked anchor.

- Button declares its actual root as `TextSelectionHost::Button`.
- TextLink declares Link while it has an href; a placeholder clears that kind.
- TextControl declares its entire root Isolate. The editor, placeholder, caret and
  other private content never become independent document fragments.
- Label and FieldLabel publish the source Label's select-none declaration on their
  actual root at mount. Normal component reconfiguration preserves a caller's
  explicit Text declaration on the root or a child. Clearing a child declaration
  restores inheritance from that root.

A caller can override a subtree's user-select policy on its actual owner:

```rust
use gfx_ui_shadcn::gfx_ui::elements::{TextSelectionStyle, TextUserSelect};

ctx.provide_text_selection_style(
    button.id(),
    TextSelectionStyle {
        user_select: Some(TextUserSelect::Text),
        ..Default::default()
    },
)?;

// Restore inherited/default policy without erasing intrinsic Button identity:
ctx.provide_text_selection_style(button.id(), TextSelectionStyle::default())?;
```

An absent declaration inherits. Explicit Text can override inherited None.
A Button permits initiating a pointer range under explicit Text or All,
including an inherited declaration. A linked anchor requires Alt for ordinary
character selection. An authored All scope lets a pointer hit on prepared text
or its containing surface select the full subtree. The outermost consecutive All owns that range. A
Text override starts ordinary selection when hit and still participates when
another hit selects the outer subtree. Programmatic ranges retain their
explicit endpoints. Isolate has its own selection authority.

For ordinary padding and container presses, the document resolves the nearest
prepared caret in the actual hit subtree. It respects the hit surface's selection
policy before visiting its text members and leaves caret positions with the
existing text layout. Only a non-text press performs the search. Moves continue
through glyph hits, cached All boundaries, and the last member in a gap.

Starting a repeated press inside an existing All selection keeps it through
mouse down. A stationary release clears it if its range is still current.
Movement preserves it. Shift can trim inside the range and extends through a
new All boundary as a whole.

The document includes text rendered in independently mounted Portal roots. Their
selection policy starts at the actual Portal surface. An All or None declaration
on its logical owner applies to the owner's ordinary subtree. Copy follows ordinary
document content with mounted Portal content in insertion order. Reordering
existing logical owners reorders their ordinary content and keeps the mounted
Portal order. The root fix uses the SDK's physical layout boundary for policy
inheritance and retains mounted surface IDs for source order.

Fragment boundaries use the shared `TextSelectionSeparator`: LF is the default
for native blockified text, an empty literal joins inline continuations, and
AfterText represents a trailing atomic boundary. A component with richer inline
formatting must declare its real fragment boundaries; registration cannot infer
them from unrelated layout boxes.

## Native command and lifetime ownership

Copy and Select all are fallback native commands on the application root. They
do not intercept raw keyboard events or add label Tab stops. Authored commands on
the active route win, including an input's disabled Copy claim; a collapsed input
must not copy an unrelated retained document range. Existing modal boundaries
still apply. A document outside the active modal does not acquire authority
inside that modal.

Editable Text and explicitly standalone selectable Text retain their own
selection authority. For read-only captions that also run without a document,
`Text::selectable_when_standalone` enables local selection outside a document
and defers to the whole document inside it. AlertTitle and AlertDescription
use this path. A failed attempt to opt into standalone commands leaves the prior
document membership and command registration intact. Document installation
registers both commands atomically and ties their lifetime to the owning document.
The SDK regressions exercise those transitions.

## Input and preparation invariants

Pure focus paint must have `PointerEvents::None`. Native Rects participate in hit
testing even when their paint is transparent and they have no event callback.
The former Button focus ring covered its Text and became the frontmost hit,
preventing an allowed document drag from starting. Making that decorative layer
pointer-inert fixes the real input target; searching behind arbitrary overlays
would hide the cause and could bypass intentional input surfaces. The same rule
now applies to the pure focus rings in Button, Checkbox, Switch, Questionnaire
choices, RadioGroupItem, SelectTrigger, TabsTrigger, TextControl and TextLink.
Resize targets and other interactive overlays retain their own hit behavior.

The [regression suite](../tests/document_selection.rs) checks a real Button hit,
normal mixed-component ranges, input placeholders and rejected Link
reconfiguration. The true-window acceptance additionally focuses Link with Tab
before dragging, so visible focus paint cannot mask its glyph target.

Isolating only an editor's value buffer was insufficient: an empty Input's
separate placeholder Text could join the document. Isolating the actual
TextControl root fixes that ownership boundary for both populated and empty
editors. This is a root fix, not filtering a particular placeholder string.

Stable preparation reuses cached topology and membership revisions. It does not
scan/reconcile every member or cancel an accepted drag each frame. Changed text
IDs reconcile only the affected leaves, retaining the source-update allocation.
Pointer movement uses existing prepared glyph geometry and does not shape text
or copy selected strings. Clipboard extraction happens when Copy is invoked.
There is no extra selection timer or animation driver.

## Evidence and remaining work

The pinned Chromium policy oracle contains 26 cases in each Nova/Vega light/dark
profile: 104 cases total. It distinguishes actual pointer initiation from
programmatic selection, and includes inherited None/Text, child overrides,
native hosts, role-only spans, placeholders and linked-anchor Alt behavior.

A separate [Label/FieldLabel oracle](../reference/capture-document-label-selection.mjs)
records 48 actual source cases. The native differential regression compares their
programmatic membership, including ancestor, host and child declarations. In the
associated FieldLabel scene, a child Text override can leave no pointer selection
after the label focuses its input, even though a programmatic range contains the
caption. That recorded focus/selection distinction remains a pointer-integration
gate; the new default policy and membership tests do not claim to resolve it.

[Native policy light](screenshots/native-badge-selection-policy-nova-light.png) ·
[Native policy dark](screenshots/native-badge-selection-policy-nova-dark.png) ·
[Native mixed document range](screenshots/native-badge-selection-commands-vega-light.png)

Explicit selected-glyph foreground now has a shared native Text paint path; see
the selection-ink checkpoint below. This is not full browser selection parity.
The Badge pointer comparison covers prepared text, horizontal padding, repeats,
movement and Shift in all four profiles. A second [Portal oracle](../reference/capture-badge-portal-selection.mjs)
records eight cases with inherited All/None, a nested Portal, a sibling Portal and
stable mounting across a logical reorder. Four actual Windows windows match
those clipboard results. The [read-only caption oracle](../reference/capture-badge-alert-selection.mjs)
adds cross-component drag ranges through the Badge, AlertTitle and AlertDescription
in every theme profile. Four DX12 profiles match those ranges and retain local
Copy when the application has no document. Wider source formatting and remaining hosts still need
integration coverage. Button and Badge remain in progress.

## Explicit selected glyph ink

[Source/native evidence and failure-to-fix captures](screenshots/selection-ink/evidence.json)

The SDK's Text::selection_foreground(brush) overrides glyph ink only inside a visible
selection. Text::clear_selection_foreground() and None in selection_handle().foreground_state()
restore each original span color. A background-only selection preserves original ink, as the
installed official Badge/Chromium capture demonstrates. Ordinary component selection is not
silently changed to white.

The runnable examples/selection_ink.rs uses the real Badge, its public Text label and prepared
selection handles. The browser reference imports the pinned official Badge unchanged. Four
Nova/Vega light/dark profiles exercise background-only, explicit white, transparent, custom
colored and partial-ligature selections. The pixel verifier rejects changed/missing source
inputs, original ink disguised as white, old ink under transparent foreground, and changes
outside the actual range. This checks glyph color and locality, not full raster equality.

One optional shared Text cache retains prepared glyphs only while explicit foreground is enabled.
Pointer range and visibility updates reuse those layouts without another shaper or text load.
Tileink shares glyph keys across disjoint brush domains and enforces their local bounds after
retained scaling/rotation, so transparent foreground is a replacement rather than an overlay.

Native line-box selection extents can still differ from Chromium's font Range rectangles.
Highlight decoration colors, platform/UA default selection paint and the broader document
interaction gates above remain open. This checkpoint does not promote Badge, Card, Input,
Questionnaire or the full port to verified parity.

## Highlight background geometry

The [selection paint checkpoint](selection-paint.md) separates measured highlight
background pixels from DOM Range font rectangles. It adds font overflow, empty/
continued lines, omitted wrapping blanks and shared pixel domains without changing
copy or logical range geometry. Full parity remains open; the strict source/native
matrix retains its unresolved mixed-font and internal single-line centering cases.
