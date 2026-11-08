# Progress default locale formatting

Progress remains in_progress. This implements the source's default-format branch and locale
argument; it does not replace the remaining full Intl.NumberFormatOptions requirement.

## Source contract and native API

The pinned Base UI helper returns empty text for null without constructing Intl. Without explicit
format options it formats value / 100 with percent style. Root now accepts NumberLocale, including
ordered language preferences; an empty list uses the native runtime locale. It preserves raw
IEEE-754 readings, status, min/max, fill geometry and custom aria/value render callbacks.

ProgressReading::formatted now accepts &NumberLocale and returns Result<String>. Explicit callers
must supply a locale and handle the result; it no longer implies English, rounds the raw input or
appends a literal percent. Ordinary widgets reuse a root-owned prepared formatter for subsequent
value updates. The existing native custom formatter hook still owns its own formatting policy.
Explicit source format options remain the next separate implementation gate.

All tags in a used locale list are validated. Invalid non-null configuration fails before replacing
accepted names, ranges or source/theme subscriptions. A null root accepts an unused invalid locale,
as the source does. If it later receives a value, preparation reports the real format error without
panicking inside an observer; null or a valid reconfiguration recovers. Owner/window cleanup retires
the subscriptions and formatter callbacks even when Rust code retains the widget.

## Implementation and root causes

The old string path displayed 1234567.5 as 1234568%, losing grouping and locale rules. Official
ICU4X and fixed_decimal now perform numeric formatting using immutable official CLDR 49 data.
No browser runtime, ICU fork, locale-specific renderer adjustment or process-wide user-locale
cache is added. The existing decimal/range formatter uses the same exact shortest-decimal input
conversion and retains its prior semantics.

Eight standard percent patterns cover suffix and prefix units, whitespace, Indian grouping and an
explicit negative pattern. Signs belong to affixes: Turkish negatives are -%number, while Somali's
published pattern places the sign after the prefix. Negative zero, NaN, infinities and localized
digit systems remain distinct. Decimal scaling initially shifted visible bounds and produced
000%/002%; a failed-first matrix caught it. Trimming the scaled integer bounds fixes the arithmetic
rather than substituting output strings.

The provider captures the successful ICU symbol request instead of independently guessing its
resolved numbering system. Published resolved CLDR data takes precedence over sparse XML: raw XML
contains unconfirmed drafts omitted from the published JSON. The independent oracle initially
overlaid those drafts and reported 16 false discrepancies. Both provenance paths are fixed and
reproducible, with no locale-name conditions in production.

## Independent evidence and remaining work

The untouched official browser helper records 2,088 locale cases and 48,024 values. A separate
Python Decimal implementation reads the original hash-verified CLDR archives and provides 47,863
expectations. All native expectations pass. Of 32,780 shared non-null browser values, 30,664 match
exactly and 2,116 differ only where the independent official data proves a locale-data variation.
595 unsupported-browser records remain in the artifact; native CLDR's larger language coverage
does not imply those browser fallback strings match.

Four actual native/browser theme profiles contain eight locales and four retained input states:
initial, negative zero, null and infinity. They match 384 boxes, 256 text fields and 384 solid
track samples exactly, preserving raw input bits and owners. Caller Value renderers echo the
localized display and map the source's indeterminate argument to empty text. These captures do
not establish text-raster or platform-derived accessibility-name parity.

Full explicit format options, the remaining CSS properties and overlapping paint/hit order,
platform AT and DPR/raster acceptance remain open. The registry stays 64 components / five
verified. App adoption remains on HOLD; this branch changes no App manifests or locks.

## Final candidate validation

The exact Git renderer remains e4463f6d394f98db6dd366fdf0285e6641169287 and Tileink remains
3691b054d103f4e7f2e57ea114cb92a2a50f7733. No path override or dependency revision change is
introduced. The workspace passes 1,244 Release tests in 119 library/integration suites with five
original ignores, the compiled/running source-copy consumer, formatting, strict workspace/all-target
Release Clippy, documentation tests (zero cases) and 23 evidence-tool tests. Both official-data
generators reproduce their checked-in inputs and outputs offline from hash-verified archives.

Four final-source DX12 windows reproduce the recorded 384 boxes, 256 text fields and 384 color
samples exactly. The source, executable, official inputs and captures are bound in
screenshots/progress-locale-native.json. The actual RTL/digit ink is retained for review; matching
formatted strings does not establish font fallback, shaping or text-raster equivalence.

## Explicit matching follow-up

The later [locale matching checkpoint](number-matching.md) adds both typed matcher options and
fixes negotiation before data fallback. Its BestFit policy matches the pinned Chromium default;
earlier checkpoint counts and limitations above remain historical. Remaining full-port gates
are recorded in the newer report. App dependency adoption remains a separate HOLD decision.
