# Input OTP

The pinned Base wrapper delegates editing to input-otp 1.4.2 at
81ccdb48c010d800b24942aa231909f0c971b1ca. The browser oracle uses that exact npm
version and the pinned shadcn install transform. [Input OTP source](https://github.com/guilhermerodz/input-otp/blob/81ccdb48c010d800b24942aa231909f0c971b1ca/packages/input-otp/src/input.tsx)

## Composition

Configure InputOTP with an accessible name, a maximum length and a retained
InputOTPState. Add InputOTPGroup and InputOTPSeparator to its content host. Add
InputOTPSlot to each group's native children using the OTP's context and the
authored slot index. Bind the InputOTP once to Form with the desired field name.
The optional whole-value pattern predicate restricts user edits. The default
accepts arbitrary text. A live paste transformer can normalize incoming clipboard
text before its combined value is truncated. The on_complete callback also
observes application value updates from a shorter value to the requested length.

## Invariants

- A single editor owns focus, selection, native edit commands and form submission.
  Group and slot decoration projects that editor's state. Focused selection uses
  the source's UTF-16 positions. Native edit boundaries preserve complete Rust
  Unicode scalars.
- The root cause of pointer divergence was the transparent text run's font
  advance. A generic native monospace face differs from the browser's Consolas
  after subtracting half an em from each advance. Use the already available
  system Consolas for this run on Windows. Fall back to the native monospace family
  elsewhere or when that face is unavailable. Visible text continues to use Inter.
- Normal clipboard insertion truncates the inserted portion to leave unselected
  suffix text intact. Formatted paste truncates the combined value, validates it
  before applying the plan and explicitly sets the source-style selection. Planning
  before mutation prevents application callbacks from overwriting a newer value.
  An accepted identical formatted paste still dispatches the edit callback and
  leaves undo and completion unchanged.
- Shape corners follow actual sibling position, including reordered slot indices.
  Slot invalid state styles its group separately from the input's own invalid state.
  The pinned install transform does not expand the source containerClassName recipe.
  Default native group spacing therefore follows the generated installed component.
- Slot transition timing uses the shared Motion binding. The fake caret uses one
  visibility-gated one-second Motion timeline with the source's ease-out opacity
  segments. The transparent editor does not also animate a visible caret.

A Label names and focuses the retained editor. The normal input transaction
updates its slots after the next digit. A wrapping Label shares its flex row
with the OTP, preserving the editor's intrinsic width and the caption gap.
[Specialized native controls](label.md#specialized-native-controls)

## Verification

Install the isolated reference dependency with
npm ci --prefix reference/input-otp-deps --legacy-peer-deps. Run the browser
oracle with node reference/capture-input-otp.mjs. Build the
input_otp example in release mode with dx12 and run it with SHADCN_CAPTURE=1
for SHADCN_STYLE=nova and vega and SHADCN_MODE=light and dark. Run
python tools/compare_input_otp.py to compare interactions and screenshot geometry.
Use --freeze to retain measured evidence and the paired partial-value captures.

The four tested combinations compare 96 interactive states and 24 screenshot
geometry states. Actions include typing, keyboard selection, pointer selection
and dragging, ordinary and formatted paste, application value updates and form
submission. The tracked evidence records color-raster differences separately
from measured geometry. [Native and browser evidence](input-otp-native.json)

The inventory remains in_progress. The default Windows interaction is verified for
the captured input. Other platform font metrics, IME and bidirectional edge cases,
non-default hidden text alignment, and browser-specific behavior such as SMS
autofill, password-manager overlays and script-disabled fallback remain outside
this verified surface. The reference can represent lone UTF-16 surrogates and
formatted values containing line breaks. The native editor keeps valid UTF-8 and a
single-line buffer. Native semantics expose the name and value, with placeholder
metadata still pending.
