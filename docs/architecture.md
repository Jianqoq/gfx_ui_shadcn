# Native architecture

Dependency direction: consumers -> gfx_ui_shadcn -> gfx_ui. No gfx_components dependency or wrapper.
Official Base source owns anatomy and semantics; official style CSS owns dimensions, visual states,
spacing and typography. Theme tokens and style metrics are separate from interaction controllers.
Components retain their gfx_ui nodes across state changes. Hover/focus must not remount content.
Bindings initialize immediately, retire old sources on replacement and end with the owning node.
Semantic activation unifies pointer, keyboard and accessibility. Availability follows each pinned
primitive: a disabled button blocks input/focus, while an ARIA-disabled span may remain focusable
and opaque. Visibility hides absent parts from layout and semantic traversal.

Native style defaults must match upstream/config.ts, not the first item in a style list.
App migration and retirement of its old library must preserve domain-specific chart behavior and
saved application data; existing App dependencies remain until their native replacement is ready.

Checkbox and Switch bind explicit checked, disabled, read-only and invalid cells. Checkbox mixed
state is a separate cell, matching Base UI rather than overwriting its underlying checked value.
Changes run one cancelable transaction for pointer, keyboard and native semantic activation.
Read-only/disabled state is checked before callbacks and before commit; callback errors never
commit the proposed value. Keyboard focus modality survives a disable/enable pair until real blur.

Native opacity requires a generated opacity scope; setting a Rect property alone does not fade
its children. Checkable controls use an opacity surface for body and glyph/thumb, with the outer
validation/focus ring outside that scope's bounded clip. Ring alpha includes disabled opacity.
Native acceptance checks both body pixels and pixels outside the disabled invalid control.

Progress retains the authored value separately from its indicator ratio. Completion requires a
finite value equal to max; neither the displayed number nor automation value is clamped. The source's
IEEE-754 arithmetic is retained, including NaN geometry for equal/overflowing domains. Nonfinite
numeric automation is cleared while its readable text remains. Invalid native domains are rejected
before retiring accepted bindings. See [Progress](progress.md) for the failed-first official-source
regressions and the remaining composition, Intl and animation fidelity requirements.

Browser references generate installed components from immutable official source/style files using
the hash-verified upstream style-map creation and AST transformation functions, and pin Base UI.
Fixture layout, local imports, TypeScript loading, style selection and icon selection are adapters.
The base CSS layer must come from the pinned registry BASE_STYLE, not the documentation website.
Copying site base rules had added a mobile .6 pressed opacity absent from installed Button. The
AST-based registry reset and a failed-first generated-CSS test fix that reference root cause.
Font selection/shaping remains explicit fixture environment. Earlier site-base captures require
fresh paint evidence before claiming installed-component fidelity. See [Input Group](input-group.md).
Every reference scene loads the same Inter asset as its native counterpart. Reference generated
CSS, node_modules and build outputs are ignored; the entire harness is excluded from the Cargo
package. Runtime components continue to depend only on Rust/gfx_ui, with no legacy component use.

Card now has seven independent native container parts, with no precreated header/title/footer or
surface/copy/body/rule wrappers. Its real dynamic root paints background, rounded child clip,
outside-only ring and independent Vega shadow. Core forwards the same rounded paint/input
boundary through root aliases to externally authored static children; callers need no second
clip annotation. Runtime mutations preserve the authored static prefix. The ring occupies no layout
space; Nova Footer's border reserves one pixel before padding. Window-local ancestry and effective
data attributes drive spacing, nested/hidden selectors and small-title inheritance. The attributes
of custom hosts participate through the shared index. Source-absent siblings are excluded when
resolving direct edge images. Stable frames reuse structural facts; palette changes remain paint-only. This replaces the fixed-template root cause, rather than
adding flags or layout offsets. See [Card composition](card.md) for evidence and remaining gates.

Checkbox explicitly uses Space-only semantic keyboard activation. Enter must not toggle its bound
value; form submission remains the form controller's responsibility. Switch keeps Enter+Space.
The same native and pinned Base UI 1.6.0 scenes assert the underlying mixed checkbox value, not
just aria-checked="mixed", because mixed accessibility text can conceal an incorrect toggle.

Button uses the same bounded opacity surface/external-ring split as checkable controls. Every SVG
is parsed before model retirement, so a failed icon replacement leaves the previous text, events
and disabled source intact. Link underlines are drawn against shaped text baselines and do not
alter layout. Expanded/invalid state is reactive and cleared on reconfiguration when absent.
Dark Outline and dark hovered Ghost intentionally follow Tailwind's higher-priority dark rules,
including when expanded; the browser state matrix exposed and fixes this root-cause discrepancy.

Transitions retain one paused timeline per bound value. They retarget from the painted value,
shorten a reversal, interpolate premultiplied Oklab colors and use Tailwind's standard timing curve.
`Theme.motion` defaults to 150ms; `VisualTransition::Instant` applies immediately and cancels pending
motion. Replacement/unmount cancels the retired timeline. Native and official browser scenarios
assert held-pointer continuation outside the button, Space-only pressed visuals, immediate Enter
activation and suppression of the one-pixel press translation for popup triggers. Pointer and Space
press facts are independent; blur or disabling clears both. No content remount is used for hover.

AspectRatio has a real dynamic layout root and does not clip, replace or remount caller content.
Its root is an ordinary relative block: either dimension can determine the other, and content-based
minimums follow the same layout algorithm as every other native block. Zero, negative and non-finite
ratios select automatic sizing, matching invalid/degenerate CSS rather than retaining a stale ratio.
The optional generic root preserves caller-owned decoration and arbitrary composed content without
another layout wrapper. All layout is delegated to official Taffy. Upstream intrinsic/automatic
minimum sizing differences are recorded in `aspect-ratio.md`; do not vendor, patch or maintain a
Taffy fork, and do not compensate through component-local height probes. Kbd uses one DynChildren
root with fit-content width, not align-self:start: the latter incorrectly top-aligned hints in a
centered row. Native text/SVG defaults inherit across arbitrary caller-owned content. The Tooltip
selector follows actual ancestor attributes; source slots and pointer-inert defaults apply on the
same root, while explicit child declarations keep priority. Icon parsing precedes model changes,
and reconfiguration retires only incoming theme ownership. See [keyboard hints](kbd.md).

Skeleton and Spinner retain one reusable cycle per actual root. Effective visibility and
`Theme.motion` determine whether it runs. Hidden widgets and Instant policy cancel the timeline
and reset the visual to its initial frame. Theme reconfiguration changes the input subscriptions
without replacing the cycle or clearing caller-owned events and animations. Unmount retires
the trigger. The real native-window lifecycle test verifies idle after hiding or disabling
motion, then verifies resumption after showing and re-enabling it.

Skeleton's DynChildren is the surface and the direct parent of both runtime and statically
declared children. Its two-second pulse applies cubic-bezier(.4,0,.6,1) separately to each half.
The native opacity group composites overlaps before applying alpha, including content outside
the layout box. The scope crosses component aliases so layout and paint agree on child ownership.

Spinner uses the official Lucide Loader2 vector and Status semantics on one SVG root. The
one-second rotation uses the center of its resolved layout, including a non-square viewport
when flex layout shrinks it. Its vector source and animation survive reconfiguration. Native
currentColor reads the nearest text-color declaration. A solid color is used directly, with theme
foreground as the fallback. Rotation changes the presentation transform without rebuilding SVG paint or layout.

The editing surfaces use gfx_ui's TextEditHandle, sharing its actual shaped buffer and selection.
This separates text mutation/navigation from the shadcn skin and avoids cloning a second buffer
for each key. The core preserves blank paragraphs and their line endings across style rebuilds;
pending-property materialization keeps both measurement and paint invalidation. Input-specific
normalization, validation, history, IME and platform deletion rules remain surface responsibilities.

Reference generation must preserve official utility-class precedence. Unlayered scoped cn-* CSS
was a false reference: its component rules overrode ButtonGroup joining and consumer className.
The installed-source pipeline fixes that root cause without editing upstream source or changing
native padding/weights to match broken CSS. Generated TSX stays outside the shipped Rust library.
A browser regression checks actual connected corners/borders and focus ordering after expansion.
Input and Textarea now share an independent retained native editor. Event routing, editing
transactions/history, geometry/IME placement, and resizing are separate modules. Their skin binds
only renderer primitives. The controller owns one shared TextEditHandle, not a second buffer.
Cancelable/failed proposals restore both value and selection; reentrant application publications
win over an older edit. External replacements retire history, and reconfiguration retires old
watchers/commands. IME preedit is display-only and commits as one undoable edit. Read-only, disabled
and retired controllers cannot mutate. Empty preedit restores the original selection.

Input source values strip line breaks; pasted multi-line text inserts spaces, matching the pinned
Windows browser acceptance. Backspace treats extended emoji sequences as a unit while deleting
ordinary combining marks individually. Full platform editing parity is still open and documented.

Caret navigation uses the shared shaped selection, scrolls long input text within a clipped
viewport and places the native IME candidate window at the visible caret. Edits restart the same
blink timeline instead of allocating a new one. Textarea content starts at its top padding: the
initial shared center alignment incorrectly centered an empty textarea, fixed at the layout rule.
Its resize affordance is a foreground overlay after the focus ring; a regular child was intercepted
by the later ring hit layer. Native pointer-drag acceptance now verifies the real resize transaction,
not only the handle's bounds. This fixes hit-layer ownership rather than enlarging hit geometry.


Input/Textarea publish read-only and multiline metadata separately from enabled/setter state.
Field relationships carry ordered label/description IDs and a separate error ID through the
renderer snapshot into native accessibility. A hidden/error subtree never leaves a dangling ID.
Disabled structural ancestors suppress descendant actions, including when the semantic snapshot
starts inside that subtree. The renderer carries availability during traversal rather than adding
an ancestor walk per semantic node; native routing and published capabilities now agree.

FieldError resolves child precedence and optional-message deduplication once for its semantic and
visual paths. Duplicate messages preserve insertion order. Missing/empty messages still count as
unique keys before choosing scalar vs list rendering, exactly as the upstream implementation;
a list can therefore have one or zero rendered entries. The root is Alert, multiple messages use
List/ListItem, and no part installs focus or activation. Each list row is keyed by its index in the
deduplicated sequence before empty entries are skipped. The retained collection updates row text
and its accessible name together, removes only keys that leave the list and keeps the remaining
native identities through source and theme changes. Switching to scalar, custom or hidden
feedback retires the generated rows. The caller-owned custom node stays retained.
The collection submits structural changes through the renderer's owner-scoped mutation path.
The list marker sits outside the 16px message gutter.

Field structural roots are plain native layout containers, so external component hierarchies can
compose them without an opaque dynamic-host layer. FieldGroup contains inline size and publishes
its content-box width. Responsive Field follows the nearest FieldGroup's 448px breakpoint unless
the caller supplies a FieldGroup context. Field registers width declarations for its immediate
source children in the committed layout tree, so a resize or dynamic child update can settle
before paint. The renderer resolves explicit widget widths before the Field declaration and
uses component defaults when a child leaves the Field. Retained contexts also carry orientation,
content placement, disabled/invalid state and containing-label focus. Controls share these
state cells through resize without remounting.

FieldSet models the first legend outside the anonymous flex content box. Only that first legend
escapes disabled availability; the remaining content inherits it. The legend's own margin, rather
than a second root gap, separates content. Field typography lives on the part owners.
FieldContent supplies unitless snug leading; FieldLabel resolves it to 19.25px at 14px.
FieldTitle uses the installed text-sm leading, 20px at its default 14px size.
Description uses unitless normal leading, 21px at 14px. Title and legend inherit the real
ancestor's foreground, with theme ink for standalone instances lacking that declaration.
An invalid Field supplies destructive ink. Description, separator captions and error
feedback declare their own local colors. Error markers read the alert's effective color
and the retained row text uses its normal inherited declarations.

These rules reach authored hierarchy children and dynamically mounted content through
the renderer cascade. Explicit owner and Text declarations take priority. A changed theme
or input context updates the current declaration without rebuilding content. Empty title
slots leave flex layout, and disabled title opacity groups the complete physical subtree,
including externally authored descendants.

A renderer root-alias position bug had put external children at an ancestor's origin.
The pinned core revision propagates the component root's layout-global position and
covers the fix with a permanent multi-level composition regression.

Associated labels request focus before deferred activation of the target's existing transaction.
They neither synthesize pointer input nor mutate checked values directly. The painted outer ring
has interaction disabled: otherwise its overlay intercepts the nested control even while visually
transparent. A failing-first hit-path test and real nested-control clicks cover this root cause.
Core revalidates target
availability and modal ownership before delivery. Wrapped labels track focus-visible from their
committed control; native nested-control clicks toggle only once. Dynamic factories modify only
candidate resources: LabelLink publishes a target when its control actually mounts. Actual
unmount clears its focus/target, since deferred Blur handlers can already have been retired; an old
control cannot clear a replacement's link. Removing a plain label's explicit target disconnects it.
These are lifecycle root-cause fixes with unit and real-window regression coverage.

Official shared variants map data-horizontal to data-orientation. FieldSeparator keeps the
Separator's explicit 1px height at top:50% inside its 20px row. The former auto-height override
stretched it into a 10px strip because the browser reference omitted that shared stylesheet.
Removing the compensation fixes the cause; native layout and computed-browser regressions
protect the actual rule thickness in both styles.

Label and FieldLabel share LabelLink rather than implementing separate click/focus controllers.
Explicit targets take priority; otherwise the first committed, connected descendant is associated.
Later connected descendants do not steal it. Each control's relationship snapshot reads the current
association directly, so retargeting clears the old accessible label without remounting controls or
allocating per-control reactive subscriptions for paint/layout/theme updates. Candidate factories
publish descendants only after Mounted. Connection ownership must be authorized before metadata is
changed: a rejected candidate previously corrupted a committed control's accessible label, now
covered by a failing-first rollback regression.

Focus-visible belongs to any connected descendant, independently of the default associated control.
The shared policy remembers the actual focus owner and clears it only on that owner's blur/unmount.
Native and official browser acceptance cover keyboard focus on a second nested checkbox; tying the
label's focus state to only its first/default target was an incorrect selector translation. Clicking
an unassociated label or one whose target cannot focus clears the old input focus; preservation is
only the bridge to a valid deferred focus/activation transaction.

Both label skins replace only their root's owned event handlers. Recursively dropping events also
retired caller-owned controls inside their retained custom host; a semantic invokable flag alone
could not expose that bug because it outlives event registration. The regression checks the actual
handler registry, with real native label/control clicks as independent interaction evidence.

Standalone Label keeps the source's disabled selectors separate. A disabled group fades the entire
surface and suppresses pointer availability; a disabled native peer fades the label and changes its
cursor while leaving custom children enabled. peer-disabled means a real :disabled peer, such as
Input, not Base UI's span-rendered Checkbox. The browser fixture verifies this exact distinction.

Text fidelity requires logical measurement before paint fitting. The renderer now shares a shaped
size calculation between intrinsic layout and Text::measure_text_size and preserves fractional
advances/line heights. Per-leaf ceiling previously expanded the default button from a 106.0664px
text advance to 107px and fractional line boxes from 19.25px to 20px, shifting later fields downward.
The core fix, component line-height regression and bundled-Inter advance test cover the real source
of this discrepancy; component padding and weights are unchanged. The Inter test verifies the
actual selected font bytes and the official browser's 14px/500 shaping advance. This establishes
font/measurement agreement for that case, not complete rasterizer or optical-sizing parity.

Installed FieldLabel overrides standalone Label's 14px leading-none with 19.25px leading-snug.
The former reference cascade hid this override and led native form rows to be 5.25px too short.
Use 19.25px for FieldLabel and retain 14px for independent Label. External hierarchy tests check
full email height (112.25px), responsive stacked height (59.25px), and stable nodes across the
448px orientation boundary. This fixes the component typography contract at its source, not by
adding compensating margins to form fields. The installed browser independently asserts both
its computed line height and composed field height.

ButtonGroup is an ordinary retained group, not a roving-tab composite. Its typed handle queues
native children with membership installed before setup. Core's read-only committed order controls
first/last slotted-child geometry. Reservations and rejected candidates leave live joining
untouched. Effective data-slot declarations on physical child roots override the typed member
defaults. Explicit removal restores the original contour, and an empty value still counts as a
slot. Hidden slotted children still count as CSS structural siblings when present in the source.
Any direct button-group marker adds the source's 8px gap. Slot and presence revisions reconcile
the final declarations before layout, and general data changes keep the cached joining state.
Reorder, insertion and removal retain the surviving widget identities. The model publishes all
geometry together outside container borrows, allowing observers to enqueue a later commit.

The foreground source is presentation-only. Button uses its actual focus-visible/disabled facts;
Input/Textarea use their native editing focus. For other members the group passively observes the child's existing focus and blur.
Observing painter order cannot register a new keyboard focus target. Focus does not publish membership geometry, reorder layout/Tab traversal, rebuild children
or touch their values. A real-window test samples the focused middle button's ring over its next
sibling, checks stable IDs/bounds, and observes zero membership recomputations across focus/Tab.
It also verifies ordinary arrow behavior, disabled skipping, orientation changes and live reordering.

Member adapters apply the same joined corners to body and external ring and bind the four-edge
border source to core's paint/layout synchronization. Group-specific small-button radii follow the
parent recipe. Input flexes to remaining space; Textarea keeps its own sizing. The native opacity
envelope preserves the skin's padding+border minimum: 22px normally, 21px for the tested horizontal
middle input. Otherwise flex-basis:0 reduced its semantic/focus box to zero while its inner surface
still painted an inset. Installed-browser and native layout regressions independently check the
100px URL group, including prefix width and input position. This fixes the box-model boundary.
ButtonGroupText owns its typography on the actual painted root. The original leaf-level
rules left late native children at the outer line height and SVGs at intrinsic size.
A retained text overlay now supplies the source's 14px size, 20px line height and medium
weight. Inherited ink, descendants' explicit dimensions and authored same-root text fields
keep their precedence. An authored render root retains its own focus and activation.
The SVG scope provides 16px fallback sizes, inherited currentColor and a passive pointer
default throughout the subtree.

ButtonGroupSeparator defaults to Vertical independently of standalone Separator. Its pinned
zero-cross-axis-size selector behavior is preserved; explicit native size overrides remain possible.

Owned effect watchers have an active guard in addition to subscription removal. State delivery
copies callbacks; a callback copied before reconfiguration used to overwrite the replacement's
new value even after unsubscription. A failing-first test reproduces this precise replacement
sequence. Clearing/replacing/unmounting the scope now prevents copied retired callbacks publishing.

The completion inventory is derived from the pinned TypeScript syntax tree, not regular expressions.
Direct runtime declarations, aliased/barrel exports and exported recipe helpers all count; private
helpers and type-only exports do not. The source SHA is checked before inventory updates. This is a
root-cause correction for omitted roots/barrels and falsely public hooks, not a reduction of scope.
The completion gate checks all 64 registry entries and 387 public runtime exports.

Alert is a real grid root with independently mounted AlertTitle, AlertDescription and AlertAction
parts. Its optional direct SVG spans two rows; title column placement follows icon presence. Grid
tracks retain auto min-content semantics rather than hiding overflow with a zero minimum. Titles
and descriptions explicitly use word wrapping. Nova and Vega keep their distinct padding, column
gap and action insets. All four parts preserve node identity across variant/theme/text replacement.

AlertContext retains stable color/style outputs across root reconfiguration. Related palette colors
publish in one batch so observers and reentrant replacements never see a partially updated palette.
Action membership counts mounted parts, including hidden ones, and ends on actual unmount or
candidate rollback. Factories may configure a detached action before the normal candidate commit;
known ancestry must belong to the supplied Alert. A caller can use an absolute DynSlot for optional
actions without adding a flow/grid item. Native Rect paint requests a retry when a child factory or
unmount changes its parent's style after preparation; no stale-padding frame is presented. Headless
semantic_snapshot prepares one frame without paint, so the lifecycle regression explicitly drives
the preparation and subsequent property flush, while real-window acceptance checks presented bounds.

The Alert work exposed two core root causes: component root aliases replaced their private layout
children when application children were added, and text min-content measurement used max-content
width. Both are corrected in the pinned gfx_ui revision, with independent failing-first regressions.
The native component does not compensate with painted offsets or overflow clipping.


Toggle owns an independent pressed boolean on a native Button role. Pressed is neither checked
nor selected; the core snapshot, AccessKit tree and automation wait contract retain that distinction,
including absent versus false. Pointer, Space, Enter and accessibility activation share one request.
Cancellation, callback errors, disabling or retiring an owner do not commit a pending proposal.
A callback's explicit controlled publication supersedes the proposal, avoiding stale overwrites and
extra revisions. Reconfiguration disconnects only the old model and root-owned handlers/timelines;
it preserves caller-owned dynamic children and their actual event registrations.

The Toggle focus ring is a paint-only, interaction-disabled overlay. Otherwise it intercepts custom
content even when transparent. Real-window acceptance failed on this occlusion, then exposed the
separate recursive-handler teardown bug after reconfiguration. The same acceptance now checks
click delivery and stable child identity before and after replacement, with the parent focused so
its visible ring cannot mask the regression. These are root-cause fixes, not hit-test offsets.

The public native toggle recipe retains Nova/Vega size, minimum width, optional SVG data markers,
outline, invalid, pressed, hover and focus-visible rules. Nova transitions all supported channels;
Vega transitions foreground and ring, with background/border and disabled opacity immediate.
The disabled opacity envelope includes caller content; Vega's outline shadow scales independently.
Stable foreground output lets caller-authored content explicitly follow the native palette.


ToggleGroup supplies retained context before a queued ToggleGroupItem's setup. The item is the
same native Toggle implementation, with group-owned pressed state, combined availability, optional
variant/size overrides and cancelable selection. The parent reads only committed child order;
reservations and failed candidate factories never affect the live list, focus entry or values.
Members hold a weak model reference, preventing an internal owner/member retention cycle.
Reordering and removal retain surviving widgets. Removing a selected item does not delete the
source value, matching the primitive's externally owned value array.

Each group has one sequential Tab entry, initially its first enabled visible member regardless of
selection. Every available member remains pointer/programmatically focusable and exposes Button +
pressed semantics. Focus updates direct Tab policies and presentation-only painter foreground,
without recomputing selection, style membership, child order or layout. Arrows, Home/End, looping,
RTL and disabled/hidden skipping request normal deferred native focus. Space/Enter/pointer/accessibility
use the same item-then-group transaction. Either callback can cancel/error; disabled, retired and
reconfigured owners cannot publish an older proposal. Explicit source publication in either callback
supersedes automatic commit. Callers can reject a controlled proposal with Cancel, or explicitly set
the shared source (even to the same value) to announce ownership of its outcome.

Preserve the complete official stylesheet pipeline, including shadcn's custom variants and
`tw-animate-css`. The data-horizontal/vertical aliases map to data-orientation; they are not
missing Base attributes. Omitting the shared stylesheet in the reference concealed vertical
layout, joined caps and shared borders. Native orientation now controls column/stretch layout
and committed first/last member geometry. Hover/focus does not republish membership geometry.
The wrapper still consumes orientation without passing it to the Base primitive, so its actual
keyboard navigation remains horizontal, with no aria-orientation. Layout and keyboard behavior
are separate source contracts; do not infer either from an incomplete CSS harness.



Owned scalar watchers register their cancellation guard and observer before the initial synchronous
delivery. That delivery can itself clear/rebind the scope. Previously the outer watch registered its
old observer after the replacement completed, allowing a later old-source publication to overwrite
the new value. The failing-first eager-delivery regression complements the existing copied-callback
retirement regression; both subscription entry and later dispatch now honor the same owner lifetime.

Button's surface uses the renderer's padding-box background clip, matching bg-clip-padding.
Its transparent border remains part of layout and hit testing, but no longer adds a visible
one-pixel background frame. The native-window regression samples the transparent edge, then
presses that same edge to verify the original hit target. See [typography.md](typography.md)
for measured box/line-height fixes and the shared baseline correction and remaining raster-fidelity limits.

UI line geometry comes from the pinned renderer's `text_layout_runs`, shared by drawing,
underlines and editing geometry. Font extents are rounded before upper half-leading is floored;
fractional advances, heights and scrolling are retained. `text_hit` handles the same line boxes
and direction-aware grapheme positions. No compatibility mode or component-specific vertical
compensation remains. Core caret lookup includes empty paragraphs and preserves initial geometry
before the first shape. The 48-case browser comparison exercises the actual retained native
Text path, rather than requiring the raw shaping buffer to report integer browser baselines.

Caret X placement additionally respects the cursor's boundary affinity and glyph direction:
a soft-wrap byte boundary can belong to either visual line, RTL logical start is the physical
right edge, and ligature carets use the same grapheme advances as pointer hits. Empty lines honor
alignment. The pinned core isolates that geometry and has failing-first wrap/RTL/empty regressions;
it preserves shared line tops/heights and the initial unshaped IME fallback.


Pagination keeps the official seven-part hierarchy as independently composable native widgets.
Navigation, list and list-item roots are real dynamic containers. Current-page metadata is separate
from selected/checked/focus state and reaches native accessibility. Ellipsis is wholly excluded,
including its hidden descriptive copy. Applications own their page model and navigation callback;
Pagination does not invent page-count state or change the current page itself.

PaginationLink binds its active cell to Button's shared reactive variant source. Changing active
state retargets the existing visual recipe and preserves the node, focus, callbacks and parsed
icons. Replacing the source retires its watcher; failed icon validation leaves the previous link
and its bindings intact. The shared control now accepts an explicit ActivationKeys policy so
Enter-only navigation has neither Space activation nor a false Space pressed visual. Ordinary
Button retains Enter+Space as its default.

Previous/Next keep their physical asymmetric padding and default accessible names when their
text is hidden. Their default <640px rule watches logical window size before layout and only
publishes when the breakpoint changes; an explicit compact source can override it. This is the
source's viewport breakpoint, not a pagination-container breakpoint. Theme/style changes retain
caller children and use the source's 2px/4px list gaps and 32px/36px ellipsis footprints.

Replacing a control's keyboard policy while Space is held retires that press if the new policy
no longer accepts Space. Pointer hold remains independent, and an unchanged eligible Space policy
preserves its existing hold. This fixes stale pressed visuals at the shared control source rather
than resetting every press during reconfiguration or compensating in Pagination.


Button's Vega Outline recipe binds the official `shadow-xs` offset, Gaussian sigma and color to
one retained motion progress source. Nova and the other variants have no such shadow. Changes
reuse the widget, semantic identity, layout and data; color and geometry animate on the existing
150ms cubic(.4,0,.2,1) timeline. Surface opacity includes the current shadow, so disabled fades the
combined output once. CSS outer-shadow paint is provided by Core's explicit `.outer()` mode:
Gaussian convolution followed by border-box knockout. Analytic exponential SDF shadows are a
different effect and cannot be substituted or made faithful by reducing their alpha.

The paired button-shadows reference renders six normal/disabled variants in both modes. Its dark
canvas is intentionally gray with unchanged official dark tokens, exposing accidental black
interiors under translucent fills. Acceptance samples actual browser/native composite pixels,
checks at most one byte per RGBA channel of difference, and verifies retained identity/bounds
through Ghost → Outline. Browser CSSTransition samples at 0, 37.5, 75, 112.5 and 150ms verify
animated geometry/color; tests allow only Chrome's six-significant-digit length serialization.
This closes a specific shadow gap; it does not imply Button's remaining public composition and
attribute contracts, or every component using shadows, are fully verified.

## Typed radio composition

RadioGroup and RadioGroupItem use native typed values (`Clone + PartialEq`) and an explicit weak
window-scoped context. Items may live inside arbitrary native rows. After descendant preparation,
the group reconciles actual committed tree order; it caches that order by layout-tree scope,
topology generation and membership revision. Ordinary paints and selection changes do not traverse
the tree. Contexts from other windows or retired groups fail before replacing an existing item.

Managed values commit only after a successful, accepted change callback and a second live-policy
check. Controlled values only notify; explicit callback publications, including round trips, own
the result. Rebinding retires old sources without replacing descendants or their handlers. Weak
membership and unmount cleanup prevent retained contexts/items from resurrecting a removed group.

Arrow keys wrap in both axes, follow RTL horizontally and skip disabled/invisible items. Home/End
do nothing; Space selects and Enter does not. Readonly arrows still move focus without selecting.
The default source Radio is a span: an ARIA-disabled checked item remains a Tab target and retains
full opacity/focus ring. Native-button composition instead blocks focus and uses disabled opacity.
These rules were checked against the installed pinned Base UI implementation, not inferred from
utility class names. Group semantic disabling and native input routing therefore remain separate.

The 8px dot is centered within the 16px bordered surface. Absolute insets counted the 1px border
twice and biased the dot; centered native layout fixes the cause. The source's overflow pseudo
hit target is 38x30, offset -11/-7 from the border box, not 40x32. Its semantic bounds remain 16x16.
A named successful native submission contains the typed value and optional form association;
serialization and application submission/validation policy belong to the native form host.

ToggleGroup retirement also releases event captures and its retained shared state. Keeping a widget
object alive after unmount must not keep callbacks/resources owned by that removed UI alive. The
failed-first lifecycle regression checks that ownership boundary independently of renderer removal.

### Dialog source contract and native lifetime

The complete official browser scene proves that default closing unmounts popup content after exit;
reopening resets an uncontrolled Input to its default. Native content therefore needs a scoped
mount factory, not a permanently hidden form. Explicit application-owned values retain their own
ownership. Opening focuses the first tabbable descendant, with a popup fallback; closing restores
its trigger/previous focus, and nested scopes unwind to the parent trigger. Tab guards settle on
an animation frame in the browser; inspect the stable target rather than a transient sentinel.

The Root supports modal, non-modal and trap-focus modes, cancelable controlled proposals,
Escape/outside/close/imperative reasons and completion callbacks after the 100ms animation. Nova
and Vega popup caps are 384/448 above the 640px breakpoint; below it both use window width minus
32, so a narrow Nova popup can be wider than its desktop cap. Nova has an inset footer surface;
Vega has a plain footer. Both use a 4px backdrop blur. These are source requirements for the native
parts, not permission to substitute the existing liquid-glass material or a hard-coded modal box.


The Dialog reference also verifies explicit focus policies: initialFocus=false preserves the
trigger on open; a target ref chooses the requested initial control. finalFocus=false leaves
BODY after unmount, while a target ref restores that chosen external control. These are distinct
from ordinary automatic first-tabbable/trigger restoration and remain required native behavior.


Dialog lifecycle acceptance now pauses the real source exit animation. At close-start the popup
and its focused control remain mounted, while background aria-hidden and document scroll locking
have already been removed. Return focus runs after unmount. Modal locks scroll; trap-focus hides
background accessibility but leaves scrolling and pointer policy independent; non-modal does
neither. Native scope flags must follow those separate lifetimes rather than one visible boolean.

With initialFocus=false, the external trigger remains focused. Tab reaches the following external
control before entering the portal. Default closing respects that external owner rather than
stealing focus back to the trigger. A deliberate programmatic external focus is also respected by
both trap-focus and non-modal roots when pointer/focus-out dismissal is disabled. Native Tab
containment must therefore be independently configurable from rejection of external focus
requests. Native Dialog will evaluate default restoration from the actual owner and close reason;
an explicit final target remains a separate policy.


### Native Dialog visual parts

DialogPortal retains a zero-footprint real owner with a separate full-window portal surface. Its
placement uses the neutral owner's global origin, never the previously translated surface. Window
resize updates logical dimensions before layout; explicit viewport sources retire on replacement.
The SDK registers zero-sized origin owners even when geometry never changes, so descendants remain
reachable to semantics and focus without a fake size/offset workaround.

DialogContent composes that portal, the Gaussian 4px black/10 backdrop, a centered popup and the
optional Close button. One shared phase changes opacity/scale only, retaining layout and identity.
The popup ring is an outside hard shadow, not an inset layout border. The pinned globals define
radius-xl as radius * 1.4; adding four pixels only matched the default token accidentally. Title
publishes a level-two Heading with its exact source line box. Description and explicit semantic
label/description associations remain independent.

Footer's committed child-order projection determines body presence before its root is prepared.
Changing visibility in after_prepare was too late for that layout snapshot and left an extra gap;
failed-first tests now cover initial empty, committed insertion and clear in the same layout pass.
Only the >=640px row gets justify-end; a reversed narrow column uses normal justification.

This visual-parts checkpoint preceded the Root implementation below. The visual-only fixture
still explicitly requests focus; its scope acceptance is separate from automatic Root behavior.


The source reference now pauses the real nested exit animation: a second Escape closes the parent
while the inner popup remains mounted and its button remains focused. Parent/child unmount ends
with focus on the original outer trigger. Both styles also assert the source animation is 100ms
`ease`, distinct from the common 150ms control transition curve.

Core suspension separates this exit-start boundary from final restoration. The native Dialog-parts
scene activates a scope in Mounted, then drives suspension through BuildContext preparation after
Escape. It checks actual native focus, the reappearing background semantics and unchanged popup/
input identity in all eight visual cases. This is explicit scope acceptance, not a substitute for
Root-controlled animation/factory unmount. Automatic entry work is tied to its scope, so a rapid
close cannot dispatch an old entry after suspension; later explicit user focus requests survive.


### Native Dialog Root and static form factories

Root owns one real zero-footprint DynSlot and one reusable timeline. A typed complete native body
is built before its Mounted entry hook, so first-tabbable focus does not depend on a delayed dynamic
child pass. Header/Content accept static bodies; Footer distinguishes static authored rows from
its optional committed dynamic projection. Existing parts keep their dynamic-host defaults.

The mount factory is a session initializer. A logical close actually tears down its body; externally
owned values remain external. Reconfiguration keeps a currently mounted body/IDs, updates shared
skin sources, and replaces the factory for the next mount. Context is weak, alive-checked and
window-scoped. Trigger leases retire individually; callback/observer resources retire with Root.
Open transactions clone callback ownership before delivery, track explicit state publications,
and batch accepted updates. A trigger with no payload clears prior trigger data rather than
interpreting absence as a request to reuse stale data; a failed-first regression proves the fix.

One 100ms ease track drives paint opacity/scale. An exit releases boundaries before animation ends;
real removal ends editor ownership and resolves final focus. A source-backed held-exit regression
found final resolvers running at exit-start. They now run only during actual popup cleanup, retain
the current owner until then, and complete once. Focus resolver configuration is cloned before
calling user code: a failed-first reentrant replacement test exposed a live RefCell borrow and now
covers both initial and final callbacks. These are ownership/lifetime fixes, not extra frame delays.

Six headless Root tests cover fresh identities, pre-commit closing, failed-candidate rollback,
retirement, cross-window rejection, static associations and live close visibility without remount.
The real window separately covers native Mounted/focus/keyboard/animation/teardown, including the
absence of an editor caret after close. Full mode/scroll/focus-out/detached-handle/render/accessibility
parity remains open as documented in dialog.md; no verification status is promoted.

Dialog scope reconfiguration reuses the current entry policy. Initial focus resolvers run only on
focus entry, including reopening during exit or physical remount. Previously a generation/mode update reran user
code despite no new entry; lifecycle regression coverage verifies the root-cause correction.


### Dialog physical unmount versus logical open

Source browser acceptance confirms actionsRef.unmount does not change the logical open source.
When it remains true, a fresh uncontrolled form remounts, the old managed trigger retires, and
another true completion is not emitted. A later logical close still emits false. The earlier
manual-unmount suppression incorrectly kept an open dialog permanently absent. Root now lets its
normal slot lifecycle remount, tracks open completion independently of physical mount, and clears
managed trigger ownership only after final-focus resolution. Controlled trigger sources remain
application-owned. Failed-first Root and real native force-open regressions cover this root fix.
The closing deferral is also synchronized to false while open, including external state changes
and canceled closes, rather than leaking a previous cycle into a later close.

The example's native scenario policy/assertions live in examples/dialogs/scenario.rs, separate from
its authored layout and form construction. No scenario policy is shipped by the component library.


### Dialog Portal keyboard order and focus-out policy

The current SDK adds opt-in focus-out requests with typed origin/direction and a logical Tab anchor.
The official browser proves that the pinned Portal does not close on a direct external .focus():
its forward Tab guard closes and continues to the control after the trigger, while reverse Tab
returns to the trigger without closing. Native Root follows that actual contract instead of a
blanket close-on-blur approximation. The SDK projects only keyboard order; layout, paint and native
semantic ownership are unchanged. Programmatic-only current owners retain their position.

Root derives live scope options from current mode, dismissal and active trigger, retaining only
the resolved entry policy. Comparing the full options replaces separate mode/generation caches;
a live dismissal change now updates atomically without rebuilding the body or rerunning initial
focus. The real native matrix covers veto/disable, direct and reverse focus, both trapped modes,
forward continuation and enabling dismissal while already open. Work happens on actual focus/Tab
transactions or changed scope options, without per-frame subtree traversal or data work.

Accordion Root is one real dynamic flex root, preserving direct caller-child ownership without
an extra decorated host. Values keep the pinned array semantics, including first-value comparison
in single mode, ordered appends/removal in multiple mode and application-owned controlled writes.
Proposals release borrows before callbacks; a newer explicit publication or configuration wins.
Weak window-scoped contexts reject cross-window composition and actual retirement. Unmount also
releases callback/source ownership, even while an external host retains the widget. Item now owns
its decorated Rect and typed/dynamic native body, with a stable generated value independent of
position. The not-last bottom border follows actual siblings (including non-Items) and is cached by
topology revision. Its callback precedes Root in the same cancelable transaction, with the value
revision captured before both callbacks. Trigger now provides the native h3/Button hierarchy,
ARIA-disabled focus policy and Nova/Vega recipe, with separate input/visual modules. It guards the
whole normal hit subtree while retaining Tab focus and window-level portals. Style and selection
updates retain node/glyph identity. Window/liveness validation precedes hook replacement; tokenized
part leases prevent obsolete cleanup from removing a newer registration. Typed Item content keeps
its authored layout mode; only intrinsic content hosts receive block flow. Native Content lifecycle is implemented; Item index and
inherited body styles remain pending; this checkpoint is not full Accordion parity.

## Native text dependency checkpoint

The Core dependency now pins merged Tileink native Windows glyph masks and one correcting
coverage transfer. DirectWrite supplies ordinary font masks from the same embedded font bytes;
layout, node identity and source style recipes remain native Rust/gfx_ui. Cached masks stay
color independent. Correcting texels before fractional interpolation and using one encoded
premultiplied RGBA representation keeps opacity-group insertion and motion from increasing ink.
Color emoji, explicit outline expansion and unsupported native faces retain the portable adapter.

The dependency has failed-first native-mask, variable-weight, buffer-boundary and GPU color
regressions. Actual fading, eighth-pixel movement, large-coordinate cancellation and SVG fallback
passed; the complete SVG baseline remains byte identical. Nova/Vega native Trigger captures are
regenerated from the exact published Git dependencies, with their real keyboard, disabled,
cancellation, twelve-rectangle and focus-band acceptance. The Inter 14/16px light/dark samples
retain 2.8-4.7% edge-uncertainty excess versus the browser and ink within 1.1%; these are sample
measurements, not a universal sharpness score or pixel-identity claim. Font validation does not
constitute full Accordion verification: Item index and inherited body typography remain pending.


## Accordion Content ownership

Content uses a real DynSlot and mount-scoped typed body factory. Selection/source changes retain
that physical body until default exit completion; retention/search policies preserve it while
hiding native semantics and hits. Search reveal is an explicit host hook through the same
cancelable Item transaction. One reusable 200ms ease-out keyframe drives only the clip height;
its authored endpoint restart differs intentionally from the shared CSS-transition retargeter.
Final-width body measurement updates the target on resize without rebuilding the factory or
restarting time. Initial/search motion suppression is shared by prepare and post-layout commits.
Window identity, weak setup captures and operation serials own queued mutations and retirement.
Permanent region-label derivations have a separate lifetime from replaceable configuration
subscriptions. Full typography/descendant inheritance and Item index adapters remain unverified.


## Responsive Input initialization

Both pinned Input and Textarea styles use `text-base md:text-sm`: 16px below the 768px logical
window breakpoint, 14px at/above it. Vega's previous unconditional 16px branch was incorrect.
The full Accordion editable-body capture revealed that difference and now checks native text
geometry in wide and narrow windows. Late controls initialize from Core's current viewport input
before observing future resize events; waiting for the next resize produced incorrect first-paint
metrics in dynamically mounted bodies. Focused tests cover both styles and fractional breakpoints.
This corrects the common Input/Textarea recipe and initialization; there is no scene-specific
font override or Taffy change.


### Accordion Item frame state and composite order

Root owns tokenized Item membership; native preparation sorts connected Items in actual tree order
only when topology/membership changes. Registration order and generated fallback values never
stand in for source indices. A path-pruned traversal excludes arbitrary body subtrees and unrelated
siblings. View state is one retained reactive source per Item, with source orientation metadata
and mounted/transition flags. Next-frame status uses owner-scoped native callbacks independently
of Panel keyframes; the Panel completing its current exit releases the mounted flag. Unmount and
Root retirement cancel reservations and clear retained flags even before the first layout. Old
callback resources are dropped after replacement state publication so destructor reentry cannot
observe a half-configured Root/Item. These rules are covered through public composition and actual
semantic frame boundaries, not a browser runtime or legacy component adapter.


### Named UI mono fonts

The pinned preflight and font-mono recipes contain a named fallback stack. Resolve available
SFMono-Regular, Menlo, Monaco, Consolas, Liberation Mono and Courier New in source order, then
retain the native generic monospace fallback. KbdGroup and Code Block share this selection
at initialization/configuration; palette updates and ordinary frames do not scan the database.
Do not replace the stack with an arbitrary generic face or compensate its advances with
font size, letter spacing or box offsets. The raw KbdGroup + separators exposed that error:
the source selected Consolas while the native generic choice produced a 1.376953px group
width error. Source-order selection now matches within 0.031250px across 104 real boxes.
Explicit leaf/author declarations retain their normal native priority.

### Inherited native text defaults

`Theme::provide_text_style(ctx, owner)` supplies Inter and reactive theme foreground at an application
or themed surface root. It preserves the host's inherited size/line-height/weight; it must not invent
a body reset over those declarations. Component recipes use native default declarations; authored
same-owner Some fields overlay only those fields, independently of registration order. Reconfiguring
or rebinding a recipe preserves the application's source. Explicit child declarations retain highest
per-field priority. Missing authored fields resume the current default before outer inheritance.
This fixes root family overrides erasing unrelated component typography, using gfx_ui's shared
registry and cached native ancestry rather than a component-local cascade. See text-style.md.
The provider is an owned derived value retained by gfx_ui until replacement/removal, with no additional
bridge or stale theme watcher. Parent defaults continue through arbitrary native children and late
dynamic factories. Panel-specific styles are separate: Accordion provides only 14px/20px text-sm,
so it preserves the parent's chosen foreground/family rather than introducing an extra color rule.
The example no longer writes body font attributes by hand. Native Paragraph spacing is resolved
separately through its weak prose context; link recipes remain required before full Accordion
verification. Ordinary font inheritance alone does not prove either descendant recipe.

The browser fixture's body uses 14px/20px; an independently sized 20px child retains that 20px line
height. These measured inherited values are not a reason to hardcode 16px/24px (or any font metrics)
in the color/font-family theme provider. A failed-first public regression preserves an outer
30px/44px declaration through theme provision, repeated binding and late dynamic Text mounting.


### Prose ancestry and whole-window retirement

Native Paragraph accepts a weak window-local prose context. A recipe participates only within
its owner's actual ancestry; non-last-child means the actual parent's last element, including
ordinary/hidden siblings. Structural generation plus source liveness cache this lookup. Binding
the margin source once preserves a caller's later inline declaration through reorders. This
resolves the generic source selector instead of teaching each example a fixed spacer.

Prose and Accordion Content use on-unmount cleanup leases whose Drop also executes retirement.
Only registering a callback body misses whole-context destruction when a retained widget still
owns the model. The failed-first Content factory regression verifies that the application resource
is released in that case, while a separate prose regression verifies that retained source objects
cannot keep contexts alive. Retirement publishes the dead state before dropping application
factories and is idempotent. This is an ownership fix, with no Taffy/layout compensation.


### Shared binding cleanup also owns whole-window teardown

`Bindings::attach` now retains an owner cleanup lease, whose Drop calls the same idempotent
`clear` used by actual node removal. Registering only a callback body leaked application-owned
binding resources when the whole native context closed while a caller retained the widget/scope.
The failed-first regression reproduces that exact lifetime; a separate real-node removal control
already passed and verifies reentrant clearing runs each retirement once. Input event rebinding
also preserves the owner lease until actual removal or window teardown. The lease fixes the
shared ownership seam used by native controls, without per-component window-close handlers.
Reconfiguration still clears the existing batch and may register a new batch for its live owner.

The renderer pin includes native hyperlink role and separate destination metadata. Addresses
reach automation/AccessKit without overloading a label/value or inventing activation/focus.
This metadata prerequisite alone does not prove native link styling or completion of the full
Accordion recipe. Text-link acceptance and the remaining composition work are recorded below.


### Native text-link policy and source decoration

TextLink separates routing/activation from its source skin. It keeps a stable layout/control host,
a Text label and an out-of-flow focus cue. A weak prose context applies only within actual native
ancestry, cached across unchanged frames. Its hover provider declares only foreground, preserving
outer type metrics and explicit Text declarations; color changes use Core's paint-only path.
Navigation requires a host handler and destination together. Invalid/foreign/retired configurations
fail before replacing bindings. Replacement/window cleanup retires old route guards, while URL
metadata remains separate from names/values. Removing href revokes activation/focus and resumes
cursor inheritance without disabling hover. The placeholder's visible content is exposed as static
text; raw native Text drawing cannot be assumed to supply an anchor's accessible name automatically.

The source auto-focus cue paints a 2px device-fitted stroke at rest despite its 1px computed CSS
outline width. Only that cue opts into pixel fitting; its layout/control/Text keep exact coordinates.
This addresses the failed-first actual focus-band comparison, rather than adjusting Taffy sizing.
The generic PNG reader is shared by Accordion and prose-link comparisons. The new text helper
has real source/native acceptance; rich inline composition/full component gates remain open.


Empty has six independent native parts without a prebuilt heading/image/action template. Its real
surface owns decoration and inherited text defaults; changing Media from Icon to Default releases
both fixed dimensions and icon-only rounding. Source replacement and whole-window teardown retire
all live defaults. Native tracking is em, so the source tracking-tight value is passed without a
pixel conversion. The separate default/optical-none browser evidence in [Empty](empty.md) exposes
the outstanding variable-font optical axis rather than hiding it with component sizing offsets.


Collapsible's pinned wrapper is deliberately unstyled. Its three native parts add no Accordion
padding, chevron or default height keyframe. Root open proposals are cancelable and preserve
controlled ownership, explicit publications and newer requests. Trigger disability can inherit
or explicitly override Root while retaining Tab focus. Root does not semantically disable the
whole Panel subtree. Content physically unmounts by default; retention preserves its typed body.
Until-found hides body layout/paint/input while retaining the Panel's own padding/background.
The body visibility alias adds no layout node and never replaces the caller's own visibility.
Visibility publishes immediately when a factory closes its owner; queued safe-phase removal
cannot paint obsolete content for one frame. Source evidence and remaining gates: [Collapsible](collapsible.md).


Sheet and Dialog share one native Base modal controller and retained content host. Their private
presentation seam owns recipe-specific geometry and timeline sampling; it does not fork focus,
scroll lock, dismiss, transaction or mount behavior. Sheet's side is reactive and does not remount
content. Its 200ms popup and 150ms backdrop are independent samples of one native gfx_ui timeline;
actual popup completion owns removal. Header/Footer are authored containers with auto free-space
placement, without a fixed-height workaround. Source geometry, native evidence and remaining
parity gates are recorded in [Sheet](sheet.md).


Popup shadow lists are authored in CSS front-to-back order and held as one native primitive
property. Sheet supplies both shadow-lg layers; Dialog supplies its one foreground/10 layer.
The recipe depends on side/palette, not viewport or animation progress. Core records borrowed
layer data without per-frame Vec/brush copies, reuses one layout/hit/retained identity and unions
all active layer extents for subtree opacity. This replaces the missing-layer primitive limitation;
actual profiles and remaining full-component gates are tracked in [Sheet](sheet.md).


### Window-local structural selectors and Alert Dialog

Card and popup families share the private part_index ownership/cache engine. It stores weak native
root registrations in the window, publishes family-specific facts only when topology or semantic
scope changes, and never invents a layout root. Fixed frames and same-breakpoint pixel resizes
reuse the facts. Replaced bindings retire; stale teardown leases cannot erase a newer registration
of the same element. Whole-window/node removal retires parts even when callers retain their wrappers.
Popup grouping stops at each actual Content portal, so logical nesting does not leak outer selectors.
Family rules remain separate from common membership/cache ownership and from skin declarations.

An outer data attribute declaration may explicitly suppress the same key on the actual native root.
`Attributes::default()` inherits lower-priority values, `with(key, "")` declares a present empty
attribute, and `without(key)` makes the effective attribute absent. Matching and value reads
share this resolution rule. Separator uses the effective orientation marker for its layout while
publishing semantic orientation from the component input. Normal preparation resolves the
marker before visiting the real root. The final input check catches later committed changes and
uses weak owner state so a retired wrapper cannot invalidate a subsequent frame.

Alert and Card opt their layout-owning structural parts into the SDK's post-prepare input
check. Each part records the facts used by its preparation. After dynamic children commit,
the shared index resolves the current facts and compares them to the recorded values.
An intervening refresh cannot conceal a difference from the facts a part consumed earlier.
A real change retries the same frame before layout and paint. Stable revisions reuse the cache.

AlertDialog uses Dialog's actual controller, timeline and host. Presentation forces its effective
modal/no-pointer-dismiss policy without rewriting application state; Action stays an ordinary
Button and Cancel uses Close. The distinct native role reaches accessibility. Independent parts,
real native/browser cases and remaining gates are tracked in [Alert Dialog](alert-dialog.md).

Native acceptance windows use the normal fitted UI paint policy. Comparing exact browser layout
boxes is not a reason to disable paint fitting: hit and semantic geometry remain exact. Windows
Core's declared grayscale mask policy is shared across stable, resize and capture renderers.
Presentation scopes allow continuous fractional motion and restore fitting at completion. The
actual reported text defect and failed-first regressions are recorded in [Text clarity](text-clarity.md).


### Direction context

DirectionProvider aliases an existing native composition root and only supplies Base behavior
context. Its owner-scoped readings follow logical ancestry across portals, with independent
leases for aliases and multiple consumers. A window-local cache resolves ancestry on topology or
membership changes; retained source subscriptions deliver ordinary direction updates directly.
Retired/cross-window owners cannot bind again, and a membership change aborts an older cached
publication batch before it can resurrect another retired consumer. RadioGroup/ToggleGroup use
this seam rather than independent default-false flags. CSS-like visual direction remains a
separate declaration: provider-only RTL cannot mirror a row. This fixes context ownership and
behavior/layout conflation at their sources. See [Direction](direction.md) for native/browser
evidence, reproduction, and the remaining fragment/composition gates.


### Anchored transient surfaces

Dialog and Popover share the new library's mount/focus/proposal/exit controller through an internal
PopupSurface seam. Centered Dialog/Sheet/AlertDialog and anchored Popover provide separate real
surfaces; no full-window pointer overlay or close-button template is added to Popover. Caller
parts and control identities survive geometry, direction, trigger, theme and animation updates.

PopoverTrigger observes its own current transformed world bounds after native scene projection.
PopoverContent measures the actual popup and translates from the current neutral portal origin,
never from its previously painted position. This avoids feedback drift. Its internal positioner
gates input and semantic exposure when its anchor is unavailable/hidden while retaining layout
measurement. Popup attributes remain caller-owned. The shared Close registration counts only
parts in the actual popup subtree and retires by lease, matching Base's conditional focus manager.

Intentional outside clicks use gfx_ui's real press/release capture, not an invented backdrop or
forwarded event. Focus-out therefore runs first on focusable external targets; a veto still permits
the subsequent outside-press proposal and original target activation. Dismiss scopes retire at
exit-start. Modal Popover blocks background pointers/scroll while keeping only its active trigger
pointer-accessible; this is independent of focus trapping and accessible isolation. See
[Popover](popover.md) for source evidence and unclosed parity gates.


Popover hover uses an owned deferred frame callback and a gated native pointer observer. Rest and
close deadlines never use dummy animation tracks or independent timers. Trigger/popup subscription
ownership, pointer transaction policy and pure safePolygon geometry live in separate internal
modules. Trigger removal notifies the hover controller before later stale-lease cleanup can skip
cancellation. Render-action configuration precedes hover-handler installation; weak event-group
markers avoid erased listeners and duplicate listeners during retained reconfiguration. Passive
hover does not acquire a focus scope or document lock; a real press can take over the same popup.
See [Popover](popover.md) for source constants, failed-first regressions and native/browser proof.


Breadcrumb parts keep navigation, list structure, links, current-page labels and decoration as
separate native roots. Link delegates to the new library's TextLink; Page binds one source to
visible text and its own accessible name because native Text is a paint primitive, not an
implicit DOM text node. Current-page state is independent of selection. Decorations exclude their
whole semantic subtree. The List reads the actual viewport for Vega's breakpoint; width changes
and style/palette updates retain authored parts. See [Breadcrumb](breadcrumb.md) for original
native/browser evidence, failed-first fixes and remaining inherited-color/RTL/render gates.


Native inherited color consumers use Core TextColorReading with an explicit scope. Animated
text paint reads ancestors only; SVG currentColor includes its owner's declaration. This shares
actual text-style precedence without self-feedback, per-frame tree scans or font shaping. The
owner/window retires source watches even if a consumer retains the reading. Consumers prepare
readings before layout, and SVG rejects a stale recording if the source changes afterward.
Breadcrumb links use the same retargetable motion engine as the existing controls; decorative
SVGs inherit native caller colors instead of binding a frozen theme token.


Tabs keeps value ownership, remembered keyboard position and panel lifetime separate. Its
uncontrolled fallback commits before automatic notifications; user proposals may be canceled.
Numeric roving position survives blur and removal, including disabled focusable tabs. Active panel
factories are lazy; a pending factory is weakly captured and logical Root retirement cancels work
and releases user captures before physical widget boxes necessarily drop. All parts validate both
window scope and owner lifetime before configuration. List input replacement retains the same
outputs for live descendants; a new Root retires the previous context. Tabs Root inherits body
text rather than resetting it to theme defaults. Source-derived padding belongs to List, not its
triggers. See [Tabs](tabs.md) for browser-derived regressions and remaining full-fidelity gates.


Bubble variants use direct native parentage while group alignment checks all matching ancestors;
ordinary wrappers must not accidentally inherit direct-child background paint. Stable tree facts
are indexed once per structural/source revision. Native reaction translation reads settled layout
height in an alias post-layout hook, rather than waiting for a platform layout event; all rendering
and semantic paths therefore use the same measured 75% transform. Content style is one shared
recipe for real bindings and independent official-browser regressions. See [Bubble](bubble.md).


Actual anchored surfaces share one retained AnchoredLayout for owner/window validation, source
binding lifetime, measurement, geometry and paint projection. Invalid or foreign-owner
configuration cannot retire a working surface's subscriptions. Logical direction selects inline
sides; inherited CSS flow separately controls physical alignment. Source integer client boxes
and fractional measured dimensions remain distinct. Translation alone uses the current monitor
scale through Core's read-only context accessors; dimensions are never rounded to fit a fixture.
TooltipContent keeps its own skin and measured decorative arrow, using the source Positioner
coordinate system even when Popup has authored borders. Authored child fragments inherit the
source row/gap rules. See [Tooltip](tooltip.md) for failed-first regressions and exact evidence;
its Root/Trigger/Provider use the shared native transaction and mount controller with independent
Tooltip policy, state and group participation. Tooltip does not acquire modal focus or scroll lock.

Root geometry inputs are stable across configure calls. Replacing their subscriptions updates
already mounted Tooltip and Popover content without recreating caller bodies; omitted viewport
sources return to the current native viewport. Validation precedes retirement of working inputs.

Typed window-local nonvisual scopes serve DirectionProvider and TooltipProvider independently.
Readings preserve logical ancestry and aliases; scope retirement releases exact sources. Tooltip
grace uses one owner-scoped timer, and native action-handler lifetime markers prevent duplicate
input installation when a caller reconfigures an authored trigger action. Source-default 150ms
Tooltip motion is separate from the provider's instant phase. Refer to the Tooltip document for
failed-first lifecycle regressions, source comparisons and remaining full-fidelity requirements.


Popover and HoverCard now select two real source recipes over one retained native anchored panel.
Their public content props retain different defaults, including HoverCard's 4px alignment offset,
256px width, generic popup role and Vega rounded-lg radius. Native body and geometry ownership
remain shared; skin selection does not create another layout or hit target.

Tooltip and HoverCard also share trigger world-bound observation and exact handler lifetimes.
Focus observers must not grant the authored root new focus capability. Core's explicit observation
interface preserves that rule, while Focused.related_target records immutable transfer provenance
and distinguishes modality-only notifications. HoverCard entry delay is independent of pointer
rest, and focus delay is bypassed only for an enabled-trigger transfer while already open. See
[Hover Card](hover-card.md) for independent source/native timing, placeholder, state and lifecycle
regressions. No old component implementation is involved.


Table owns one shared formatting family across committed row/cell ancestry. Natural native content
widths and viewport size drive column constraints; hover colors do not invalidate those inputs.
Collapsed-border allocation is separate from row rule paint, and bottom captions reserve ordered
measured boxes outside the row grid. Static document roles stay distinct from interactive Grid
policies. See [Table](table.md) for actual source/native evidence and remaining fidelity gates.

Native HTML Select owns identity-based option selectedness independently of Base UI Select. Equal
wire values never merge two native options; repeated form entries preserve actual tree order.
Required validity and successful-entry eligibility are separate: a selected disabled option still
satisfies the required constraint while contributing no form entry. A disabled required empty
control keeps valueMissing=true but its owning form skips validation through willValidate=false.
Input/change notify after commit, without internal collection borrows. Errors cannot roll back an
uncontrolled selection or bypass controlled restoration. Selection publications copy flags and
perform indexed weak-node lookups; stable frames reuse collection and intrinsic measurement.
Initial defaults wait for native pending child transactions, including optgroup descendants.
A real composite owns the retained list render subtree; painting its Rect leaf alone silently
omitted option content during inline/portal routing. See native-select.md for root causes and gates.

Native Select option reconfiguration keeps its lease and selection identity within the same owner,
updates native properties directly, and retires superseded input subscriptions and activation
revisions. Constructor selected properties, live equality, unchanged default attributes and final
selectedness after automatic fallback have distinct browser-backed dirty-flag semantics. A cached
collection must not restore stale selected/default flags over a reconfiguration.

Native Select input never trusts layout-aged option availability. A source-invalidated boolean
cache refreshes before navigation, commits, native property edits and form projection, preserving
committed parent-group identity for inherited disabled state. Text lookup and visible navigation
have distinct native hidden-option rules. Selection/layout/label caches remain separate; no input
refresh constructs options or shapes their labels.

Native Select inline listbox row formatting uses Core Text's default-font normal line height and a
separate font-relative minimum of 1.2em. Group-label padding belongs to its anonymous box, not font leading.
Resolving inherited declarations in part preparation makes these constraints current before
ordinary child layout, without probing or reshaping labels. The control's own pixel line height
continues to format the collapsed value and does not leak into native option rows.

The native optgroup anonymous label box is independent of its glyph Text. Empty and HTML-space-only
labels retain box minimum/padding while contributing no text line. Native option text follows the
same empty-line rule; group display and intrinsic labels normalize HTML ASCII whitespace. This
avoids sizing the native anonymous box as an editable empty Text line.


Native Select's retained list viewport includes control padding inside the border. Its content
transform owns scrolling without changing authored insets, label sources or font measurement.
Committed row identity/unscrolled geometry refreshes only on actual layout dirtiness. Latest-ID
reveals wait for viewport sizing and remain independent of selectedness. Hidden selected options
have empty scroll bounds; retired/reparented options have no target. Native page keys count group
and option list positions; boundary arrows continue default scrolling without selection events.
Wheel, deterministic scroll and the public clamped setter share one state; invalid values and
retired ownership cannot mutate it. Font, box model, input and reference-timing regressions are
separate gates in native-select.md.

Native Select single popup owns separate active-candidate and keyboard-provisional identities.
They must never overwrite actual option selectedness while open. Owner caption/active-descendant
presentation can preview a value that its form projection has not committed. Dismissal applies the
last keyboard provisional value; Enter/Tab/pointer acceptance applies the candidate. Clearing the
popup precedes noncancelable input/change and controlled restoration, including error paths. Root
blur and dismiss scopes share that transaction; Tab capture is enabled only while open. Switching to multiple mode and
retiring the owner discard presentation. Disabling an open owner applies its cached preview at the
fallible prepare/blur barrier; State watchers do not swallow host notification errors.

Candidate paint updates only the previous/new retained option flags, independently of semantic
selectedness. Pointer hover neither clones labels nor invalidates collection/layout. Retiring an
option immediately withdraws its actual membership and paint. The independent serialized popup
list index and caption snapshot survive: closing resolves that index against the current live
list, including group headings, and never reuses a retired widget. Fresh user input still rejects
current disabled/hidden options; cached native popup acceptance is a distinct authorization route. Popup 4px block
padding / 24px minimum targets and 1px border are separate from inline listbox font-relative row
minima and control padding; mode changes retain the same option/text nodes. Native/browser traces,
retained glyph/layout regressions and exact popup active-descendant checks are documented in
native-select.md. Popup work-area placement, native accessibility actions, complete paint,
motion and physical DPI remain acceptance gates; Native Select stays in_progress.

Native Select owner and native popup typeahead buffers have independent lifetimes. Opening and
closing a popup reset only its own session; blur resets the owner prefix. Active owner-space
input continues that prefix rather than opening a popup, and an expired prefix restores ordinary
Space opening. The actual window trace and a non-sleeping expired-clock regression cover this
boundary. Shifted text, Shift+Space and Shift+F4 must not be dropped by a blanket modifier guard.


Native Select's logical accessibility tree is independent of row paint. Single select owns a
persistent MenuListPopup including hidden options; multiple select owns the visible inline
options/groups directly. Core weak real-widget semantic references preserve identity without
retaining retired widgets or creating layout/paint nodes. Per-parent collection order is indexed
only during committed collection reconciliation; semantic reads filter live option/group leases
and current inline hidden flags. Closing withdraws physical geometry/actions, not logical names
or selectedness; ordinary hidden branches retain their exclusion contract. The actual browser
structure/mode/removal oracle and real-window popup protocol cover independent axes. Native
focus/selection actions require the separate actual-system oracle below; structural ownership alone
does not verify those behaviors or the full provider property mapping.


Native Select system accessibility selection uses an explicit access-key commit source, not pointer
acceptance. Single selection preserves popup/provisional state and notifies input/change while open;
multiple selection toggles only its target and compares the native last-user-selection baseline.
Availability remains live before layout, and controlled restoration/error handling share the existing transaction. Accessible expansion
commits owner focus before a queued activation opens the popup; disabled/multiple semantics cannot
advertise a no-op expansion. System presentation visibility is separate from owned logical metadata.
Actual Windows UIA and mixed native-key traces cover the selector route; browser Invoke aliases and
broader focus/dynamic composition remain recorded platform-conformance work, not component verification.


Native Select exposes its active option on the real keyboard/input owner, not only on the separate
popup. Single mode reads the provisional popup candidate; focused multiple mode reads its cursor
or initial selected option through one weak computed semantic target. This is an O(1) semantic
read and does not reshape labels, remount options or invalidate layout. System selection first
establishes the real input owner through Core's native activation-focus policy. Focus callbacks complete before the original option action; active-descendant projection
then supplies system focus without a parallel input channel. Explicit option Focus remains an
accepted no-op, retaining the owner and popup preview, as actual Chrome demonstrates.

Multiple listboxes retain selectedness by live list-item position for native notification history.
Pointer/handled keyboard selection initializes it; focus alone does not. Blur, mode changes and
option/group insertion/removal invalidate it. Valid history is updated before input/change, even
when host callbacks or controlled restoration later change actual values. Empty/invalid history
produces change only; a programmatic setter restoring the last-notified baseline produces neither
event. The mixed native-key/UIA, setter, blur and removal browser oracle verifies this root policy.


## Live structural event queries

Part families share window-local weak membership, revision-keyed preparation and node-retirement
cleanup. An event-time query uses the current validated BuildContext hierarchy in authored
depth-first order. It must not consult cached layout facts or retain a previously configured
control as its permanent target. Query readers validate the originating window and become inert
when their owning part retires. Traversal uses one reusable stack, without a child-vector
allocation for every visited node. Input Group addon focusing is the first consumer.

Support consumed by a bare native control must not import a larger public composition module.
Input Group selector support lives independently so Input and Textarea can each still be copied
by the source installer without copying the other wrapper or the entire Input Group composition.


Source render-null presence is independent of caller paint visibility. Structural readers validate
the current window and walk current logical ancestry, so a retained absent subtree cannot supply
attributes or family membership through caller aliases. A separate presence epoch invalidates all
families, while ordinary attribute changes invalidate only declared selector consumers. Absent
entries reset their computed facts. No full-tree frame callback or parent-path cache is involved.
ScrollBar shares one mounting fact between this metadata contract, physical paint and actual shared
axis refs; author visibility cannot paint a source-null part. See scroll-area.md and data-attributes.md
for failed-first root-cause regressions and the remaining full-fidelity gates.


Scroll Area keeps CSS scroll coordinates separate from nonvisual direction consumers. Viewport
and each exported bar own independent logical DirectionProvider readings. CSS placement/translation
and native default input use the viewport coordinate system; source overflow flags and thumb
clamping use the viewport provider; track clicks/wheels use the bar provider; captured root dragging
adds physical delta to signed scrollLeft. Only the viewport applies final CSS bounds. CSS direction
input commits at the fallible preparation barrier, preserving vertical position while clamping the
previous signed horizontal coordinate. See scroll-area-direction.md for source-backed regressions,
actual window evidence and remaining full-component gates.


Attachment now supplies nine independent native parts with reactive source recipes and cached
ancestry/data selectors. Its transparent Trigger and Actions use native sibling paint layers,
so a covering open button cannot intercept a higher action while Tab/layout order stays intact.
Group scrolling changes only the retained child view transform. Actual Source geometry and
native pointer/keyboard acceptance are independent from remaining dashed/shimmer/mask/snap gates;
see [Attachment](attachment.md). The component remains in progress.

## Current Label control order

Label and FieldLabel register authorized control identities independently of mount-event timing.
The live implicit target is projected only after dynamic candidate commit/rollback, using authored
descendant order. Disabled and CSS-hidden controls remain candidates; source-null subtrees and
controls reparented outside the label do not. Explicit association remains independent. Cache
projection by tree structure, registration and source-presence revisions and reuse retained
buffers; stable frames must not walk the subtree. Do not turn focus/metadata changes into another
layout pass. Label retirement retires its window-scoped link. See label.md for source/native
evidence, root cause and remaining broader association gates.


## Composed native label ownership

LabelLink owns a shared model, while the window registry stores weak contributions and one
focus/blur observer pair per control. Native observer APIs must not grant focusability. Repeated
connections reuse live handler scopes, and a control reconfiguration may reinstall retired groups.
Label removal removes only that label's contribution. Empty control entries remain until actual
control retirement so reconnecting does not accumulate callbacks. Window teardown cannot retain
labels through control callbacks. Publish ordered relationships independently of authored names.

Input/textarea accessible_name is an optional explicit declaration, not a configuration validity
requirement. Empty/whitespace clears a retired declaration and leaves native label relationships
available. A control configured before any viewport defers only its initial responsive seed until
the first real size is available in preparation, before child text measurement. Do not compensate
for the missing seed with font offsets or a default guessed viewport. See label.md for root causes,
source/native evidence, focused regressions and remaining platform/name gates.

Card's native text declarations preserve an authored ancestor alignment before using logical Start.
The actual Text leaf resolves its inherited alignment direction; nested RTL/LTR scopes therefore
keep logical edges rather than inheriting a frozen physical left/right fallback. Full-style and
currentColor projections share the SDK's native cached ancestry
protocol; Card does not reimplement a cascade or traverse caller-owned Text children. See card.md
for live-update/override regressions and the retained actual-window/browser alignment comparison.

Checkbox and Switch share the same optional explicit-name rule as Input/Textarea. Their native
checkable installation clears a retired empty declaration while preserving Label relations.
Naming is separate from configuration validity; foreign-owner validation still precedes mutation.
The composed Card form example verifies retained native controls across live palette/size changes.
