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

Attachment stays `in_progress`. The source's idle dashed outline, uploading/processing title
shimmer, group scroll snapping and fading mask still need native implementation and acceptance.
Arbitrary render replacements/HTML element selectors, arbitrary inherited font-size overrides,
ready-image object-cover/decode/error semantics and caller-supplied SVG sizing remain further
composition gates. These are required before full component verification. The blue media in
the acceptance scene is a paint/opacity fixture, not proof of an image-loading implementation.
RTL/keyboard scrolling, color-transition timing, non-reduced motion, assistive technology and physical DPI also remain
explicit gates. Passing the baseline layout/activation matrix does not satisfy them.

### Validated baseline checkpoint

The actual-window matrix in [attachment-comparison.json](attachment-comparison.json) passed:
4 native windows, 32 live states and 2,816 committed boxes, with a maximum geometry difference
of 0px. Physical action/open clicks, Space activation and disabled-click suppression match the
Source event sequence. All four Source/native final frames are archived with SHA-256 hashes.
The report retains the exact executable fingerprint and native-source hashes.

The release workspace passed 865 tests (3 existing ignores, 82 suites), including the independent
source-install consumer; focused regressions, formatting and strict all-target Clippy passed.
The native peer-layer foundation is renderer `69c3c2abe3897a561700a4432e7188a6a19b4998`
(1,453 Core/macro release tests, 1 existing ignore; strict Clippy and formatting passed).
This is baseline evidence; the remaining gates above still prevent full component verification.
