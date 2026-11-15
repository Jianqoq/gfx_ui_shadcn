# Native RGBA editor extension

This is a native Appearance editing extension, not an additional pinned shadcn component. It composes
the new library's ColorArea, Slider and Input. It has no dependency on the retired component crate,
browser runtime, custom animation clock, recent-color storage, or built-in Popup.

## Host contract

`ColorPickerState::new(Color { r, g, b, a })` owns four exact u8 channels. `value` is the committed
color. Preview, alpha-zero hidden RGB, incomplete HEX, and achromatic hue are separate drafts.
HEX input accepts `#RRGGBB` with opaque alpha (`FF`) or `#RRGGBBAA` with explicit alpha.
Both accept lowercase digits. Canonical output includes uppercase alpha as `#RRGGBBAA`.
No normalized-float alpha roundtrip is used for storage.

A host popup shares its existing `PopoverState::open` as `ColorPickerState.active`; inline editors
default to active. The host supplies Apply/Cancel actions. Apply calls `picker.context().commit()`.
Only an accepted, valid, changed proposal publishes committed state. The optional on_commit handler
may cancel, return an error, normalize its RGBA payload, or publish that exact proposal itself.
A newer edit, Cancel, replacement configuration, or external source publication supersedes stale Apply.

`on_preview` changes drawing only, never persistence. It also restores drawing when canceling,
closing, replacing a role, or removing the editor. Its callback is infallible so teardown can restore.
Source value publications (including identical bytes), active-state changes, and explicit Cancel
rebuild **all** drafts and clear native HEX IME/Undo history. Changing only disabled retains drafts.
Native editor, thumb, and component identities survive changes; gesture cancellation does not
reconfigure their style or dimensions.

Use `context.observe(callback)` for host Apply enablement: `active && !disabled && valid && dirty`.
It immediately delivers a read-only snapshot and includes invalid HEX and latent hue changes which
do not change preview RGBA. Keep the returned subscription; dropping it cancels pending copied
deliveries. It holds only a weak model reference and never keeps a removed editor alive.

## Composing a host popup

The runnable example is [examples/color_picker.rs](../examples/color_picker.rs).
It shares one Popover open state, renders the picker as its body, enables Apply from observe,
commits before closing, and restores preview for Cancel or outside dismissal. There is no second
popup inside ColorPicker.

Publish a new source only when the role/value changes. Use value.set_if_changed for ordinary
mirroring; use value.set explicitly for a new editing session, including a role or theme switch
whose RGBA bytes happen to be identical. An unconditional per-frame set intentionally requests
a new session and would repeatedly clear native Undo/IME.

This extension is consumed through the Git crate. The pinned source-install registry stays the
64 official entries; adding an extension does not rename or inflate that inventory.

## Native parts and styling

ColorPicker exposes root, area, hue, alpha, footer, swatch and hex. Root is an ordinary StyleExt
layout, and the public HEX Input retains the normal Input parts and inherited typography contract.
The 256 px default width / 160 px SV height are defaults, not hard-coded host layout constraints.
Override them after configure. The host's 338 px width / 286 x 180 plane are host choices.

The SV area has one visual marker and two independent accessible native range targets. Horizontal
arrows change saturation, vertical arrows brightness; Shift uses a larger step. Home/End and
PageUp/PageDown operate on the focused axis. Hue and alpha use the existing Slider's native keyboard,
pointer capture, accessibility values and focus. Alpha stays in the exact integer 0–255 domain.
Color axes deliberately provide LTR behavior inside host RTL layouts so their gradient and pointer
coordinates agree. This does not change the host's text layout direction.

Checkerboard scenes are retained, rebuilt for extent/DPI/theme changes. Palette/semantic setters
are published only when derived attributes change, because equal plain SDK setter calls request
another frame. Idle and resize tests drive queued native commits to quiescence; alpha-only edits
do not rebuild the SV gradient or RGB-dependent alpha gradient.

## Root cause and verification

The extension replaces the final Appearance-only legacy capability with independent native
composition. Regression coverage includes all 16,777,216 RGB tuples and all 256 alpha bytes, strict
HEX parsing, latent HSV resets, incomplete HEX, canceled/error/reentrant Apply, owner teardown,
observer cancellation, transformed pointer geometry, custom marker dimensions, collapsed extents,
native range counts, retained child identity and authored dimensions.

The original HEX parser required four byte pairs, so standard six-digit RGB was marked invalid.
It now defaults the missing alpha byte to `FF` at parse time. The preview and Apply use that
same parsed value, while eight-digit input still preserves the exact alpha byte.

Slider exposes cancel_interaction to retire capture and suppress release commit without changing
its accepted value. Reconfiguring the entire Slider to cancel a gesture would overwrite unrelated
custom dimensions and theme bindings; this fixes that lifecycle coupling at its public interface.
A further real-window regression publishes a new source from inside the next preview callback
while a 16-move native drag is still executing atomically. Waiting for next-frame prepare allowed
the remaining old moves to overwrite that new preview. Source-reset subscriptions now cancel
channel capture synchronously; the SV pointer checks its captured reset version on every event.
This is a root-cause fix, with native regressions for hue, alpha and the SV area.
A focused regression also reads the native controls' backing sources immediately after publication,
before layout, and originally observed the old incomplete HEX string. The same subscription now
updates hue, alpha and HEX sources synchronously, including a forced same-byte native HEX reset;
ordinary preview mirroring remains conditional and does not reset editing history.

## Verified integration checkpoint

Renderer `bd68c421982c2ac558d03c039c7492e176870f4c` and Tileink
`1fb6f7602bc99d5a19dfec421b19e56c532a059b` preserve the App-accepted popup-shadow and password
fixes. This component branch starts from published shadcn `4a2b87f0`.

The workspace passes 1,209 Release tests in 108 suites (five existing opt-in ignores), including
the source-install consumer. Formatting and strict all-target workspace Release Clippy pass.
Four Python evidence tests verify the encoded-sRGB gate and source-identity rules.

Four fresh Nova/Vega light/dark native windows cover 80 interaction phases: SV/hue/alpha drags,
keyboard and accessibility values, invalid and valid HEX, source changes from inside all three
atomic drags, focused source replacement, same-byte IME/Undo reset, Apply, Cancel, outside close,
and disability. All 16 physical SV pixel samples have zero RGB-byte error. The retained input
identity and native fields' immediate source synchronization are also covered by regression tests.

[Native evidence](screenshots/color-picker-native.json) records executable identity, eight actual
window screenshots, the exact captured source bytes and Git eol=lf source identities separately.
This distinction keeps CRLF checkouts reproducible without changing unrelated files or altering
old capture reports. This is a verified native extension for App integration; it neither claims
an official shadcn Color Picker reference nor increases the five fully verified registry entries.

![Native Nova light](screenshots/native-color-picker-nova-light.png)
![Native Vega dark](screenshots/native-color-picker-vega-dark.png)


## Controlled text submission

Input and Textarea copy the submitted text before invoking the application callback. A controlled
consumer can synchronously normalize or replace its source, including a color HEX field, without
reborrowing the source held by submit. The source/buffer keep the newer publication on success or
error; retired inputs still cannot submit. This is a root-cause lifetime fix, not deferred UI work.
