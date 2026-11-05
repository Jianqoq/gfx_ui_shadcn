# Attachment — native port in progress

The pinned official `upstream/base/attachment.tsx` exports nine parts. The native module now
provides each of them independently: Attachment, Group, Media, Content, Title, Description,
Actions, Action and Trigger. It is presentation and native interaction, with caller-owned file,
upload, persistence and navigation logic. No browser runtime or legacy component code is used.

## Native contracts

- Root state, size and orientation can be live inputs. Reconfiguration cancels retired inputs;
  part identities and caller children remain mounted. Source data attributes are independent
  of the prop-selected root recipe. Descendant CSS groups match every qualifying ancestor.
- Real browser cascade decides style precedence. Media padding overrides content padding when
  both are present. Small/extra-small media width overrides vertical full width; extra-small
  SVG size likewise overrides the vertical icon size. No Taffy compensation is added.
- Content uses a relative tight line height from the root's recipe font, and title/description
  retain native text, ellipsis, medium title weight and muted/error foreground. The initial
  structural facts keep valid text metrics even before the first ancestry preparation.
- Action forwards the shared native Button with ghost/icon-xs defaults. Trigger is an unstyled
  native Enter/Space/pointer button with disabled fieldset ancestry, and paints at layer 10.
  Actions paint and hit at layer 20. This fixes the observed transparent-trigger interception
  at its native presentation root, without reordering layout, focus or semantics.
- The effective root `data-state=idle` uses a native dashed Rect border; all other states
  restore the solid border. Live state, author data overrides and reconfiguration preserve
  layout, semantic identity and caller children. This closes the missing decoration at the
  shared renderer seam; no component-specific line drawing or size compensation is used.
- Focus-within uses a 1px outside ring. Root descendant pointer ancestry drives the source's
  conditional muted hover background. Neither changes layout.
- Group moves retained content through a native view transform. Horizontal wheel/semantic
  scrolling and explicit offsets are bounded by actual committed overflow; resizing clamps
  the position without remounting items. Non-finite explicit offsets are rejected atomically.

## Evidence

`reference/capture-attachment.mjs` executes the actual pinned source in Chrome. The source
fixture covers Nova/Vega and light/dark, all three sizes, horizontal/vertical composition,
icon/image variants, content/media omissions, actions, disabled controls, live file states,
resizing and an overflowing group. Source input hashes live in
`tests/fixtures/attachment-browser.json`.

`tests/attachment.rs` compares actual native geometry to that independently captured source.
`src/attachment/tests.rs` covers static action hit priority, live recipe/data distinction,
retired inputs, native activation and real retained scrolling edges. The source installer
consumer also constructs and configures all nine exports outside this crate.

`examples/attachment.rs` is the actual-window acceptance scene; its controller records physical
clicks and keyboard activation, geometry, source hashes and screenshots. The comparator is
`tools/compare_attachment.py`. Source captures request reduced motion and wait for the final
hover transition before screenshots. The native/source reports never claim full parity.

## Remaining acceptance gates

Attachment stays `in_progress`. Uploading/processing title shimmer, group scroll snapping
and fading mask still need native implementation and acceptance.
Arbitrary render replacements/HTML element selectors, arbitrary inherited font-size overrides,
ready-image object-cover/decode/error semantics and caller-supplied SVG sizing remain further
composition gates. These are required before full component verification. The blue media in
the acceptance scene is a paint/opacity fixture, not proof of an image-loading implementation.
RTL/keyboard scrolling, color-transition timing, non-reduced motion, assistive technology and physical DPI also remain
explicit gates. Passing the baseline layout/activation matrix does not satisfy them.

### Validated layout, interaction and idle-border checkpoint

The actual-window matrix in [attachment-comparison.json](attachment-comparison.json) retains
4 native windows, 32 live states and 2,816 committed boxes. The maximum geometry difference is
0px. Physical action/open clicks, Space activation and disabled-click suppression match the
Source event sequence. Four extra actual idle frames compare 40 non-scrolling root outlines
in Nova/Vega light/dark: contrast and dash-gap checks reject a fallback solid border. Group-item
fade masks remain a separate open gate. All 16 Source/native final/idle frames are archived with
SHA-256 hashes, the exact executable fingerprint and current native-source hashes.

The dashed-border foundation is renderer `756415e76f5ce8dae1ddbe3d314ea17ac134b997`.
Its complete release suite passed 1,465 tests (1 existing ignore), formatting and strict
all-target Clippy. Its separate real-window matrix covers 32 actual CSS/native boxes, 111 edge
profiles and zero-width-side leakage. The primitive's default solid SDF path remains unchanged.
The component's state/data/rebinding regressions first failed with a solid Idle border, then
passed after the effective-root selector was bound to the paint-only primitive. This evidence
closes the idle-border gate; the remaining gates above still prevent full component verification.

The component checkpoint passed 867 release tests (3 existing ignores, 82 suites), including
external source installation, plus formatting and strict all-target Clippy. Two inventory
regressions prevent implemented modules or the published parity table from silently losing
their manifest references. The full 64-component completion gate remains intentionally open.
