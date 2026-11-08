# Progress consumer border defaults

Progress remains in_progress. This checkpoint fixes a source default omitted from the five native
surfaces: Root, Label, Value, Track and Indicator. It extends [raw domains](progress-domain.md) and
[independent native parts](progress-parts.md), without changing public APIs or dependency revisions.

## Root cause and invariant

The installed official universal border-border rule supplies the theme border color even when
a component declares no border width. Native Rect starts with transparent border paint. Omitting
the universal rule made an otherwise valid consumer-added border invisible.

Each Progress surface now installs that color once, during construction, using the existing
owner-scoped default bindings and stable theme facade. This is a root-cause correction, not a
fixture offset or a forced outline. Default widths remain zero. Later consumer color, width and
style declarations keep precedence through controller/theme rebinding; theme token changes update
only the default declaration still in use. Removal and window teardown use the existing binding
retirement path. The existing binding lifecycle is reused; no timer, layout compensation, Taffy fork or SDK API is added.

## Permanent verification

The new actual-window progress_style example first failed on the unmodified component:
width/theme-root sampled white instead of the authored border token (80,110,140). The same
scenario passes after the fix. Its three phases cover zero widths, dynamically added 2px widths
and live theme recoloring for all five surfaces, alongside explicit consumer color overrides.
Both cases rebind the controller and theme after consumer styles have been authored.

Value remains correctly excluded from the accessibility tree. The test measures its actual native
layout through a registered command, rather than changing production accessibility to find it.
Native identities stay stable across phases.

The untouched pinned wrapper and Base UI 1.6.0 run in the independent browser scene. Four profiles
(Nova/Vega, light/dark) compare 120 actual native boxes and 120 border samples. Geometry and those
solid-color pixels match exactly; this is not a claim of identical text rasterization. Source,
stylesheet, fixture and font hashes bind the browser oracle. Two Release semantic/source tests
also cover all surfaces' zero default widths, live consumer widths/styles and rebinding.

[Measurements](screenshots/progress-style-comparison.json) and
[source/binary proof](screenshots/progress-style-native.json) record this checkpoint.

![Native consumer styles](screenshots/native-progress-style-nova-light-token.png)

![Official browser consumer styles](screenshots/browser-progress-style-nova-light-token.png)

## Remaining gates

Source transitions, full Intl formatting/options, overlapping painter/hit order, platform AT and
DPR/raster acceptance remain open. This change proves the border contract only; it does not claim
all arbitrary CSS styles or Progress as a whole are complete. The registry remains 64 components
and five verified. App main/manifests and its three locks are unchanged; its candidate HOLD remains.

## Final validation

The final component/CLI workspace passes 1,230 Release library/integration tests in 117 suites,
with five pre-existing ignores. The actual source-copy consumer compiles and runs. Formatting,
workspace documentation tests (zero cases), strict workspace/all-target Release Clippy and 23
evidence-tool tests pass. Four actual native windows produce the comparisons above from the final
production source. Historical domain/parts captures keep their original source-bound proof.
