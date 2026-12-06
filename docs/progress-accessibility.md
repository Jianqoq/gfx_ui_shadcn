# Progress platform accessibility

Progress uses the latest registered `ProgressLabel` as its generated name source. The Label
opts into the renderer's retained descendant text. A relationship could previously resolve to
the correct Label node while ordinary Text inside it was absent from the platform name traversal.
The component now exposes the authored text through the existing name-source mechanism. A
regression changes that text on the same Label, with the readable value held separately.

An indeterminate progress bar has an authored readable status but no finite numeric value.
The platform projection used to drop the readable string as part of omitting the numeric value.
The renderer now publishes that status through the read-only string value channel. A finite
reading still publishes its raw numeric value, its domain and its readable string. The renderer
regression checks absent and non-finite numbers, an empty authored status and no authored status.

## Platform comparison

The pinned official wrapper in Chromium exposes the names through the `aria-labelledby` links and
publishes the formatted string in `aria-valuetext`. Windows UI Automation confirms the string in
the actual Chromium provider. The DevTools AX protocol's `valuetext` property is empty in this
capture, so the report records that field separately from the authored string and platform value.

Native UI Automation compares four controls in each of four phases across Nova and Vega in both
color modes. This covers a normal label, a custom visible Value, an independently scoped nested
progress bar, and RTL. It verifies each control's name, role, readable value, finite numeric range,
read-only policy and stable UI Automation identity. The control stays outside the tab sequence.
In the official source the indeterminate state has no `aria-valuenow`. Chromium's Windows
provider still offers a numeric range with 0 at that point. The native provider omits the numeric
range for an indeterminate reading and keeps the same read-only string.

The same executable passed the settled part and paint regression across all four profiles. Its
608 layout boxes differ from the pinned Chromium capture by at most 0.014 logical px, and all 640
solid track samples match.

[Pinned source and Chromium capture](screenshots/progress-accessibility-browser.json) ·
[Native Windows UI Automation receipt](screenshots/progress-accessibility-native.json)

```powershell
node reference/capture-progress-accessibility.mjs --uia
cargo build --release --locked --features dx12 --example progress_parts
pwsh -NoProfile -File tools/capture_progress_uia.ps1 -Executable target/release/examples/progress_parts.exe -Output artifacts/native-progress-uia.json
```

This checkpoint covers Progress naming, readable status and Windows numeric range publication.
Broader formatting, declaration transitions and display-scale raster coverage are still part of
the full Progress review.
