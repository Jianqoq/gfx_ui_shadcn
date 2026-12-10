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
- The projected editor applies its initial selection only when focus enters. A
  keyboard modality update for the already focused editor once reapplied that
  selection and reversed the active range before Enter submitted the form.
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

## Native editing hint

The shared editor publishes its authored placeholder separately from the accessible name and
editable value. The browser wrapper supplies the hint through aria-placeholder. Windows UI
Automation exposes it through HelpText while the field is empty.
Entering text clears the help text and clearing the value restores it. The same editor keeps
its accessible name and Value Pattern throughout. [Windows UI Automation edit controls](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-supporteditcontroltype)

## Windows desktop acceptance

Install the isolated reference dependency with
npm ci --prefix reference/input-otp-deps --legacy-peer-deps. Run the browser
oracle with node reference/capture-input-otp.mjs. Build the
input_otp example in release mode with dx12,native-window-tests and run it with SHADCN_CAPTURE=1
for SHADCN_STYLE=nova and vega and SHADCN_MODE=light and dark. Run
python tools/compare_input_otp.py to compare interactions and screenshot geometry.
Use --freeze with --executable pointing to the release example to retain measured evidence
and the paired partial-value captures.

Paste evidence triggers the real editor command with synthetic text in a process-local clipboard.
Run tools/capture_input_otp_placeholder.ps1 with the same executable to check Windows HelpText,
the accessible name and the Value Pattern for an empty, populated and cleared field.

The four Windows desktop profiles match 96 interactive states and 240 geometry boxes in 24
painted states. Actions include typing, keyboard selection, pointer selection and dragging,
ordinary and formatted paste, application value updates and form submission. Twelve additional
Windows UI Automation records cover transitions between empty and entered values. The evidence
includes each paired screenshot and the exact fixture and source hashes.
[Native and browser evidence](input-otp-native.json)

### IME composition

The hidden editor originally inserted IME preedit directly into the projected buffer. That
could expose disallowed characters or an overlength value through slots, accessibility and
form data before commit validation ran. Preedit now builds a candidate against the original
selection and uses the same pattern and UTF-16 length rules as an IME commit. An invalid
update keeps the last accepted projection. Cancel restores the buffer and selection from
before composition. An application value update during validation takes precedence.

Browser composition updates can publish `onChange` and `onComplete` before conversion is
confirmed. Native callbacks publish on commit. A committed composition creates one Undo
step back to the original value. These callback and history semantics are checked separately
from the browser's visible slot, selection and form-value states.

Run `node reference/capture-input-otp-ime.mjs`, then run the release `input_otp` example with
`SHADCN_OTP_IME=1` for the Nova/Vega light and dark profiles. The fixture captures invalid
Japanese candidates in a digit-only field, partial and cancelled composition, accepted commits
and a candidate that exceeds six digits. [Browser IME fixture](../tests/fixtures/input-otp-ime-browser.json)

## Remaining differences

The browser can represent lone UTF-16 surrogates and formatted values containing line breaks.
Native text retains valid UTF-8 and a single-line buffer. Desktop font and raster differences,
additional IME and bidirectional edge cases, non-default hidden text alignment and other
platforms remain outside the measured scope. SMS autofill, password-manager overlays and
script-disabled fallbacks belong to the browser integration.
