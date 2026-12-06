# Native Empty parts

The pinned Base exports Empty, EmptyHeader, EmptyTitle, EmptyDescription, EmptyMedia and
EmptyContent. All six are independent native containers with one real DynChildren surface;
none invents a title, image, icon, action, heading role or placeholder body. Applications author
arbitrary static or runtime children and retain their widget identity, content and control state.
The native Empty contract is verified in the pinned Nova and Vega styles, in both color modes.

## Source recipe and API

Configure each part with its native BuildContext and Theme. EmptyMedia additionally accepts
EmptyMediaProps with Default/Icon and an optional live variant source. Reconfiguration retires
the prior source. Unmount and whole-window teardown cancel bindings even if a caller retains
the widget. Foreign-window or already removed configuration is rejected before existing bindings
are changed. Caller Text declarations take priority over inherited component typography.

| Part | Official recipe represented natively |
| --- | --- |
| Empty | Full width, min-width zero, flex:1, centered column and inherited centered/balanced text, 16px gap. Nova 24px padding/rounded-xl; Vega 48px/rounded-lg. No default visible border or background. |
| Header | Centered column, max-width 384px, 8px gap. |
| Title | Neutral div, heading font, weight 500 and tracking -0.025em. Nova 14px/20px; Vega 18px/28px. |
| Description | Neutral div (including the upstream p-typed/div-rendered detail), muted 14px/22.75px text. |
| Media | Nonshrinking centered row, 8px bottom margin. Default is transparent and auto-sized; Icon is muted/foreground, rounded-lg and 32px Nova/40px Vega. |
| Content | Full width/max 384px/min zero, centered column and inherited balanced 14px/20px text. Gap 10px Nova/16px Vega. |

Native tracking already uses em. Multiplying the source -0.025em by font size before passing it
into the native API incorrectly compressed headings. The official-layout regression first failed
on the title bounds and protects the corrected unit, with no position or width compensation.

Each part publishes its pinned `data-slot` on its existing native element. Media publishes
`empty-icon` and a live `data-variant`, while `DataAttributes` can replace either attribute
without changing the actual variant recipe. Replacing the variant source retires its prior
publisher. Visual variants and metadata are independent, as they are in the source component.

Empty consumes the nearest physical `LayoutDirectionProvider`. Native media flex rows previously
kept their local left-to-right default even after the source direction changed. Preparing the
same layout scope as other native flex recipes makes the retained children mirror together.
The title, description and content use the source unitless line heights. Their former fixed
pixel values kept wrapping at the default line height after a caller enlarged the font. The
ratio is now resolved against the actual text leaf's effective size. An explicit line height
still takes precedence.

## Native acceptance

The default installed component and native window agree on 108 component and authored-child
boxes within 0.024 logical pixels. The independent balanced-text case verifies 36 boxes and
48 text row extents. Its intrinsic SVG case verifies 128 boxes and 64 solid-ink comparisons.
The authored border cases cover the source's zero-width dashed default, caller-provided widths
and style overrides, and live theme color.

At 125%, 150% and 200% the media's native SVG viewport could start on the wrong device row.
Chromium rounded the layout-space origin before applying DPI. Empty's surface and descendant SVG
opt into the corresponding renderer layout grid, with viewport placement independent of the SVG
paths and stroke widths. The sample's caller-authored image rectangle uses the same layout grid
as its source div. Across 100%, 125%, 150% and 200%, eight frame pairs cover both themes in both
styles. The largest media-region mean channel error falls from 7.72 to 1.13. All 32 solid samples
match and the 80 text extents differ by at most two physical pixels. Subpixel glyph coverage and
curved shapes retain the small differences of the two rasterizers.

The four independent link windows compare an 80px direct underline on row 100,
primary hover, live recoloring, a nested link's resting paint, pointer activation, Space and
Enter. Chromium also verifies loss of the direct-child rule after physical detachment. Rust
regressions cover assembly hosts, Portal boundaries and live source-tag overrides while
retaining the real link. The same source probe verifies all six slot values, both media variants,
LTR → RTL → LTR and unitless line heights after an authored font-size change.

[Official source contract](screenshots/empty-source-contract.json) ·
[Display-scale and link comparison](screenshots/empty-source-contract-comparison.json) ·
[Native media at 125%](screenshots/native-empty-nova-125.png) ·
[Chromium media at 125%](screenshots/browser-empty-nova-125.png) ·
[Native keyboard/pointer link fixture](screenshots/native-empty-links-vega-dark-hover.png) ·
[Chromium link fixture](screenshots/browser-empty-links-vega-dark-hover.png).

## Balanced wrapping

Empty and Content now provide the pinned inherited Balance policy. This uses the SDK's
prepared native row view, not inserted line breaks or a narrower host box. Both standalone
parts retain their recipe when a theme is registered on the same native owner. Theme defaults
use the separate base layer; component defaults and authored fields remain independent.
The source buffer still contains exact logical text. Public prepared-layout reads expose the
actual visual rows; get_buffer is not a display-row API. Arbitrary browser text layouts and
font-axis equality still require their own review.

## Actual evidence and its scope

The shared authored trees in tests/fixtures/empty-cases.json run against the hash-pinned official
install transform and the real native window. Both media variants, optional/absent parts, standalone
Header, arbitrary image content, typography and native action focus/click are exercised in Nova,
Vega, light and dark. Tests also cover live variant/theme replacement, releasing fixed Icon sizing
and rounding when returning to Default, explicit child font metrics, foreign/removed configuration,
retained identity and whole-window teardown.

The first native checkpoint used the unmodified Inter font via cosmic-text 0.19, which
sets weight but leaves the optical-size axis at its default of 14. For the same 18px Vega
heading, Chromium measured 121.625px with optical:auto and 123.828125px with optical:none.
The isolated browser condition matched that earlier native font and remains the reference
for the headless test that registers only the original Inter face.

The default native theme now registers [prepared Inter faces](cosmic-text-optical-sizing.md)
before window layout, including the 18px Vega heading instance. The actual DX12 comparison
uses unmodified Chromium, with separately captured optical-none as a control. All 108 boxes
are within 0.033211 logical px. Nova's maximum is 0.019531px and the Vega residual is a
text width difference. Twelve surface and twenty text-ink checks pass. The disabled-optical
control differs by up to 2.639069px. To repeat the current comparison, run
`node reference/capture-empties.mjs`, capture the two native profiles below and run
`python tools/compare_empty.py`.

The original capture explicitly authored SVG sizes. The subsequent automatic-SVG checkpoint below
removes that native fixture override and adds fresh evidence instead of relabelling these pictures.
This earlier checkpoint established the default geometry. The native acceptance section above records
the later composition and display-scale review.

![Actual native Empty](screenshots/native-empty-nova.png)

![Official default browser Empty](screenshots/browser-empty-nova.png)

![Actual native Vega Empty](screenshots/native-empty-vega.png)


This checkpoint passes 261 crate release tests, formatting and strict release all-target Clippy.
Both actual native windows pass, including physical button focus/click. The matched optical-none
condition compares 108 boxes (maximum 0.019531 logical px), 12 surface samples and 20 text-ink
checks. The unmodified optical-auto browser maximum box difference remains 2.638275px and is
reported separately. Source hashes and the full 64-component/387-export inventory still validate;
this entry and the whole registry remain unverified against their complete fidelity contracts.


## Automatic SVG descendants — 2026-11-07

The pinned source targets all SVG descendants, including nested authored wrappers: no pointer
targeting and no flex shrinking in either Media variant. Icon additionally supplies a 16px Nova
or 24px Vega fallback; returning to Default withdraws that size. Both variants inherit native
currentColor from the closest text declaration, with Icon providing the theme foreground.
Explicit SVG dimensions, reactive shrink declarations (including an explicit 1.0), pointer Auto
and currentColor remain caller-owned overrides.

This is a root fix in the shared native SVG scope rather than a loop mutating supplied widgets.
The containing Media owns derived declarations; the real SVG leaf resolves ancestry through the
existing registry/tree revision cache. Equal declarations do not invalidate stable frames.
Colors use native text inheritance, not a duplicated theme subscription on every icon. Dynamic
insertion and reparenting use the same owner matching as static children.

The renderer introduces SvgDescendantDefaults and provide_svg_descendant_defaults. Existing
provide_svg_descendant_size changes only size, retaining other fields. Nearest nonempty fields
merge independently; invalid sizes/shrink reject replacement atomically. Svg::inherit_flex_shrink
withdraws a caller declaration, retires its source and restores outer/native defaults without
writing into the caller's state. Renderer revision:
f9120a831a81e666bc3344d04dff314aba9db1ca (extends bd68c421; official Taffy/Cosmic unchanged).
A failed-first generated-root-alias regression additionally requires the flex declaration marker
on the shared native StyleExt/Style path; a concrete-SVG-only setter would miss that override.

A separate failed-first regression found that a same-window dynamic candidate could clear an
accepted Media's bindings before owner validation rejected configuration. Every Empty part now
validates candidate ownership before clearing bindings or changing its surface. Failed candidates
preserve the existing sources. Removed/foreign-window rejection and window teardown retain their
previous cleanup contract.

The four new integration regressions cover nested/dynamic SVGs, live style/variant changes,
authored per-axis sizes including zero, live shrink/explicit pointer overrides, retired sources,
and candidate rejection. All six existing Empty regressions still pass, including the 108-box
official layout comparison under explicitly matched optical sizing. Default Media does not invent
a generated icon size; intrinsic SVG measurement remains a separate native primitive gap.


The fresh native checkpoint runs Nova/Vega with light/dark columns, automatic SVGs and actual
button click/focus. Nova resolves 16×16 with 31 foreground pixels in each mode; Vega resolves
24×24 with 120 foreground pixels in each mode. The unchanged official oracle still matches 108
boxes (maximum 0.019531 logical px), 12 surface samples and 20 text-ink checks under the labelled
optical-none condition. The unmodified optical-auto maximum difference remains 2.638275px.

[Native source/executable/capture proof](screenshots/empty-svg-native.json) records 659 native
input hashes, the exact renderer Git revision, raw-byte policy, executable hash, fresh layout and
SVG pixel observations, plus the unchanged historical browser oracle hashes. It does not claim
a fresh browser capture or promote this component to full verification. The fixture no longer
supplies native SVG dimensions/currentColor manually.

Reproduce with the normal Release DX12 environment:

~~~powershell
$env:SHADCN_CAPTURE='1'
$env:SHADCN_STYLE='nova'
cargo run --release --features dx12 --example empties
$env:SHADCN_STYLE='vega'
cargo run --release --features dx12 --example empties
~~~

![Fresh native Nova automatic SVGs](screenshots/native-empty-svg-nova.png)

![Fresh native Vega automatic SVGs](screenshots/native-empty-svg-vega.png)


Final verification uses only the immutable Git SDK dependency above: 1,191 workspace library and
integration Release tests in 107 suites, including the source-installed consumer (five existing
ignores), plus formatting and strict workspace/all-target Release Clippy. The SDK passed 1,769
library/integration Release tests in 38 suites (three existing ignores), four documentation tests
(one existing ignore), formatting and strict all-target Release Clippy. Frozen official reference
inputs were restored only after matching their recorded hashes: 196 inputs verified, 71 absent
ignored development files restored. No expected result or source snapshot was changed.


## Automatic direct description links — 2026-11-07

EmptyDescription now supplies the exact source direct-child anchor recipe automatically:
underline with a 4px offset and hover using primary. Other descendants retain normal inherited
muted text unless another applicable outer recipe styles them. A direct-only scope that does not
match an anchor does not mask an outer descendant selector. Native parent identity, including
component root aliases, determines direct attachment; no caller registration is required.

The description owns this scope from construction to removal/window teardown. Reconfiguring its
theme does not tear down and replace its source owner. Dynamic committed links resolve the same
scope through the existing topology/registry revision cache. Hover and primary-color changes
update paint through existing bindings; they do not rerun ancestry lookup, reshape text or recreate
link widgets. Caller text declarations keep priority. The rule adds neither paragraph margins nor
a clipping viewport: those belong to other prose hosts.

Four failed-first/edge regressions cover direct/nested selection, outer-rule fallback, inherited
and live hover colors, caller overrides, scope-preserving reconfiguration, moving out of the
owner, and runtime insertion. The 35-prose-test run passed before the additional dynamic test;
all four focused tests then passed. The native light/dark fixture observes a 77px underline for
the direct anchor and none for the nested anchor, 480 blue hover pixels on the direct anchor
and zero on the nested one, and 459 green pixels after the live primary update. Actual pointer
and Enter activation work, Space does not activate, and link owner/geometry remain unchanged.

[Fresh direct-link proof](screenshots/empty-links-native.json) binds 657 native input hashes,
the exact unchanged f9120a83 renderer, executable hash and eight actual native phase images.
No fresh browser capture is claimed. The prior SVG pictures/report above stay bound to the
aab83014 checkpoint; this change does not relabel them. This independent feature starts from
the App-accepted 3a7aec03 main and preserves its configure_with_style, Select and popup interfaces.

~~~powershell
$env:SHADCN_CAPTURE='1'
$env:SHADCN_MODE='light'
cargo run --release --features dx12 --example empty_links
$env:SHADCN_MODE='dark'
cargo run --release --features dx12 --example empty_links
~~~

![Native direct-link hover](screenshots/native-empty-links-light-hover.png)

![Native dark direct-link hover](screenshots/native-empty-links-dark-hover.png)


The final 3a7aec03/f9120a83 Git combination with this independent change passes 1,199 workspace
library/integration Release tests in 108 suites, including the real installed-source consumer
(five original ignores), formatting and strict workspace/all-target Release Clippy. The frozen
official reference inputs were restored only after their recorded hashes matched; no gate or
expected result changed. The four new semantic cases are included in the full run. No SDK or
public configuration API changes are required, and the component/full registry stay in_progress.


## Dashed borders and theme defaults — 2026-11-07

The pinned Empty recipe sets border-dashed without adding width, while the official global
border-border rule supplies the theme color. All six native Empty surfaces now receive that live
default color; only Empty itself receives Dashed. Header and the other parts retain Solid unless
the caller changes them. Zero-width surfaces remain invisible, and no background is invented.
Authored nonuniform widths, colors and live style declarations keep their normal native priority.
Reconfiguration restores the source recipe and retires prior style sources without replacing
caller width bindings. Border decoration does not change widget identity or outer geometry.

This fixes two root causes rather than compensating in the example. Failed-first semantic tests
found Solid in place of Dashed. The real native pixel regression then still found zero expected
border pixels across a 352px top-edge sample: the native Rect default was transparent, whereas
the official global rule is not. Supplying the existing native dash style and theme border binding
corrects both omissions. No renderer, Taffy or Cosmic change is needed.

Two semantic regressions cover both styles/modes, absent widths, nonuniform caller widths, live
style overrides, reconfiguration and stable ownership/layout. Four actual native windows cover
Nova/Vega and light/dark. Each checks initial decoration, a live token change and adding width
later. Default one-pixel borders contain both colored dashes and background gaps; the caller's
solid custom color covers all 352 sampled pixels before and after the theme changes. Zero width
contains no border ink. The same owners and outer bounds survive every transition.

[Fresh border proof](screenshots/empty-borders-native.json) binds 659 native/test source inputs,
five pinned upstream inputs (including the global border rule), the unchanged f9120a83 SDK,
the native executable and twelve new phase images. It does not claim a fresh browser capture or
replace the historical SVG/link evidence. These are additional verified cases within an
in_progress component, not a full fidelity promotion.

~~~powershell
$env:SHADCN_CAPTURE='1'
foreach ($styleName in @('nova', 'vega')) {
    foreach ($modeName in @('light', 'dark')) {
        $env:SHADCN_STYLE=$styleName
        $env:SHADCN_MODE=$modeName
        cargo run --release --features dx12 --example empty_borders
    }
}
~~~

![Actual Nova caller borders](screenshots/native-empty-borders-nova-light-idle.png)

![Actual Vega live theme border](screenshots/native-empty-borders-vega-dark-token.png)

The final d534d53f/f9120a83 combination with this change passes 1,201 workspace library/integration
Release tests in 109 suites, including the real installed-source consumer (five original ignores),
formatting and strict workspace/all-target Release Clippy. Source hashes still validate the
64-component inventory with five verified entries; no status or fidelity gate was waived.


## Default-media intrinsic SVGs — 2026-11-07

Default Media now measures its SVG content without caller width/height declarations. The root
fix is renderer a9399db6f174a6ebc84c3b40505954a2b912b5ee: a parsed SVG supplies viewport dimensions
to the same official Taffy leaf measurement path used by Text. Native text keeps its existing
shared shaping buffer; SVG stores two dimensions. A size change replaces its measurement once,
while stable frames and equal-size source changes retain layout caches. A validated document
commit also wakes idle paint; invalid input commits nothing. Scoped Icon sizing and authored
paired axes retain priority, and returning to Default restores the document's natural size.
No component-specific SVG size, coordinate compensation or dependency fork is added.

The failed-first component test observed 0×0 instead of a 24×12 document with the preceding
f9120a83 Git SDK. It now covers Nova/Vega, non-square and fractional documents, Icon round trips,
source replacement and retained IDs. Six SDK regressions separately cover extreme representable-ratio boundaries, auto-axis min/max and
zero constraints, live dimensions, equal-size paint changes, idle wakeups and rejected input.
The earlier documentation's description of Default as square was incorrect: the pinned recipe
contains no square/aspect class. Only that description was corrected; no invented geometry was
added to the implementation or source oracle.

Four fresh real native windows and four official Chromium profiles each capture Default, Icon,
restored and replacement phases. The browser uses the pinned official install transform and
EmptyMedia export, the exact same raw SVG assets, and its unmodified/default optical sizing.
All 128 measured media/SVG boxes agree exactly. All 64 solid SVG ink pairs also agree exactly;
these checks do not claim whole-page or text raster equality. Pixel images, owner-retention
observations, executable/source hashes and the immutable SDK pair are recorded in
[the combined capture proof](screenshots/empty-intrinsic-native.json) and
[the actual comparison](screenshots/empty-intrinsic-comparison.json).

Native host width/height are layout declarations; SVG body dimensions describe its parsed
viewport. The broader DOM presentation-attribute and percentage-viewport cases are not proven
by this matrix and remain part of SVG-source fidelity review. Balanced text, general font axes,
unusual inline/RTL compositions and broad raster review also remain. This component and the
full registry stay in_progress; the current five verified entries are unchanged.

~~~powershell
node reference/capture-empty-intrinsic.mjs
$env:SHADCN_CAPTURE='1'
foreach ($styleName in @('nova', 'vega')) {
    foreach ($modeName in @('light', 'dark')) {
        $env:SHADCN_STYLE=$styleName
        $env:SHADCN_MODE=$modeName
        cargo run --release --features dx12 --example empty_intrinsic
    }
}
python tools/compare_empty_intrinsic.py
~~~

![Native Default-media SVGs](screenshots/native-empty-intrinsic-nova-light-idle.png)

![Pinned official Default-media SVGs](screenshots/browser-empty-intrinsic-nova-light-idle.png)

The initial 861fc626/11dd5559 checkpoint with this independent change passed 1,202 workspace
library/integration Release tests in 110 suites, including the actual installed-source consumer
(five original ignores), formatting and strict workspace/all-target Release Clippy. All 196 frozen
reference inputs retain their original hashes. Temporary dependency duplicates were verified byte-
identical and removed; no expected source, gate or reference result changed. The capture proof
binds 662 native/test inputs, eleven immutable SDK files, nine raw browser inputs, four generated
source snapshots and all 32 actual phase images. Earlier reports remain bound to their own commits.

Final review found one additional numeric-domain bug: finite positive viewport dimensions can
produce infinity or zero when their ratio is calculated as f32. A failed-first SDK regression
now requires omitting only that unrepresentable natural ratio while retaining the valid intrinsic
dimensions. No invented clamp or Taffy modification is used. The final a9399db6 SDK passes 1,775
library/integration Release tests, four documentation tests and strict checks. The final Git pair
was rebuilt and all native/browser phases recaptured: 128 box and 64 solid-ink comparisons still
have zero delta. The component workspace again passes all 1,202 Release tests in 110 suites
(five original ignores), actual source installation, formatting and strict all-target Clippy.

## Inherited balanced text — 2026-11-08

Empty and Content now apply the official inherited text-balance recipe. With Inter 14/400 in a
260px host, "No tasks to show right now. Add a task to get started." displays one sentence on
each line. Auto retains its ordinary long first row and short final row. Neither transition
changes the source, host width or native owners; removing the authored Auto override restores
the inherited recipe.

The root issue was below component styling: native Text had no shared reflow view, and applying
a theme to a component's aliased owner replaced that owner's default recipe. Renderer
f43de35a0b95555d417f4260ce30fac17f20f450 adds a sparse wrap_style declaration, independent base
theme declarations, and one prepared row view for measurement, glyph paint, underlines,
selection, pointer hits and keyboard movement. It uses official Cosmic's cached shaped words
and the same full Taffy host. Tileink 3691b054d103f4e7f2e57ea114cb92a2a50f7733 borrows individual
rows, so a clamped/reflowed prefix can retain its unchanged source tail without copying it.
Ordinary LineClamp source/range geometry and caller-owned clipping remain intact.

Failed-first tests also caught mixed-font reflow revealing an unprepared paragraph, navigation
stopping at the viewport, and input events reusing stale rows/ellipsis cursors before the next
frame. Source mutations now retire those caches immediately. Color-only changes and repeated
navigation reuse glyphs; no source rewrite, component coordinate correction, dependency fork,
second painter or rasterization change is introduced.

Two new component tests exercise Root and standalone Content in Nova/Vega, including applying
the theme after configuring the component. The final immutable Git combination passes 1,204
workspace library/integration Release tests in 111 suites, including actual copied-source
installation (five existing ignores), formatting and strict all-target Release Clippy. The SDK
passes 1,795 Release tests plus four documentation tests; Tileink separately passes 1,049
all-target Release tests and 1,712 unchanged actual SVG renders.

The final Git SDK was rebuilt and all native/browser captures repeated. Four actual native
windows and four pinned official Chromium profiles each cover inherited Balance, authored Auto
and restoration. All 36 boxes agree exactly; all 48 text-row ink extents are within one pixel.
Chrome's optical sizing is unchanged. These two-text cases do not establish universal text
raster, bidi composition, variable-font-axis or balance-algorithm equality. Empty and the full
registry remain in_progress with five verified entries.

[Source-bound capture proof](screenshots/empty-balance-native.json) binds 659 native/test inputs,
34 immutable SDK inputs, nine raw browser inputs, four generated source snapshots, the actual
native executable and all 24 fresh images. [Comparison](screenshots/empty-balance-comparison.json)
records the measured limits. Historical captures retain their original versions and hashes.

~~~powershell
node reference/capture-empty-balance.mjs
$env:SHADCN_CAPTURE='1'
foreach ($styleName in @('nova', 'vega')) {
    foreach ($modeName in @('light', 'dark')) {
        $env:SHADCN_STYLE=$styleName
        $env:SHADCN_MODE=$modeName
        cargo run --release --features dx12 --example empty_balance
    }
}
python tools/compare_empty_balance.py
~~~

![Actual native balanced text](screenshots/native-empty-balance-nova-light-balanced.png)

![Pinned official browser balanced text](screenshots/browser-empty-balance-nova-light-balanced.png)
