# Native File Input

`FileInput` is the native form of the official `Input` with `type="file"`. The control opens the
Windows Common Item Dialog owned by the activating window. A host supplies the dialog title,
whether to allow multiple selections and optional extension filters in `OpenFileOptions`.
[Official Input file example](https://ui.shadcn.com/docs/components/base/input#file)

```rust
let state = FileInputState::default();
state.required.set(true);
file.configure(ctx, theme, &state, FileInputProps {
    accessible_name: "Picture",
    dialog: OpenFileOptions {
        extensions: &[".png", ".jpg"],
        ..Default::default()
    },
}, None)?;
form.bind(ctx, file.as_ref(), FieldProps { name: Some("picture") })?;
```

The selection stores native paths with no encoding conversion. Text and accessibility expose
the basename for one file and the count for multiple files. The control offers one accessible
button and can take its name from an associated Label. Confirming a different selection invokes
the change handler. Cancellation, choosing the same files again and resetting the form keep
the browser's change-event behavior. The containing FieldSet can disable the control.

The existing string form data exposes filenames in selection order with one empty entry when an
enabled file input has no selection. The form event's typed values also provide the exact
`Vec<PathBuf>` for the named field. Direct reads and programmatic clear are available through
`FileInputState`. A disabled control contributes neither form value nor required constraint.

The chooser is implemented for Windows. Others can use the ordinary native text and password
Input. The Windows picker exposes extension hints. MIME and capture hints, directory upload
and web File and FileList objects are browser integration differences.

## Windows desktop verification

The four Nova and Vega theme profiles each cover single and multiple selection. A Release
fixture uses the actual Win32 Open dialog and chooses two test files, including a Unicode
filename. The eight runs compare 44 states and 88 bounding boxes against the pinned shadcn
component in Chromium. A second dialog in each run checks that cancel preserves the first
selection. Windows UI Automation resolves the accessible name from the associated Label.

Reproduce from the component repository root.

```powershell
node reference/capture-input-desktop.mjs
cargo build --locked --release --features dx12,native-window-tests --example input_file
$fixture = 'target/release/examples/input_file.exe'
./tools/capture_input_file.ps1 -Executable $fixture
python tools/compare_input_file.py --executable $fixture
```

The receipt records the executable hash, native and browser sources, and each paired screenshot.
[Windows file input evidence](input-file-native.json)
