# Native Input

`Input::configure` creates an ordinary text editor. `InputState::password` starts with
concealment enabled and keeps the underlying form value. A `FileInput` owns native path
selection and uses the same themed input colors. [File Input](input-file.md)
[Password Input](password-input.md)

Use `Input::configure_typed` for a form that expects an email address, a comma-separated list
of email addresses, a URL, or a free-form telephone number. These types use the same editor,
keyboard behavior, sizing and label relationships.

```rust
input.configure_typed(
    ctx,
    theme,
    &state,
    InputProps { accessible_name: "Email", ..Default::default() },
    InputEvents::default(),
    InputType::Email { multiple: false },
)?;
```

Email inputs keep the editable buffer and the published value separate. A trailing space still
belongs to the editor's text and undo history. Form data, change callbacks and accessibility
read the trimmed value. The same normalization applies to each address of a multiple-email
input. A URL trims ASCII whitespace on external assignment while retaining typed whitespace.
Telephone uses the free-form single-line editor. [HTML input types](https://html.spec.whatwg.org/multipage/input.html#states-of-the-type-attribute)

The native Form evaluates required and type constraints when reading or submitting the control.
Read-only controls submit their value without a constraint. Disabled controls contribute
neither a value nor a constraint. Invalid email and URL data can still be edited. Format
validation belongs to the form, leaving the editor's keystrokes and undo history intact.

## Windows desktop verification

The existing Windows editing and sizing evidence covers the ordinary text and password
surfaces. File Input passes a four-theme native and Chromium comparison with 44 interaction
states, 88 geometry boxes, and eight successful Windows cancellation sequences. The file
picker uses real native windows with keyboard and Label activation.
[Text input baselines](parity.md) [File Input comparison](input-file-native.json)

The official typed fixture compares 188 assignments across required, optional, readonly and
disabled controls. All normalized text and form entries match. The two hostname cases listed
below differ in validity. All 23 keyboard states match, including accepted changes and the
Backspace and whitespace paths. The fixture imports the pinned official Input and records the
source hashes. [Typed browser fixture](../tests/fixtures/input-types-browser.json)

```text
node reference/capture-input-types.mjs
cargo test --locked --release --features dx12 --test input_types
cargo test --locked --release --features dx12 --lib text_field::kind_tests
```

## Browser and platform differences

URL validation uses the Rust WHATWG parser. Chromium accepts an ASCII space inside a hostname
in the captured profile. The native parser rejects the same address. The source fixture
records this difference for both optional and required URL fields.

Browser autofill, datalist suggestions, HTML attributes outside the native API, browser
selection APIs, and interactive widgets supplied by other HTML input types remain outside
this desktop Input scope. Windows file dialogs provide extension hints and return paths.
[File chooser scope](input-file.md)
