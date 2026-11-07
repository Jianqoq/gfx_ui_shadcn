# Native password Input

Input remains **in progress** in the full registry audit. This checkpoint adds password
presentation and repairs the shared editor; it does not claim every HTML input type or
default browser font/raster parity.

```rust
let password = InputState::password("");
input.configure(ctx, theme, &password, InputProps {
    accessible_name: "API secret",
    placeholder: "Enter secret",
}, InputEvents::new(|change| {
    // change.value is the real accepted value, never the mask.
    Ok(())
}))?;
```

The state exposes live `obscured: StateCell<bool>`. `new` remains an ordinary text input.
Changing concealment retains the native root, editable buffer, selection and undo history.
A full struct literal now needs that state or `..Default::default()`. The same native
TextField seam can obscure a multiline editor; that is a native extension, not an HTML
password-textarea claim.

## One source, distinct presentation and accessibility

The shared core Text source remains the real string. Only obscured text prepares a derived
mask buffer; it never lays out original glyphs behind an overlay. Intrinsic measurement,
paint, caret, selection rectangles, pointer hits and horizontal scrolling use the same mask.
Display bullets represent complete grapheme clusters, including combining/emoji sequences.
The browser accessibility value separately uses one bullet per UTF-16 unit. These counts
intentionally differ. Core and component tests cover both rules and live transitions.

The semantic owner binds `semantic_protected` to the same state and publishes the platform
PasswordInput role. Protected automation/accessibility values are masked, including IME
preedit. Successful form data and application change callbacks retain the real value.
The caller deliberately owns that real application value; this is no encrypted storage.

Copy/Cut are unavailable while concealed. Empty selections also disable both commands.
The core selection extraction policy supplies a second guard, including explicit document
selection groups. No Windows clipboard-history or reveal UI policy is added: the App confirmed
those are not current migration requirements. All clipboard checks in the native acceptance
sequence are unavailable actions; the capture never reads/replaces the user's clipboard.

## Shared editor root causes

The earlier editor left initial and replaced values without a logical caret. The independent
official Input/Textarea assignment matrix now establishes the shared rule: Input initially
collapses to the end, while Textarea initially starts at zero. Subsequent changed assignments
collapse either editor to the new end; identical assignments preserve selection, including
readonly and disabled controls. Accessible replacement uses the same changed-value rule.
The native password capture explicitly repeats the source's enabled-control start-selection
setup instead of depending on an accidental zero caret. These are root-cause editor rules,
not disabled/password-specific corrections.

The earlier editor recorded each keystroke as a separate undo entry. Independent official
Input sequences now establish adjacent typing/delete groups, direction changes, selection
replacement and navigation breaks. Paste, SetValue and IME commits remain isolated edits.
History stores actual before/after selections, preserves cancelled history actions and stays
bounded to 100 groups. Its implementation is local to `text_field/history.rs`.

An identical external value write now ends the prior editing session and clears history,
including an already-empty reset. Previously Undo could recover a secret after that reset.
Reset also retires unfinished preedit. Changing only concealment does not reset history.
Undo/Redo and selection availability publish live state; history availability is one atomic
pair outside model borrows so a command observer may invoke another edit safely.

A native Home-key/click matrix found a second root cause: a keyboard-only caret movement
left the previous pointer click sequence alive, so the next independent click selected the
whole password as a double click. Native editing keys and commands now retire that sequence.
This is shared routing behavior, not a password-specific coordinate correction.

## Release validation

The password checkpoint passed `cargo test --release --workspace --features dx12`:
1,186 tests passed with five existing ignores. The copied-source consumer also builds with the
pinned SDK. Workspace formatting and strict all-target Release Clippy pass; the Python evidence
tools have 23 passing guard tests.

## Native acceptance result

The frozen checkpoint contains 48 new native windows, 412 official-source states and 120
native reset/preedit extension states. Source/form values, protection, accessible values,
editing events, identity and boxes match; the maximum geometry delta is zero. All 229 pointer
samples and all 48 visible-mask counts match the separately authored optical-none condition.
Default optical-auto retains four unmatched pointer samples and four long-value clipping
differences. The source/executable-bound report is
[password-native.json](screenshots/password-native.json); it explicitly declines full component parity.

The preedit extension exercises the SDK's real IME event route, not an operating-system
candidate-window or late-platform-event compatibility claim.

## Independent evidence and limits

`reference/password.tsx` mounts the unmodified official generated Input.
The capture pins Input, Base Field, generated style/font inputs, official CSS and the exact
Inter file. The source matrix covers Nova/Vega, light/dark, ASCII, surrogate-pair emoji,
combining marks, ZWJ families, flags, Hebrew/Arabic, long values, empty, readonly, disabled and
newline sanitization. It records actual keyboard/pointer selection, values, events, FormData
and Chrome accessibility without a native implementation in that page.

The native example uses public component interfaces and a test-only application readout of
known fixture values outside Input. The real Input subtree does not expose its raw password.
Its separate extension sequence checks protected IME preview, same-value Form reset and
Undo after reset in the actual native window.

The default source keeps optical:auto unchanged. A separately labelled host-authored
optical:none condition isolates the already documented
[official Cosmic Text optical-size boundary](cosmic-text-optical-sizing.md). Native rendering
is identical for both comparisons. Default optical-auto near-boundary pointer differences are
reported as **unmatched**, never relabelled as complete default parity. Different advances
also change the number of visible bullets before the long-password viewport clips; the report
retains both ink-column lists and the explicit count-mismatch flag. This is not a different logical
password length. Optical-none checks both pointer positions and visible mask counts strictly; it does not close the upstream default optical-sizing requirement. No Taffy/Cosmic
fork, font substitution or coordinate compensation is used.

Reproduce with the published renderer revision in Cargo.toml:

```text
node reference/capture-password.mjs
node reference/capture-password.mjs --optical-none
node reference/capture-input-history.mjs
node reference/capture-text-value.mjs
cargo test --release --features dx12
cargo build --release --features dx12 --example password
python tools/run_password.py
python tools/compare_password.py --freeze
```

The native runner requires a new per-run identity plus exact executable and both source
capture hashes. A freeze requires all 48 fresh native windows. The report preserves the
source/executable footprint, unchanged screenshots, exact semantic/geometry comparisons,
default pointer mismatches and the separate optical-none result. Earlier component captures
retain their original dependency/source footprints; they are historical evidence, not fresh
captures for this dependency upgrade.
