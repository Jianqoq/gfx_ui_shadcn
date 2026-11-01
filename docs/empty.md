# Native Empty parts

The pinned Base exports Empty, EmptyHeader, EmptyTitle, EmptyDescription, EmptyMedia and
EmptyContent. All six are independent native containers with one real DynChildren surface;
none invents a title, image, icon, action, heading role or placeholder body. Applications author
arbitrary static or runtime children and retain their widget identity, content and control state.
The component remains `in_progress`: the layout/ownership checkpoint is not full parity.

## Source recipe and API

Configure each part with its native BuildContext and Theme. EmptyMedia additionally accepts
EmptyMediaProps with Default/Icon and an optional live variant source. Reconfiguration retires
the prior source. Unmount and whole-window teardown cancel bindings even if a caller retains
the widget. Foreign-window or already removed configuration is rejected before existing bindings
are changed. Caller Text declarations take priority over inherited component typography.

| Part | Official recipe represented natively |
| --- | --- |
| Empty | Full width, min-width zero, flex:1, centered column and inherited centered text, 16px gap. Nova 24px padding/rounded-xl; Vega 48px/rounded-lg. No default visible border or background. |
| Header | Centered column, max-width 384px, 8px gap. |
| Title | Neutral div, heading font, weight 500 and tracking -0.025em. Nova 14px/20px; Vega 18px/28px. |
| Description | Neutral div (including the upstream p-typed/div-rendered detail), muted 14px/22.75px text. |
| Media | Nonshrinking centered row, 8px bottom margin. Default is transparent, auto-sized and square; Icon is muted/foreground, rounded-lg and 32px Nova/40px Vega. |
| Content | Full width/max 384px/min zero, centered column and 14px/20px text. Gap 10px Nova/16px Vega. |

Native tracking already uses em. Multiplying the source -0.025em by font size before passing it
into the native API incorrectly compressed headings. The official-layout regression first failed
on the title bounds and protects the corrected unit, with no position or width compensation.

## Actual evidence and its scope

The shared authored trees in tests/fixtures/empty-cases.json run against the hash-pinned official
install transform and the real native window. Both media variants, optional/absent parts, standalone
Header, arbitrary image content, typography and native action focus/click are exercised in Nova,
Vega, light and dark. Tests also cover live variant/theme replacement, releasing fixed Icon sizing
and rounding when returning to Default, explicit child font metrics, foreign/removed configuration,
retained identity and whole-window teardown.

The browser harness preserves its unmodified/default optical-auto metrics and PNGs. Inter has an
opsz axis (default 14, range 14–32); Chrome changes it with font size while cosmic-text 0.19 currently
sets only the weight variation. A direct browser isolation check measures the same 18px heading at
121.625px with optical:auto and 123.828125px with optical:none, the latter matching native shaping.
This is an outstanding general font-axis difference, not a component padding bug.

A **separately labelled** optical-none browser condition matches the current native font position
and isolates component layout. The strict layout regression uses that condition; the default-source
capture is retained and compared separately. tools/compare_empty.py reports both results, checks
surface pixels and verifies real text ink. Default font parity is not claimed by the normalized case.
No source snapshot, default screenshot, Taffy implementation or component geometry is changed to
conceal the difference.

Remaining full-contract work includes automatic descendant SVG color/size/pointer defaults,
direct-child link underline/hover decoration, balanced text wrapping, dashed borders when a caller
adds border width, the general optical-size axis, unusual inline/RTL compositions and broad raster
review. The current fixture authors SVG sizes explicitly on both sides, so it does not establish
automatic SVG selector parity. These are remaining implementation/verification gates, not waivers.
App replacement and legacy component retirement remain part of the full registry objective.

![Actual native Empty](screenshots/native-empty-nova.png)

![Official default browser Empty](screenshots/browser-empty-nova.png)

![Actual native Vega Empty](screenshots/native-empty-vega.png)


This checkpoint passes 261 crate release tests, formatting and strict release all-target Clippy.
Both actual native windows pass, including physical button focus/click. The matched optical-none
condition compares 108 boxes (maximum 0.019531 logical px), 12 surface samples and 20 text-ink
checks. The unmodified optical-auto browser maximum box difference remains 2.638275px and is
reported separately. Source hashes and the full 64-component/387-export inventory still validate;
this entry and the whole registry remain unverified against their complete fidelity contracts.
