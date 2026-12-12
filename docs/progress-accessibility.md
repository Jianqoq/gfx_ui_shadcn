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

## Formatting and overrides

Base computes `getAriaValueText` before merging the caller's `aria-valuetext`. The native root
used to skip `aria_formatter` when `value_text` was present. That also suppressed any controlled
update initiated by the callback. The root now calls the formatter on each valid publication,
checks that the publication is still current, then applies the explicit text, including an empty
string. The callback gets the formatted number and the raw value. For an unknown value it gets
`("", None)`. The visible Value renderer has its own argument and still receives `"indeterminate"`.

The browser fixture records the formatter inputs independently of the final attribute. The
authored example keeps `Queued` while the other example reads `Loaded 40%`, `Loaded 80%`,
`Waiting` and `Loaded -0%`. Native regressions also cover invalid options, a custom decimal
format and an empty override with a formatter that advances the controlled reading from 40 to 80.

## Platform comparison

The pinned official wrapper in Chromium exposes the names through the `aria-labelledby` links and
publishes the formatted string in `aria-valuetext`. Windows UI Automation confirms the string in
the actual Chromium provider. The DevTools AX protocol's `valuetext` property is empty in this
capture, so the report records that field separately from the authored string and platform value.

Native UI Automation and Chrome DevTools compare six controls in four phases across Nova and Vega
in both color modes (96 readings each). This covers a normal label, a custom visible Value, an
independently scoped nested progress bar, RTL and both formatting examples. The native comparison
verifies each control's name, role, readable value, finite numeric range,
read-only policy and stable UI Automation identity. The control stays outside the tab sequence.
Chromium 158's Windows UI Automation tree lists Outer without a separate Inner bar. The Windows
browser sample covers the five shared controls in all four Nova light phases and records every
available progress bar name. DevTools and native UI Automation both report Inner at 25%.
In the official source the indeterminate state has no `aria-valuenow`. Chromium's Windows
provider still offers a numeric range with 0 at that point. The native provider omits the numeric
range for an indeterminate reading and keeps the same read-only string.

The same executable passed the settled part and paint regression across all four profiles. Its
608 layout boxes differ from the pinned Chromium capture by at most 0.014 logical px, and all 640
solid track samples match. The transition example also matched the frozen browser frames across
180 boxes within 0.011 logical px and 540 solid samples.

[Pinned source and Chromium capture](screenshots/progress-accessibility-browser.json) ·
[Native Windows UI Automation receipt](screenshots/progress-accessibility-native.json)

```powershell
node reference/capture-progress-parts.mjs
node reference/capture-progress-accessibility.mjs --uia
cargo build --release --locked --features dx12 --example progress_parts
pwsh -NoProfile -File tools/capture_progress_uia.ps1 -Executable target/release/examples/progress_parts.exe -Output artifacts/native-progress-uia.json
```

See [Progress desktop acceptance](progress.md#windows-desktop-acceptance) for the wider scope
and platform differences.
